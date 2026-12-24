{
  myLib,
  pkgs,
  lib,
  config,
  ...
}:
myLib.mkHomeModule {
  globalConfig = config;
  name = "versionControl.git.gh";
  description = "Enable GitHub CLI tool (gh)";
  enableDefault = config.versionControl.git.enable;
  config = {
    programs.gh = {
      enable = true;
      settings = {
        git_protocol = "ssh";
      };
      gitCredentialHelper = {
        enable = true;
      };
      extensions = with pkgs; [
        gh-actions-lock
        gh-dash
        gh-notify
        gh-s
        gh-f
      ];
    };
  };
}
