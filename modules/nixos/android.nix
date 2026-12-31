{
  pkgs,
  config,
  lib,
  ...
}:
lib.mkModule {
  globalConfig = config;
  name = "nixos.android";
  description = "Android ADB, Fastboot, and USB flashing tools";
  config = {
    environment.systemPackages = with pkgs; [
      android-tools # adb, fastboot, mke2fs, make_f2fs, etc.
      usbutils # lsusb for USB VID:PID detection
    ];

    # Group for non-seat / SSH access alongside systemd's built-in uaccess rules.
    users.groups.adbusers = { };

    # Note: pkgs.android-udev-rules was removed in nixpkgs because systemd's
    # built-in 70-uaccess.rules already matches standard ADB/Fastboot USB
    # interfaces (*:dc0201:*, *:ff4201:*, *:ff4203:*). These extra rules add
    # adbusers group access (for SSH/headless sessions) and cover Qualcomm
    # EDL 9008 mode, which systemd's built-in rules do not tag with uaccess.
    services.udev.extraRules = ''
      # Android ADB / Fastboot interfaces (group access + uaccess)
      SUBSYSTEM=="usb", ENV{ID_USB_INTERFACES}=="*:dc0201:*|*:ff4201:*|*:ff4203:*", MODE="0660", GROUP="adbusers", TAG+="uaccess"
      # Google & Lenovo USB vendor fallback (quirky recovery/bootloader descriptors)
      SUBSYSTEM=="usb", ATTR{idVendor}=="18d1", MODE="0660", GROUP="adbusers", TAG+="uaccess"
      SUBSYSTEM=="usb", ATTR{idVendor}=="17ef", MODE="0660", GROUP="adbusers", TAG+="uaccess"
      # Qualcomm EDL / QDLoader 9008 rescue mode (e.g. Lenovo TB-X505X / Snapdragon)
      SUBSYSTEM=="usb", ATTR{idVendor}=="05c6", ATTR{idProduct}=="9008", MODE="0660", GROUP="adbusers", TAG+="uaccess", ENV{ID_MM_DEVICE_IGNORE}="1"
    '';
  };
}
