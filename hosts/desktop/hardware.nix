{ config, lib, pkgs, modulesPath, ... }:

{
  imports = [
    (modulesPath + "/installer/scan/not-detected.nix")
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
}
