{
  myLib,
  config,
  pkgs,
  lib,
  ...
}:
myLib.mkHomeModule {
  globalConfig = config;
  name = "cli.nh";
  description = "nh Nix helper tools";
  enableDefault = config.cli.enable or false;
  config = {
    programs.nh = {
      enable = true;
      clean = {
        # Deterministic Nix garbage collection retention is configured in the
        # system NixOS module.
        enable = !pkgs.stdenv.hostPlatform.isDarwin;
      };
      # Use path: so Nix avoids libgit2 when the repo uses Git's sha256 object format.
      flake = "path:${config.home.homeDirectory}/dotfiles";
    };
  };
}
