{
  myLib,
  config,
  inputs,
  pkgs,
  lib,
  ...
}:
myLib.mkHomeModule {
  globalConfig = config;
  name = "desktop.fileManagers";
  description = "Strata and Maia file managers with macOS-style previews";

  imports = [ inputs.strata.homeModules.default ];

  # Both packages are Linux-only. Keeping the whole configuration behind this
  # guard lets hosts/coffee (aarch64-darwin) share home/default.nix unchanged.
  config = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    programs.strata = {
      enable = true;
      # Use the release binary packaged in pkgs/strata.nix, while still using
      # Strata's module for MIME/portal/FileManager1 wiring.
      package = pkgs.strata;
      # Folder picks in portal-aware apps use Strata's own chooser.
      fileChooserPortal.enable = true;
      # "Show in folder" from other apps lands in Strata.
      fileManagerService.enable = true;
      # inode/directory defaults to Strata in xdg.mimeApps.
      defaultFileManager = true;
    };

    # Secondary file manager: fast, keyboard-first, with Space/F3 previews.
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
