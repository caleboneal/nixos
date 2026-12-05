{
  description = "NixOS WSL config";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-26.11";

    nixos-wsl.url = "github:nix-community/NixOS-WSL/release-26.05";
    nixos-wsl.inputs.nixpkgs.follows = "nixpkgs";

    home-manager.url = "github:nix-community/home-manager/release-26.11";
    home-manager.inputs.nixpkgs.follows = "nixpkgs";

    rex.url = "https://pkgs.superlogical.com/rex/nix/preview.tar.gz";

    silent-sddm = {
      url = "github:uiriansan/SilentSDDM";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    lanzaboote = {
      url = "github:nix-community/lanzaboote/v1.2.0";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    zen-browser = {
      url = "github:0xc000022070/zen-browser-flake";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.home-manager.follows = "home-manager";
    };

    # Quickshell-based desktop shell (bar, launcher, notifications, wallpaper).
    # Keeps its own nixpkgs: it tracks unstable Quickshell features.
    epochshell.url = "github:bjsemrad/EpochShell";
  };

  outputs = { self, nixpkgs, nixos-wsl, home-manager, rex, zen-browser, silent-sddm, lanzaboote, epochshell, ... }: {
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
        silent-sddm.nixosModules.default

        home-manager.nixosModules.home-manager
        {
          home-manager.useGlobalPkgs = true;
          home-manager.useUserPackages = true;
          home-manager.extraSpecialArgs = { inherit epochshell; };
          home-manager.sharedModules = [
            rex.homeManagerModules.default
            zen-browser.homeModules.beta
            epochshell.homeManagerModules.default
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
        silent-sddm.nixosModules.default
        lanzaboote.nixosModules.lanzaboote

        home-manager.nixosModules.home-manager
        {
          home-manager.useGlobalPkgs = true;
          home-manager.useUserPackages = true;
          home-manager.extraSpecialArgs = { inherit epochshell; };
          home-manager.sharedModules = [
            rex.homeManagerModules.default
            zen-browser.homeModules.beta
            epochshell.homeManagerModules.default
          ];
          home-manager.users.caleb.imports = [ ./home.nix ./home-desktop.nix ];
        }
      ];
    };
  };
}
