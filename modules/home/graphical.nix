{ pkgs, config, lib, amane, ... }:

let
  amanePkg = amane.packages.${pkgs.stdenv.hostPlatform.system}.default;
  # Shell sources live in this flake; amane compiles from here.
  amaneConfig = "${config.home.homeDirectory}/.config/nixos/config/amane";
in
{
  home.packages = with pkgs; [
    nautilus
    pavucontrol
    wl-clipboard
    xwayland-satellite
    gtkwave
    fuzzel
    adwaita-icon-theme
    papirus-icon-theme
    nerd-fonts.jetbrains-mono
    amanePkg
    blender
  ];

  gtk = {
    enable = true;
    iconTheme = {
      name = "Papirus-Dark";
      package = pkgs.papirus-icon-theme;
    };
    font = {
      name = "JetBrainsMono Nerd Font Propo";
      package = pkgs.nerd-fonts.jetbrains-mono;
      size = 11;
    };
  };

  programs.zen-browser.enable = true;
  programs.ghostty = {
    enable = true;
    settings = {
      theme = "Ayu";
    };
    enableBashIntegration = true;
  };

  programs.firefox.enable = true;

  xdg.dataFile."wallpapers/IMG_1799.png".source = ../../images/IMG_1799.png;
  xdg.dataFile."wallpapers/spiderverse.jpg".source = ../../images/spiderverse.jpg;

  xdg.dataFile."icons/Papirus".source =
    "${pkgs.papirus-icon-theme}/share/icons/Papirus";
  xdg.dataFile."icons/Papirus-Dark".source =
    "${pkgs.papirus-icon-theme}/share/icons/Papirus-Dark";
  xdg.dataFile."icons/Adwaita".source =
    "${pkgs.adwaita-icon-theme}/share/icons/Adwaita";

  # Point amane at the flake-managed shell sources (machine-local state).
  home.activation.amaneTarget = lib.hm.dag.entryAfter [ "writeBoundary" ] ''
    $DRY_RUN_CMD ${amanePkg}/bin/amane target ${amaneConfig}
  '';

  # Idle lock / screen-off; locking goes through amane's session lock IPC.
  services.hypridle = {
    enable = true;
    settings = {
      general = {
        lock_cmd = "${amanePkg}/bin/amane ipc call lock";
        before_sleep_cmd = "${amanePkg}/bin/amane ipc call lock";
        after_sleep_cmd = "${pkgs.niri}/bin/niri msg action power-on-monitors";
      };

      listener = [
        {
          timeout = 300;
          on-timeout = "${amanePkg}/bin/amane ipc call lock";
        }
        {
          timeout = 330;
          on-timeout = "${pkgs.niri}/bin/niri msg action power-off-monitors";
          on-resume = "${pkgs.niri}/bin/niri msg action power-on-monitors";
        }
      ];
    };
  };

  services.mako.enable = false;
  services.polkit-gnome.enable = true;
  services.network-manager-applet.enable = true;
  xsession.preferStatusNotifierItems = true;

  xdg.configFile."niri/config.kdl".source = ../../config/niri.kdl;
}
