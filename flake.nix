{
  description = "NixOS configs for desktop, laptop, pi, and WSL";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-26.11";

    nixos-wsl.url = "github:nix-community/NixOS-WSL/release-26.11";
    nixos-wsl.inputs.nixpkgs.follows = "nixpkgs";

    home-manager.url = "github:nix-community/home-manager/release-26.11";
    home-manager.inputs.nixpkgs.follows = "nixpkgs";

    rex.url = "https://pkgs.superlogical.com/rex/nix/preview.tar.gz";

    lanzaboote = {
      url = "github:nix-community/lanzaboote/v1.2.0";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    zen-browser = {
      url = "github:0xc000022070/zen-browser-flake";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.home-manager.follows = "home-manager";
    };

    helium = {
      url = "github:oxcl/nix-flake-helium-browser";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    blip = {
      url = "github:blip-net/nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    # Wayland desktop shell (bar / wallpaper / lock), built as one Rust program.
    amane = {
      url = "github:MystiaFin/amane";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, nixos-wsl, home-manager, rex, zen-browser, helium, blip, lanzaboote, amane, ... }:
  let
    # LSP toolchain for config/amane (loaded via direnv, not installed globally).
    amaneDevShell = system:
      let pkgs = nixpkgs.legacyPackages.${system};
      in pkgs.mkShell {
        packages = with pkgs; [ rustc cargo rust-analyzer ];
        RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
      };

    mkAmaneShell = system:
      let pkgs = nixpkgs.legacyPackages.${system};
      in pkgs.callPackage ./packages/amane-shell.nix {
        amaneSrc = amane.outPath;
        shellSrc = ./config/amane/src;
      };

    mkHost = {
      system,
      modules,
      homeModules ? [ ./modules/home/common.nix ],
      sharedModules ? [ rex.homeManagerModules.default ],
      extraSpecialArgs ? {},
    }:
      nixpkgs.lib.nixosSystem {
        inherit system;
        modules = modules ++ [
          ./modules/nixos/common.nix
          home-manager.nixosModules.home-manager
          {
            home-manager.useGlobalPkgs = true;
            home-manager.useUserPackages = true;
            home-manager.extraSpecialArgs = extraSpecialArgs;
            home-manager.sharedModules = sharedModules;
            home-manager.users.caleb.imports = homeModules;
          }
        ];
      };

    graphicalHome = system: {
      homeModules = [
        ./modules/home/common.nix
        ./modules/home/graphical.nix
      ];
      sharedModules = [
        rex.homeManagerModules.default
        zen-browser.homeModules.beta
        helium.homeModules.default
        blip.homeModules.default
      ];
      extraSpecialArgs = {
        inherit amane;
        amaneShell = mkAmaneShell system;
      };
    };
  in
  {
    packages.x86_64-linux.amane-shell = mkAmaneShell "x86_64-linux";
    packages.aarch64-linux.amane-shell = mkAmaneShell "aarch64-linux";

    devShells.x86_64-linux.amane = amaneDevShell "x86_64-linux";
    devShells.aarch64-linux.amane = amaneDevShell "aarch64-linux";

    nixosConfigurations.wsl = mkHost {
      system = "x86_64-linux";
      modules = [
        nixos-wsl.nixosModules.default
        ./hosts/wsl
      ];
    };

    nixosConfigurations.pi = mkHost {
      system = "aarch64-linux";
      modules = [ ./hosts/pi ];
    };

    nixosConfigurations.desktop = mkHost (graphicalHome "x86_64-linux" // {
      system = "x86_64-linux";
      modules = [ ./hosts/desktop ];
    });

    nixosConfigurations.laptop = mkHost (graphicalHome "x86_64-linux" // {
      system = "x86_64-linux";
      modules = [
        ./hosts/laptop
        lanzaboote.nixosModules.lanzaboote
      ];
    });
  };
}
