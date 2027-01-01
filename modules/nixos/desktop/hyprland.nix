{
  config,
  lib,
  pkgs,
  ...
}:
lib.mkModule {
  globalConfig = config;
  name = "nixos.desktop.hyprland";
  description = "NixOS Hyprland desktop environment";
  config = {
    # Use nixpkgs' Hyprland and portal packages rather than the upstream
    # flake input: nixpkgs builds are available from cache.nixos.org, while
    # upstream flake revisions often build from source locally.
    programs.hyprland = {
      enable = true;
      withUWSM = true;
    };
    services.displayManager.defaultSession = "hyprland";

    # Needed by Maia (and other GTK/portal apps) for trash, recent files and
    # network/SFTP/SMB mounts exposed by GVfs.
    services.gvfs.enable = true;
  };
}
