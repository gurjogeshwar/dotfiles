{
  config,
  pkgs,
  lib,
  ...
}:
{
  imports = [
    ../../home
    ./secrets
  ];

  lang = {
    go.enable = true;
    rust.enable = true;
    node.enable = true;
    python.enable = true;
    lua.enable = true;
    android.enable = true;
  };

  versionControl.git.enable = true;

  cli = {
    enable = true;
    lazydocker.enable = true;
    yazi.enable = true;
    tmux.enable = true;
  };
  desktop = {
    hyprland.enable = true;
    vicinae.enable = true;
    amane = {
      enable = true;
      autostart = true;
    };
    waybar.enable = false;
    swaync.enable = false;
    swayosd.enable = false;
    fileManagers.enable = true;
  };
  media.spicetify.enable = true;
  network = {
    impala.enable = true;
    bluetui.enable = true;
  };
  terminal = {
    ghostty.enable = true;
    rex.enable = true;
  };
  shell.zsh.enable = true;
  shell.tools = {
    enable = true;
    atuin.enable = true;
    direnv.enable = true;
  };

  # Keep SOPS secrets enabled so secrets can be added later.
  secrets.sops.enable = true;

  home.username = "grax";
  home.homeDirectory = "/home/grax";

  home.packages = with pkgs; [
    rayburst
  ];
  home.file = {
    ".steam/root/compatibilitytools.d/Proton-CachyOS".source = pkgs.proton-cachyos-bin.steamcompattool;
  };

  xdg.configFile."heroic/tools/proton/Proton-CachyOS".source =
    pkgs.proton-cachyos-bin.steamcompattool;

  home.customDirs = [
    ".config/sops/age"
    "personal"
    { "personal/media" = "Movies/media"; }
    "personal/obsidian"
    "personal/projects"
    "personal/playground"
    "Pictures/wallpapers"
    "workspace"
    "workspace/docs"
  ];

  home.sessionVariables = {
    XDG_CONFIG_HOME = "$HOME/.config";
    SHELL = "${pkgs.zsh}/bin/zsh";
  };

  home.sessionPath = [
    "$HOME/.nix-profile/bin"
    "$HOME/.cargo/bin"
  ];

  xdg.userDirs = {
    enable = true;
    createDirectories = true;
  };

  programs.home-manager.enable = true;
  home.stateVersion = "26.11";
}
