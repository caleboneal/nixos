{ ... }:

{
  imports = [
    ./hardware.nix
    ../../modules/nixos/graphical.nix
  ];

  boot.loader.systemd-boot.enable = true;
  boot.loader.efi.canTouchEfiVariables = true;

  networking.hostName = "caleb-desktop-nix";

  system.stateVersion = "26.05";
}
