{
  myLib,
  config,
  inputs,
  pkgs,
  lib,
  ...
}:
let
  inherit (pkgs.stdenv.hostPlatform) system;
  supported = lib.elem system inputs.coffee.lib.${system}.android.systems;
  androidSdk = inputs.coffee.lib.${system}.android.toolchain {
    acceptLicense = true;
  };
  sdkRoot = "${androidSdk}/libexec/android-sdk";
in
myLib.mkHomeModule {
  globalConfig = config;
  name = "lang.android";
  description = "Android SDK development environment";
  config = lib.mkIf supported {
    # Android SDK from coffee's data/android/android.json pins (cmdline-tools,
    # platform-tools, newest pinned build-tools and API platform). Google ships
    # no arm64 Linux host binaries, so this stays a no-op on aarch64-linux.
    home = {
      packages = [
        androidSdk
      ]
      ++ lib.optionals pkgs.stdenv.hostPlatform.isLinux [
        # Avoid colliding with coffee's python-toolchain bundled libncursesw.so.6.
        (lib.lowPrio pkgs.ncurses)
        pkgs.zlib
        pkgs.patchelf
      ];

      sessionVariables = {
        ANDROID_HOME = sdkRoot;
        ANDROID_SDK_ROOT = sdkRoot;
      };
    };
  };
}
