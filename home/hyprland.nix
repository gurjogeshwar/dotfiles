{
  myLib,
  config,
  pkgs,
  lib,
  ...
}:
myLib.mkHomeModule {
  globalConfig = config;
  name = "desktop.hyprland";
  description = "Hyprland compositor with custom config symlink";
  config = {
    home.packages = with pkgs; [
      qt5.qtwayland
      qt6.qtwayland
      libsForQt5.qt5ct
      qt6Packages.qt6ct
      hyprshot
      hyprpicker
      swappy
      imv
      wf-recorder
      wlr-randr
      wl-clipboard
      brightnessctl
      gnome-themes-extra
      libva
      dconf
      wayland-utils
      wayland-protocols
      glib
      direnv
      meson
      hyprpolkitagent
      google-chrome
      # Idle timing only: amane supplies the lock screen and wallpaper layer.
      hypridle
      wl-clip-persist
    ];

    home.pointerCursor = {
      enable = true;
      name = "macOS";
      package = pkgs.apple-cursor;
      size = 24;
      gtk.enable = true;
      x11.enable = true;
    };

    dconf.settings."org/gnome/desktop/interface" = {
      color-scheme = "prefer-dark";
      gtk-theme = "Adwaita-dark";
    };

    gtk = {
      enable = true;
      theme = {
        name = "Adwaita-dark";
        package = pkgs.gnome-themes-extra;
      };
      gtk3.extraConfig.gtk-application-prefer-dark-theme = true;
      gtk4.extraConfig.gtk-application-prefer-dark-theme = true;
    };

    wayland.windowManager.hyprland = {
      enable = true;
      xwayland.enable = true;
      systemd.enable = false; # Handled by custom launch or lua config
    };

    # Disable HM-managed configs to allow symlinking the whole hypr directory
    xdg.configFile."hypr/.luarc.json".enable = lib.mkForce false;
    xdg.configFile."hypr/hyprland.lua".enable = lib.mkForce false;
    xdg.configFile."hypr/hyprland.conf".enable = lib.mkForce false;
    xdg.configFile."hypr/hypridle.conf".enable = lib.mkForce false;
    xdg.configFile."hypr/autostart.lua".enable = lib.mkForce false;
    xdg.configFile."hypr/envs.lua".enable = lib.mkForce false;
    xdg.configFile."hypr/keybindings.lua".enable = lib.mkForce false;
    xdg.configFile."hypr/looknfeel.lua".enable = lib.mkForce false;
    xdg.configFile."hypr/monitors.lua".enable = lib.mkForce false;
    xdg.configFile."hypr/windows.lua".enable = lib.mkForce false;

    xdg.configFile."hypr".source =
      config.lib.file.mkOutOfStoreSymlink "${config.home.homeDirectory}/dotfiles/config/hypr";
  };
}
