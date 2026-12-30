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

    # Needed by Strata (and other GTK/portal apps) for trash, recent files and
    # network/SFTP/SMB mounts exposed by GVfs.
    services.gvfs.enable = true;

    # Strata only executes `bwrap` from trusted system directories (including
    # /run/current-system/sw/bin), not from its own wrapped PATH or /nix/store.
    environment.systemPackages = [ pkgs.bubblewrap ];
  };
}
