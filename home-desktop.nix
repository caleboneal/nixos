{ pkgs, ... }:

{
  home.packages = with pkgs; [
    nautilus
    pavucontrol
    wl-clipboard
    xwayland-satellite
    gtkwave
  ];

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
      modules-left = [ "niri/workspaces" "niri/window" ];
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
