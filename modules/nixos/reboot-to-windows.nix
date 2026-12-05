{ pkgs, ... }:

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
{
  environment.systemPackages = [ rebootToWindows ];

  # Lets the amane lock screen "Windows" button run the script without a password prompt.
  security.sudo.extraRules = [{
    users = [ "caleb" ];
    commands = [{
      command = "/run/current-system/sw/bin/reboot-to-windows";
      options = [ "NOPASSWD" ];
    }];
  }];
}
