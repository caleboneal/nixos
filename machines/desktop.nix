{ config, lib, pkgs, modulesPath, ... }:

{
  imports = [
    (modulesPath + "/installer/scan/not-detected.nix")
    ../modules/autologin-niri.nix
  ];

  boot.initrd.availableKernelModules = [ "xhci_pci" "ahci" "nvme" "usbhid" "uas" "sd_mod" ];
  # Prefer the AMD dGPU early; the Intel iGPU has no connected outputs.
  boot.initrd.kernelModules = [ "amdgpu" ];
  boot.kernelModules = [ "kvm-intel" ];
  boot.extraModulePackages = [ ];

  fileSystems."/" =
    { device = "/dev/disk/by-uuid/cc6fbcf3-c86c-4b08-ae4d-cdc8c14b3250";
      fsType = "ext4";
    };

  fileSystems."/boot" =
    { device = "/dev/disk/by-uuid/8B13-9E1E";
      fsType = "vfat";
      options = [ "fmask=0077" "dmask=0077" ];
    };

  fileSystems."/mnt/storage" = {
    device = "/dev/disk/by-uuid/5d7667bb-85bb-4977-98a7-ec51f43bb701";
    fsType = "ext4";
    options = [ "nofail" "noatime" ];
  };

  swapDevices = [ { device = "/dev/disk/by-uuid/3d5a7597-a023-47d3-96d0-ea77fd56392b"; }];
  boot.resumeDevice = "/dev/disk/by-uuid/3d5a7597-a023-47d3-96d0-ea77fd56392b";
  powerManagement.enable = true;

  nixpkgs.hostPlatform = lib.mkDefault "x86_64-linux";
  hardware.cpu.intel.updateMicrocode = lib.mkDefault config.hardware.enableRedistributableFirmware;

  boot.loader.systemd-boot.enable = true;
  boot.loader.efi.canTouchEfiVariables = true;

  networking.hostName = "caleb-desktop-nix";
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
