{
  myLib,
  config,
  inputs,
  pkgs,
  lib,
  ...
}:
let
  cfg = config.desktop.amane;

  # amane's flake publishes an x86_64-linux package only, so this module is a
  # no-op on the aarch64-darwin host.
  amaneSystem = "x86_64-linux";
  amaneSupported = pkgs.stdenv.hostPlatform.system == amaneSystem;
  amanePkg = inputs.amane.packages.${amaneSystem}.default;

  # Hard requirements. Without these the shell renders but misbehaves:
  # `magick` drives floating-widget placement analysis, `curl` fetches
  # weather and album art.
  requiredTools = with pkgs; [
    imagemagick
    curl
  ];

  # One optional feature each. Every one of these is opt-in inside suzuha's
  # settings window, so they only matter once you switch a feature on.
  optionalTools = with pkgs; [
    cava # control-centre visualiser
    ffmpeg # image/video/audio conversion
    pulseaudio # pactl, for recording desktop + mic (the mixer uses amane's Audio API)
    wf-recorder # screen recording
    libnotify # notify-send, for pomodoro, recorder and USB device alerts
    pipewire # pw-play, for pomodoro chimes
    dconf # GTK theme switching
    hyprsunset # Night Shift warm color temperature toggle
    mpvpaper # video / live wallpaper playback
    playerctl # media key bindings
  ];

  # Everything below is gated on this one predicate: the module is enabled
  # *and* the host is a platform amane is packaged for. Gating only the
  # packages would still leak the autostart variable and the symlinks onto
  # Darwin, where nothing consumes them.
  active = cfg.enable && amaneSupported;

  autostarting = active && cfg.autostart;
in
# `myLib.mkHomeModule` only creates the `enable` flag, so the autostart opt-in
# is layered on afterwards as a sibling option.
myLib.mkHomeModule {
  globalConfig = config;
  name = "desktop.amane";
  description = "amane Rust desktop shell with the Hyprland/macOS-style config";
  config = {
    # Referencing the package on Darwin would force an x86_64-linux nixpkgs
    # evaluation for a shell that could never run.
    # The amane CLI wrapper carries its own cargo/rustc/pkg-config and link
    # paths for building the shell, so the user session only needs the runtime
    # helpers here.
    home.packages = lib.optionals active ( [ amanePkg ] ++ requiredTools ++ optionalTools );

    # The shell source lives in the dotfiles checkout. It has to be an
    # out-of-store symlink: `amane compile` writes a generated Cargo.toml,
    # a Cargo.lock and target/ next to src/ on every build, which a read-only
    # store copy could not accept.
    #
    # optionalAttrs rather than mkIf: naming a submodule attribute at all
    # instantiates it, and an instantiated submodule with no `source` still
    # shows up in home.file. Declaring nothing keeps the host clean.
    xdg.configFile = lib.optionalAttrs active {
      "amane".source =
        config.lib.file.mkOutOfStoreSymlink "${config.home.homeDirectory}/dotfiles/config/amane";
    };

    # suzuha persists settings here and rewrites them in place rather than
    # swapping in a new file, so a symlink survives an Apply from the
    # settings window and the dotfiles checkout stays the source of truth.
    xdg.stateFile = lib.optionalAttrs active {
      "amane/settings".source =
        config.lib.file.mkOutOfStoreSymlink "${config.home.homeDirectory}/dotfiles/config/amane/settings";
    };

    # config/hypr/autostart.lua reads this and spawns `amane run`. The flag is
    # opt-in because amane draws its own bar and notification daemon, and those
    # collide with waybar and swaync. swayosd is intentionally kept: keybinds
    # call swayosd-client for the volume/brightness OSD, which amane lacks.
    home.sessionVariables = lib.optionalAttrs autostarting {
      AMANE_AUTOSTART = "1";
    };

    warnings =
      lib.optional (autostarting && config.desktop.waybar.enable)
        "desktop.amane.autostart is on and desktop.waybar is still enabled: both draw a top bar. Set desktop.waybar.enable = false to hand the bar over."
      ++
        lib.optional (autostarting && config.desktop.swaync.enable)
          "desktop.amane.autostart is on and desktop.swaync is still enabled: both claim org.freedesktop.Notifications and only one wins, so notifications may land in swaync while amane's notification panel stays empty. Set desktop.swaync.enable = false to hand the daemon over.";
  };

  options.desktop.amane.autostart = myLib.mkBoolOpt false "Start the amane shell from Hyprland's autostart (needs AMANE_AUTOSTART in autostart.lua)";
}
