{ pkgs, config, lib, amane, amaneShell, ... }:

let
  amanePkg = amane.packages.${pkgs.stdenv.hostPlatform.system}.default;
  # Shell sources live in this flake; `amane dev` / `amane compile` build from here.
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
    amaneShell
    blender
    zed-editor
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
    enableBashIntegration = true;
  };
  xdg.configFile."ghostty/config".source = ../../config/ghostty.conf;

  programs.firefox.enable = true;

  xdg.dataFile."wallpapers/IMG_1799.png".source = ../../images/IMG_1799.png;
  xdg.dataFile."wallpapers/spiderverse.jpg".source = ../../images/spiderverse.jpg;

  xdg.dataFile."icons/Papirus".source =
    "${pkgs.papirus-icon-theme}/share/icons/Papirus";
  xdg.dataFile."icons/Papirus-Dark".source =
    "${pkgs.papirus-icon-theme}/share/icons/Papirus-Dark";
  xdg.dataFile."icons/Adwaita".source =
    "${pkgs.adwaita-icon-theme}/share/icons/Adwaita";

  # Keep `amane target` pointed at the flake sources so `amane dev` works.
  home.activation.amaneTarget = lib.hm.dag.entryAfter [ "writeBoundary" ] ''
    $DRY_RUN_CMD ${amanePkg}/bin/amane target ${amaneConfig}
  '';

  # Session runs the Nix-built shell; stop it before `amane dev` takes over.
  programs.bash.shellAliases.amane-dev = "pkill -x amane-shell; amane dev";

  services.mako.enable = false;
  services.polkit-gnome.enable = true;
  services.network-manager-applet.enable = true;
  xsession.preferStatusNotifierItems = true;

  xdg.configFile."niri/config.kdl".source = ../../config/niri.kdl;
}
