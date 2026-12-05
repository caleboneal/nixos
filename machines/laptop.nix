{ config, lib, pkgs, modulesPath, ... }:

{
  imports =
    [ (modulesPath + "/installer/scan/not-detected.nix") ];

  boot.initrd.availableKernelModules = [ "xhci_pci" "thunderbolt" "nvme" "uas" "sd_mod" ];
  boot.initrd.kernelModules = [ ];
  boot.kernelModules = [ "kvm-intel" ];
  boot.extraModulePackages = [ ];
  # Latest stable mainline kernel instead of the default LTS.
  boot.kernelPackages = pkgs.linuxPackages_latest;

  fileSystems."/" =
    { device = "/dev/disk/by-uuid/6a89cc86-4a78-4764-ac4a-503fc1b0fa8d";
      fsType = "ext4";
    };

  fileSystems."/boot" =
    { device = "/dev/disk/by-uuid/A037-8EE9";
      fsType = "vfat";
      options = [ "fmask=0077" "dmask=0077" ];
    };

  swapDevices = [ ];
  powerManagement.enable = true;

  nixpkgs.hostPlatform = lib.mkDefault "x86_64-linux";
  hardware.cpu.intel.npu.enable = true;
  hardware.cpu.intel.updateMicrocode = lib.mkDefault config.hardware.enableRedistributableFirmware;

  # Secure Boot via lanzaboote, which replaces systemd-boot and signs the boot
  # files with the keys in /var/lib/sbctl (create them with `sudo sbctl create-keys`).
  boot.loader.systemd-boot.enable = lib.mkForce false;
  boot.lanzaboote = {
    enable = true;
    pkiBundle = "/var/lib/sbctl";
  };
  boot.loader.efi.canTouchEfiVariables = true;

  networking.hostName = "caleb-laptop-nix";
  networking.networkmanager = {
    enable = true;
    wifi = {
      macAddress = "preserve";
      scanRandMacAddress = false;
    };
  };

  # Intel BE200 (8086:272b) fails to wake from D3cold after s2idle (lid close).
  # Logs show "timeout waiting for FW reset ACK (inta_hw=0xffffffff)" and Wi-Fi
  # stays dead until reboot. Keep the card out of D3cold so it resumes cleanly.
  # https://askubuntu.com/questions/1549520
  services.udev.extraRules = ''
    ACTION=="add", SUBSYSTEM=="pci", ATTR{vendor}=="0x8086", ATTR{device}=="0x272b", ATTR{d3cold_allowed}="0"
  '';

  hardware.bluetooth.enable = true;
  hardware.bluetooth.powerOnBoot = true;
  
  programs.niri.enable = true;
  # Secondary compositor; registers a "Hyprland" session in SDDM (niri stays the default).
  programs.hyprland.enable = true;

  # hyprlock authenticates through its own PAM service. Home Manager installs
  # the program, but cannot write this system file.
  security.pam.services.hyprlock = { };

  services.displayManager.sddm = {
    enable = true;
    wayland.enable = true;
    wayland.compositorCommand =
      let
        westonIni = (pkgs.formats.ini { }).generate "weston.ini" {
          libinput = {
            enable-tap = true;
            left-handed = false;
          };
          keyboard = {
            keymap_model = "pc104";
            keymap_layout = "us";
            keymap_variant = "";
            keymap_options = "terminate:ctrl_alt_bksp";
          };
        };
      in
      "${lib.getExe pkgs.weston} --shell=kiosk -c ${westonIni}";
  };
  services.displayManager.defaultSession = "niri";

  environment.systemPackages =
    let
      # Sets EFI BootNext to the "Windows Boot Manager" entry (looked up by label,
      # not number), then reboots. Needs root, see the sudo rule below.
      rebootToWindows = pkgs.writeShellApplication {
        name = "reboot-to-windows";
        runtimeInputs = [ pkgs.efibootmgr pkgs.gnugrep pkgs.gnused pkgs.systemd ];
        text = ''
          entry=$(efibootmgr | grep -m1 'Windows Boot Manager' | sed -E 's/^Boot([0-9A-Fa-f]{4}).*/\1/' || true)
          if [ -z "$entry" ]; then
            echo "No 'Windows Boot Manager' EFI entry found" >&2
            exit 1
          fi
          efibootmgr --bootnext "$entry"
          systemctl reboot
        '';
      };
    in
    [
      rebootToWindows
      pkgs.sbctl
    ];

  # Lets hyprlock's "Windows" button run the script without a password prompt.
  security.sudo.extraRules = [{
    users = [ "caleb" ];
    commands = [{
      command = "/run/current-system/sw/bin/reboot-to-windows";
      options = [ "NOPASSWD" ];
    }];
  }];

  # SilentSDDM with its default theme ("rei"). The module sets sddm.theme itself.
  programs.silentSDDM = {
    enable = true;
    theme = "default";
    # Keep weston (see the compositorCommand override above) instead of the
    # module's default kwin.
    wayland = {
      enable = true;
      compositor = "weston";
    };
    # Login screen image. The file is copied into the theme's backgrounds dir by basename.
    backgrounds.alaska = ../images/IMG_1799.png;
    # SilentSDDM shows the lock screen first and the login screen after a keypress,
    # each with its own background.
    settings.LockScreen.background = "IMG_1799.png";
    settings.LoginScreen.background = "IMG_1799.png";
  };

  security.rtkit.enable = true;
  services.pipewire = {
    enable = true;
    alsa.enable = true;
    alsa.support32Bit = true;
    pulse.enable = true;
  };


  fonts.packages = [ pkgs.dejavu_fonts ];

  users.users."caleb" = {
    isNormalUser = true;
    description = "Caleb O'Neal";
    extraGroups = [ "networkmanager" "wheel" ];
  };

  system.stateVersion = "26.05";
}
