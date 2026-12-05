{
  description = "NixOS WSL config";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-26.11";

    nixos-wsl.url = "github:nix-community/NixOS-WSL/release-26.05";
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

    # Wayland desktop shell (bar / wallpaper / lock), built as one Rust program.
    amane = {
      url = "github:MystiaFin/amane";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, nixos-wsl, home-manager, rex, zen-browser, lanzaboote, amane, ... }:
  let
    # LSP toolchain for config/amane (loaded via direnv, not installed globally).
    amaneDevShell = system:
      let pkgs = nixpkgs.legacyPackages.${system};
      in pkgs.mkShell {
        packages = with pkgs; [ rustc cargo rust-analyzer ];
        RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
      };
  in
  {
    devShells.x86_64-linux.amane = amaneDevShell "x86_64-linux";
    devShells.aarch64-linux.amane = amaneDevShell "aarch64-linux";

    nixosConfigurations.wsl = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        nixos-wsl.nixosModules.default
        ./machines/wsl.nix
        ./configuration.nix

        home-manager.nixosModules.home-manager
        {
          home-manager.useGlobalPkgs = true;
          home-manager.useUserPackages = true;
          home-manager.sharedModules = [ rex.homeManagerModules.default ];
          home-manager.users.caleb = import ./home.nix;
        }
      ];
    };

    nixosConfigurations.pi = nixpkgs.lib.nixosSystem {
      system = "aarch64-linux";
      modules = [
        ./machines/pi.nix
        ./configuration.nix

        home-manager.nixosModules.home-manager
        {
          home-manager.useGlobalPkgs = true;
          home-manager.useUserPackages = true;
          home-manager.sharedModules = [ rex.homeManagerModules.default ];
          home-manager.users.caleb = import ./home.nix;
        }
      ];
    };

    nixosConfigurations.desktop = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ./machines/desktop.nix
        ./configuration.nix

        home-manager.nixosModules.home-manager
        {
          home-manager.useGlobalPkgs = true;
          home-manager.useUserPackages = true;
          home-manager.extraSpecialArgs = { inherit amane; };
          home-manager.sharedModules = [
            rex.homeManagerModules.default
            zen-browser.homeModules.beta
          ];
          home-manager.users.caleb.imports = [ ./home.nix ./home-desktop.nix ];
        }
      ];
    };

    nixosConfigurations.laptop = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ./machines/laptop.nix
        ./configuration.nix
        lanzaboote.nixosModules.lanzaboote

        home-manager.nixosModules.home-manager
        {
          home-manager.useGlobalPkgs = true;
          home-manager.useUserPackages = true;
          home-manager.extraSpecialArgs = { inherit amane; };
          home-manager.sharedModules = [
            rex.homeManagerModules.default
            zen-browser.homeModules.beta
          ];
          home-manager.users.caleb.imports = [ ./home.nix ./home-desktop.nix ];
        }
      ];
    };
  };
}
