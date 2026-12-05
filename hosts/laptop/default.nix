{ lib, pkgs, ... }:

{
  imports = [
    ./hardware.nix
    ../../modules/nixos/graphical.nix
  ];

  # Latest stable mainline kernel instead of the default LTS.
  boot.kernelPackages = pkgs.linuxPackages_latest;

  # Secure Boot via lanzaboote, which replaces systemd-boot and signs the boot
  # files with the keys in /var/lib/sbctl (create them with `sudo sbctl create-keys`).
  boot.loader.systemd-boot.enable = lib.mkForce false;
  boot.lanzaboote = {
    enable = true;
    pkiBundle = "/var/lib/sbctl";
  };
  boot.loader.efi.canTouchEfiVariables = true;

  networking.hostName = "caleb-laptop-nix";

  environment.systemPackages = [ pkgs.sbctl ];

  system.stateVersion = "26.05";
}
