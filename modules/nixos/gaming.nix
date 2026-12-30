{
  inputs,
  config,
  lib,
  pkgs,
  ...
}:
lib.mkModule {
  globalConfig = config;
  name = "nixos.gaming";
  description = "Gaming stack with CachyOS kernel, Steam, Heroic, Lutris, Gamescope, MangoHud, GameMode, and Proton-CachyOS";
  config = {
    nixpkgs.overlays = [
      inputs.nix-cachyos-kernel.overlays.pinned
    ];

    boot.kernelPackages = pkgs.cachyosKernels.linuxPackages-cachyos-latest;

    programs.gamemode = {
      enable = true;
      settings.general = {
        inhibit_screensaver = 0;
        # CachyOS kernel already sets kernel.split_lock_mitigate = 0, so avoid
        # spawning pkexec for procsysctl on every launch.
      };
    };

    # ASUS TUF A15 (FA506QM) thermal/fan profiles and battery charge limit control
    services.asusd.enable = true;

    # Auto-prioritize games and background processes alongside the CachyOS kernel
    services.ananicy = {
      enable = true;
      package = pkgs.ananicy-cpp;
      rulesProvider = pkgs.ananicy-rules-cachyos;
    };

    programs.gamescope = {
      enable = true;
      capSysNice = true;
    };

    programs.steam = {
      enable = true;
      extraCompatPackages = [ pkgs.proton-cachyos-bin ];
      protontricks.enable = true;
    };

    hardware.steam-hardware.enable = true;
    hardware.graphics.enable32Bit = lib.mkDefault true;

    # Keep a 10 GB NVIDIA shader cache so compiled DX12/Vulkan shaders aren't evicted.
    environment.sessionVariables = {
      __GL_SHADER_DISK_CACHE = "1";
      __GL_SHADER_DISK_CACHE_SKIP_CLEANUP = "1";
      __GL_SHADER_DISK_CACHE_SIZE = "10737418240";
    };

    environment.systemPackages = with pkgs; [
      (heroic.override {
        extraPkgs = pkgs': [
          pkgs'.gamemode
          pkgs'.mangohud
          pkgs'.gamescope
          pkgs'.winetricks
        ];
        extraEnv = {
          STEAM_EXTRA_COMPAT_TOOLS_PATHS = "${proton-cachyos-bin.steamcompattool}";
          __GL_SHADER_DISK_CACHE = "1";
          __GL_SHADER_DISK_CACHE_SKIP_CLEANUP = "1";
          __GL_SHADER_DISK_CACHE_SIZE = "10737418240";
        };
      })
      (lutris.override {
        extraPkgs = pkgs': [
          pkgs'.gamemode
          pkgs'.mangohud
          pkgs'.gamescope
          pkgs'.winetricks
        ];
      })
      mangohud
      winetricks
      goverlay
      protonplus
      nvtop
      recomplauncher
      shadps4-qtlauncher
      shadps4plus-pkg-extractor
    ];
  };
}
