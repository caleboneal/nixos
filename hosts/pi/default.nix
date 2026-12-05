{ ... }:

{
  imports = [ ./hardware.nix ];

  networking.networkmanager.enable = true;

  users.users.caleb = {
    isNormalUser = true;
    extraGroups = [ "wheel" ];
  };

  system.stateVersion = "26.05";
}
