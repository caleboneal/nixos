{ pkgs, config, lib, epochshell, ... }:

let
  # Quickshell from EpochShell is built against unstable Qt; GraphicalEffects lives in qt5compat.
  # Match that nixpkgs so the QML module ABI lines up with the wrapped binary.
  epkgs = import epochshell.inputs.nixpkgs {
    system = pkgs.stdenv.hostPlatform.system;
  };
  qt5compatQml = "${epkgs.qt6.qt5compat}/lib/qt-6/qml";
in
{
  home.packages = with pkgs; [
    nautilus
    pavucontrol
    wl-clipboard
    xwayland-satellite
    gtkwave
    # Freedesktop icons for the bar / launcher (Nerd Font covers glyph icons).
    adwaita-icon-theme
    papirus-icon-theme
    # Also via HM so a user activation (no sudo) is enough before nixos-rebuild.
    nerd-fonts.jetbrains-mono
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

  # Secondary compositor (niri is the default session). The package and portal come
  # from the NixOS `programs.hyprland` module, so Home Manager only writes the config.
  wayland.windowManager.hyprland = {
    enable = true;
    package = null;
    portalPackage = null;
    # Hyprland 0.55 also supports a Lua config (the module's default); the settings
    # below are hyprlang, so generate hyprland.conf instead.
    configType = "hyprlang";
    settings = {
      "$mod" = "SUPER";

      monitor = [
        "desc:ASUSTek COMPUTER INC VG259QM M4LMQS208372, 1920x1080@239.76, auto, 1"
        ", preferred, auto, 1"
      ];

      input = {
        kb_layout = "us";
        numlock_by_default = true;
        follow_mouse = 1;
        touchpad = {
          natural_scroll = true;
          tap-to-click = true;
        };
      };

      general = {
        layout = "scrolling";
        gaps_in = 4;
        gaps_out = 8;
        border_size = 2;
        # Ayu Dark
        "col.active_border" = "rgb(57,186,230)";
        "col.inactive_border" = "rgb(27,31,41)";
      };

      scrolling = {
        column_width = 1.0;
        explicit_column_widths = "0.333, 0.5, 0.667, 1.0";
        fullscreen_on_one_column = true;
        follow_focus = true;
      };

      misc.disable_hyprland_logo = true;

      bind = [
        "$mod, Return, exec, ghostty"
        "$mod, Space, exec, epochctl launcher open"
        "$mod, E, exec, nautilus"
        "$mod, S, exec, zen-beta"
        "$mod, L, exec, hyprlock"
        "$mod, Q, killactive"
        "$mod SHIFT, E, exit"
        "$mod, V, togglefloating"
        "$mod, F, fullscreen, 1"
        "$mod SHIFT, F, fullscreen, 0"

        # Scrolling layout: left/right move between columns, up/down within one.
        "$mod, Left, layoutmsg, focus l"
        "$mod, Right, layoutmsg, focus r"
        "$mod, Up, layoutmsg, focus u"
        "$mod, Down, layoutmsg, focus d"
        "$mod SHIFT, Left, layoutmsg, swapcol l"
        "$mod SHIFT, Right, layoutmsg, swapcol r"
        "$mod SHIFT, Up, movewindow, u"
        "$mod SHIFT, Down, movewindow, d"
        "$mod, R, layoutmsg, colresize +conf"
        "$mod, Minus, layoutmsg, colresize -0.1"
        "$mod, Equal, layoutmsg, colresize +0.1"
        "$mod, Comma, layoutmsg, promote"

        "$mod, Page_Down, workspace, e+1"
        "$mod, Page_Up, workspace, e-1"
        "$mod SHIFT, Page_Down, movetoworkspace, e+1"
        "$mod SHIFT, Page_Up, movetoworkspace, e-1"
      ]
      ++ builtins.concatLists (builtins.genList (i:
        let n = toString (i + 1); in [
          "$mod, ${n}, workspace, ${n}"
          "$mod SHIFT, ${n}, movetoworkspace, ${n}"
        ]) 5);

      bindm = [
        "$mod, mouse:272, movewindow"
        "$mod, mouse:273, resizewindow"
      ];

      bindel = [
        ", XF86AudioRaiseVolume, exec, wpctl set-volume -l 1.0 @DEFAULT_AUDIO_SINK@ 5%+"
        ", XF86AudioLowerVolume, exec, wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-"
      ];

      bindl = [
        ", XF86AudioMute, exec, wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"
        ", XF86AudioMicMute, exec, wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle"
      ];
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

  # Quickshell desktop shell (bar / launcher / notifications / wallpaper).
  programs.epochshell = {
    enable = true;
    settings = {
      theme = "ayu-dark";
      fontFamily = "JetBrainsMono Nerd Font Propo";
      barOpacity = 0.85;
      blur = true;
      blurPopups = true;
    };
    wallpaper = {
      backend = "shell";
      fitMode = "cover";
      directories = [ "${config.xdg.dataHome}/wallpapers" ];
    };
    epochoxide.settings = {
      icon_theme = "Papirus-Dark";
    };
    # Keep hypridle + hyprlock (custom Windows reboot actions on the lock screen).
    idle.enable = false;
  };

  # Upstream ships ayu-dark disabled; enable it as a user theme.
  xdg.dataFile."epochshell/themes/ayu-dark.toml".source = ./config/ayu-dark.toml;

  xdg.dataFile."wallpapers/IMG_1799.png".source = ./images/IMG_1799.png;
  xdg.dataFile."wallpapers/Supergirl.png".source = ./images/Supergirl.png;

  # useUserPackages only refreshes /etc/profiles on nixos-rebuild; link icons into
  # XDG_DATA_HOME so EpochShell sees Papirus without waiting for that.
  xdg.dataFile."icons/Papirus".source =
    "${pkgs.papirus-icon-theme}/share/icons/Papirus";
  xdg.dataFile."icons/Papirus-Dark".source =
    "${pkgs.papirus-icon-theme}/share/icons/Papirus-Dark";
  xdg.dataFile."icons/Adwaita".source =
    "${pkgs.adwaita-icon-theme}/share/icons/Adwaita";

  # Seed Ayu wallpaper once; later picks from the shell strip win.
  home.activation.epochshellWallpaperDefault = lib.hm.dag.entryAfter [ "writeBoundary" ] ''
    state="''${XDG_STATE_HOME:-$HOME/.local/state}/epochshell/wallpaper"
    if [ ! -f "$state" ]; then
      mkdir -p "$(dirname "$state")"
      printf '%s\n' "${config.xdg.dataHome}/wallpapers/IMG_1799.png" > "$state"
    fi
  '';

  programs.hyprlock = {
    enable = true;
    settings = {
      general = {
        hide_cursor = true;
        ignore_empty_input = true;
      };

      background = [
        {
          monitor = "";
          path = "screenshot";
          blur_passes = 3;
          blur_size = 8;
        }
      ];

      input-field = [
        {
          monitor = "";
          size = "200, 50";
          position = "0, -80";
          halign = "center";
          valign = "center";
          rounding = 8;
          outline_thickness = 2;
          dots_center = true;
          fade_on_empty = false;
          font_family = "\"DejaVu Sans\"";
          placeholder_text = "Password";
          fail_text = "$PAMFAIL";
          # Ayu Dark
          font_color = "rgb(191, 189, 182)";
          inner_color = "rgb(13, 16, 23)";
          outer_color = "rgb(57, 186, 230)";
          check_color = "rgb(170, 217, 76)";
          fail_color = "rgb(217, 87, 87)";
        }
      ];

      label = [
        {
          monitor = "";
          text = "$TIME";
          font_size = 64;
          font_family = "\"DejaVu Sans\"";
          color = "rgb(191, 189, 182)";
          position = "0, 80";
          halign = "center";
          valign = "center";
        }
        {
          monitor = "";
          text = "Restart";
          onclick = "systemctl reboot";
          font_size = 18;
          font_family = "\"DejaVu Sans\"";
          color = "rgb(89, 194, 255)";
          position = "-140, 60";
          halign = "center";
          valign = "bottom";
        }
        {
          monitor = "";
          text = "Shutdown";
          onclick = "systemctl poweroff";
          font_size = 18;
          font_family = "\"DejaVu Sans\"";
          color = "rgb(217, 87, 87)";
          position = "0, 60";
          halign = "center";
          valign = "bottom";
        }
        {
          monitor = "";
          text = "Windows";
          onclick = "sudo /run/current-system/sw/bin/reboot-to-windows";
          font_size = 18;
          font_family = "\"DejaVu Sans\"";
          color = "rgb(170, 217, 76)";
          position = "140, 60";
          halign = "center";
          valign = "bottom";
        }
      ];
    };
  };

  services.hypridle = {
    enable = true;
    settings = {
      general = {
        lock_cmd = "pidof hyprlock || ${pkgs.hyprlock}/bin/hyprlock";
        before_sleep_cmd = "loginctl lock-session";
        after_sleep_cmd = "${pkgs.niri}/bin/niri msg action power-on-monitors";
      };

      listener = [
        {
          timeout = 300;
          on-timeout = "loginctl lock-session";
        }
        {
          timeout = 330;
          on-timeout = "${pkgs.niri}/bin/niri msg action power-off-monitors";
          on-resume = "${pkgs.niri}/bin/niri msg action power-on-monitors";
        }
      ];
    };
  };

  # EpochShell is the notification server; avoid a second daemon.
  services.mako.enable = false;
  # EpochShell registers its own polkit agent.
  services.polkit-gnome.enable = false;
  services.network-manager-applet.enable = true;
  xsession.preferStatusNotifierItems = true;

  programs.waybar.enable = false;

  # Upstream quickshell wrap omits qt5compat; EpochShell imports Qt5Compat.GraphicalEffects.
  systemd.user.services.epochshell.Service.Environment = [
    "NIXPKGS_QT6_QML_IMPORT_PATH=${qt5compatQml}"
  ];

  xdg.configFile."niri/config.kdl".source = ./config/niri.kdl;
}
