{ pkgs, ... }:

{
  home.packages = with pkgs; [
    nautilus
    pavucontrol
    wl-clipboard
    xwayland-satellite
    gtkwave
  ];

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
        "col.active_border" = "rgb(89b4fa)";
        "col.inactive_border" = "rgb(45475a)";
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
        "$mod, Space, exec, fuzzel"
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
  programs.fuzzel.enable = true;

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
          font_color = "rgb(205, 214, 244)";
          inner_color = "rgb(30, 30, 46)";
          outer_color = "rgb(137, 180, 250)";
          check_color = "rgb(166, 227, 161)";
          fail_color = "rgb(243, 139, 168)";
        }
      ];

      label = [
        {
          monitor = "";
          text = "$TIME";
          font_size = 64;
          font_family = "\"DejaVu Sans\"";
          color = "rgb(205, 214, 244)";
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
          color = "rgb(137, 180, 250)";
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
          color = "rgb(243, 139, 168)";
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
          color = "rgb(166, 227, 161)";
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
  services.mako.enable = true;
  services.polkit-gnome.enable = true;
  services.network-manager-applet.enable = true;
  xsession.preferStatusNotifierItems = true;

  programs.waybar = {
    enable = true;
    systemd.enable = true;
    settings.mainBar = {
      layer = "top";
      position = "top";
      # Modules for the other compositor fail to start and are skipped.
      modules-left = [ "niri/workspaces" "niri/window" "hyprland/workspaces" "hyprland/window" ];
      modules-center = [ "clock" ];
      modules-right = [ "pulseaudio" "network" "tray" ];
      clock.format = "{:%a %b %d  %H:%M}";
      "niri/window".max-length = 60;
      pulseaudio = {
        format = "Volume {volume}%";
        format-muted = "Muted";
        on-click = "pavucontrol";
      };
      network = {
        format-ethernet = "{ifname}: {ipaddr}";
        format-wifi = "{essid} ({signalStrength}%)";
        format-disconnected = "Offline";
      };
    };
  };

  systemd.user.services.swaybg = {
    Unit = {
      Description = "Desktop wallpaper";
      After = [ "graphical-session.target" ];
      PartOf = [ "graphical-session.target" ];
      ConditionEnvironment = "WAYLAND_DISPLAY";
    };
    Service = {
      ExecStart = "${pkgs.swaybg}/bin/swaybg -m fill -i ${./images/IMG_1799.png}";
      Restart = "on-failure";
    };
    Install.WantedBy = [ "graphical-session.target" ];
  };

  xdg.configFile."niri/config.kdl".source = ./config/niri.kdl;
}
