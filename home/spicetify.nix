{
  myLib,
  lib,
  config,
  inputs,
  pkgs,
  ...
}:
let
  spicePkgs = inputs.spicetify-nix.legacyPackages.${pkgs.stdenv.hostPlatform.system};
in
myLib.mkHomeModule {
  globalConfig = config;
  name = "media.spicetify";
  description = "Spotify client customizer (Linux only)";
  config = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    programs.spicetify = {
      enable = true;
      # Required so Spicetify Marketplace can install/switch themes in-app
      theme = {
        name = "marketplace";
        src = pkgs.writeTextDir "color.ini" "";
        injectCss = true;
        injectThemeJs = true;
        replaceColors = true;
        homeConfig = true;
        overwriteAssets = false;
      };

      enabledExtensions = with spicePkgs.extensions; [
        shuffle
        keyboardShortcut
      ];

      enabledCustomApps = with spicePkgs.apps; [
        marketplace
      ];
    };
  };
}
// {
  imports = [ inputs.spicetify-nix.homeManagerModules.default ];
}
