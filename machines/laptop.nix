{ config, lib, pkgs, modulesPath, ... }:

{
  imports = [
    (modulesPath + "/installer/scan/not-detected.nix")
    ../modules/autologin-niri.nix
  ];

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

  hardware.bluetooth.enable = true;
  hardware.bluetooth.powerOnBoot = true;

  programs.niri.enable = true;

  programs.steam = {
    enable = true;
    remotePlay.openFirewall = true;
    localNetworkGameTransfers.openFirewall = true;
  };
  # 32-bit GL/Vulkan for Proton and older Steam titles.
  hardware.graphics.enable32Bit = true;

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

  # Lets the amane lock screen "Windows" button run the script without a password prompt.
  security.sudo.extraRules = [{
    users = [ "caleb" ];
    commands = [{
      command = "/run/current-system/sw/bin/reboot-to-windows";
      options = [ "NOPASSWD" ];
    }];
  }];

  security.rtkit.enable = true;
  services.pipewire = {
    enable = true;
    alsa.enable = true;
    alsa.support32Bit = true;
    pulse.enable = true;
  };

  fonts.packages = [
    pkgs.dejavu_fonts
    pkgs.noto-fonts
    pkgs.noto-fonts-cjk-sans
    pkgs.noto-fonts-emoji
    pkgs.nerd-fonts.jetbrains-mono
  ];

  users.users."caleb" = {
    isNormalUser = true;
    description = "Caleb O'Neal";
    extraGroups = [ "networkmanager" "wheel" ];
  };

  system.stateVersion = "26.05";
}
