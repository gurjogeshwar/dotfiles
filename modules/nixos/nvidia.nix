{
  pkgs,
  config,
  lib,
  ...
}:
let
  nvidiaDriverChannel = config.boot.kernelPackages.nvidiaPackages.stable;
in
lib.mkModule {
  globalConfig = config;
  name = "nixos.nvidia";
  description = "NixOS NVIDIA proprietary drivers";
  config = {
    services.xserver.videoDrivers = [ "nvidia" ];
    boot.kernelParams = [
      "nvidia-drm.modeset=1"
      "nvidia.NVreg_PreserveVideoMemoryAllocations=1"
      "nvidia.NVreg_RegistryDwords=PowerMizerEnable=0x1;PerfLevelSrc=0x2222;PowerMizerLevel=0x3;PowerMizerDefault=0x3;PowerMizerDefaultAC=0x3"
    ];
    boot.blacklistedKernelModules = [ "nouveau" ];
    # Do not force LIBVA_DRIVER_NAME, GBM_BACKEND, __GLX_VENDOR_LIBRARY_NAME,
    # or NVD_BACKEND globally on a hybrid Optimus laptop (card1=amdgpu drives
    # eDP-1). Use `nvidia-offload` per-app to route games to the RTX 3060.
    environment.variables = {
      XDG_SESSION_TYPE = "wayland";
      WLR_NO_HARDWARE_CURSORS = "1";
      NIXOS_OZONE_WL = "1";
      __GL_GSYNC_ALLOWED = "1";
      __GL_VRR_ALLOWED = "1";
      WLR_DRM_NO_ATOMIC = "1";
      MOZ_ENABLE_WAYLAND = "1";
    };
    nixpkgs.config.nvidia.acceptLicense = true;
    hardware = {
      nvidia = {
        open = false;
        nvidiaSettings = true;
        dynamicBoost.enable = true;
        powerManagement = {
          enable = true;
          finegrained = true;
        };
        modesetting.enable = true;
        package = nvidiaDriverChannel;
        forceFullCompositionPipeline = true;
        prime = {
          offload = {
            enable = true;
            enableOffloadCmd = true;
          };
          sync.enable = false;
          amdgpuBusId = "PCI:6:0:0";
          nvidiaBusId = "PCI:1:0:0";
        };
      };
      graphics = {
        enable = true;
        package = nvidiaDriverChannel;
        enable32Bit = true;
        extraPackages = with pkgs; [
          nvidia-vaapi-driver
          libva-vdpau-driver
          libvdpau-va-gl
          mesa
          egl-wayland
          vulkan-loader
          vulkan-validation-layers
          libva
        ];
      };
    };
    environment.systemPackages = with pkgs; [
      vulkan-tools
      mesa-demos
      libva-utils
    ];
  };
}
