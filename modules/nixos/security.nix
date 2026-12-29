{ config, lib, ... }:
lib.mkModule {
  globalConfig = config;
  name = "nixos.security";
  description = "NixOS basic security settings";
  config = {
    security = {
      # amane's lock screen authenticates through the standard `login` PAM
      # service, so no separate hyprlock PAM entry is needed.
      rtkit.enable = true;
    };
  };
}
