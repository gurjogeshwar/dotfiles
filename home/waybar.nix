{
  myLib,
  config,
  pkgs,
  lib,
  ...
}:
myLib.mkHomeModule {
  globalConfig = config;
  name = "desktop.waybar";
  description = "Waybar status bar with custom config symlink";
  config = {
    home.packages = with pkgs; [
      waybar
      networkmanagerapplet
      blueman
      pavucontrol
      playerctl
      vivid
    ];

    programs.waybar = {
      enable = true;
      systemd.enable = true;
    };

    # Disable HM-managed configs to allow symlinking the whole waybar directory
    xdg.configFile."waybar/config".enable = lib.mkForce false;
    xdg.configFile."waybar/style.css".enable = lib.mkForce false;

    # Symlink the waybar directory
    xdg.configFile."waybar".source =
      config.lib.file.mkOutOfStoreSymlink "${config.home.homeDirectory}/dotfiles/config/waybar";

    wayland.windowManager.hyprland.settings.exec-once = [
      "nm-applet"
      "blueman-applet"
    ];
  };
}
