{ config, lib, pkgs, ... }:

{
  # No greeter: greetd starts niri-session as caleb on boot (and again after logout).
  services.greetd = {
    enable = true;
    settings = {
      default_session = {
        command = "${config.programs.niri.package}/bin/niri-session";
        user = "caleb";
      };
    };
  };

  # greetd owns the graphical seat; keep getty free of auto-login conflicts.
  services.displayManager.sddm.enable = lib.mkForce false;
}
