{
  myLib,
  config,
  pkgs,
  lib,
  ...
}:
myLib.mkHomeModule {
  globalConfig = config;
  name = "desktop.fileManagers";
  description = "Maia file manager with macOS-style previews";

  # Maia is Linux-only. Keeping the whole configuration behind this guard
  # lets hosts/coffee (aarch64-darwin) share home/default.nix unchanged.
  config = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    # Set Maia as the default handler for folders (inode/directory).
    xdg.mimeApps = {
      enable = true;
      defaultApplications."inode/directory" = [ "io.github.yappologistic.Maia.desktop" ];
    };

    # Open and Save dialogs in portal-aware apps use Maia's picker, with
    # fallback to other installed portals.
    xdg.portal = {
      enable = true;
      extraPortals = [ pkgs.maia.passthru.fileChooserPortal ];
      config.common."org.freedesktop.impl.portal.FileChooser" = "maia;*";
    };

    # "Show in folder" (org.freedesktop.FileManager1) opens Maia.
    xdg.dataFile."dbus-1/services/io.github.yappologistic.Maia.FileManager1.service".source =
      "${pkgs.maia.passthru.fileManagerService}/share/dbus-1/services/io.github.yappologistic.Maia.FileManager1.service";

    # Fast, keyboard-first file manager with Space/F3 previews.
    # libarchive (bsdtar) powers archive browsing/extraction in Maia;
    # _7zz (official 7-Zip) provides reliable ZIP64/.7z/password support;
    # ripunzip enables parallel multi-threaded .zip extraction; unzip is a fallback.
    home.packages = with pkgs; [
      maia
      libarchive
      _7zz
      ripunzip
      unzip
    ];
  };
}
