{
  lib,
  stdenv,
  fetchurl,
  autoPatchelfHook,
  makeWrapper,
  runCommand,
  glib,
  gdk-pixbuf,
  gsettings-desktop-schemas,
  librsvg,
  libxkbcommon,
  wayland,
  vulkan-loader,
  fontconfig,
  libpulseaudio,
  alsa-lib,
  libx11,
  libxcursor,
  libxi,
  libxrandr,
  libxcb,
  bubblewrap,
  ffmpeg,
  ffmpegthumbnailer,
  imagemagick,
  libraw,
  squashfsTools,
  util-linux,
  coreutils,
  xdg-utils,
}:
let
  # Programs Strata's preview sandbox and document/media plugins call by name.
  helpers = [
    ffmpeg
    ffmpegthumbnailer
    imagemagick
    libraw
    squashfsTools
    util-linux
    coreutils
    fontconfig
    bubblewrap
    xdg-utils
  ];

  # Loaded dynamically at runtime rather than listed as NEEDED entries.
  loadedLibraries = [
    wayland
    libxkbcommon
    vulkan-loader
    fontconfig
    libpulseaudio
    alsa-lib
    libx11
    libxcursor
    libxi
    libxrandr
    libxcb
  ];

  # Small service-file packages, matching Strata's own flake module. The
  # module installs them only when the corresponding integration is enabled.
  integrationFiles =
    name: strata: files:
    runCommand "strata-${name}" { inherit strata; } (
      lib.concatMapStrings (
        { source, target }:
        ''
          install -Dm644 ${source} "$out/${target}"
          substituteInPlace "$out/${target}" \
            --replace-quiet /usr/bin/strata "${lib.getExe strata}" \
            --replace-quiet @STRATA_EXECUTABLE@ "${lib.getExe strata}"
        ''
      ) files
    );
in
stdenv.mkDerivation (finalAttrs: {
  pname = "strata";
  version = "1.5.1";

  # Use the official prebuilt release rather than rebuilding the whole Rust
  # workspace (which also pulls git dependencies) on every profile switch.
  src = fetchurl {
    url = "https://github.com/lgse/strata/releases/download/v${finalAttrs.version}/strata-${finalAttrs.version}-x86_64-unknown-linux-gnu.tar.gz";
    hash = "sha256-ePuldB68bDBPUYmGx/YBGze9Vwgf6NoDCJv9IcYzOwE=";
  };

  sourceRoot = "strata-${finalAttrs.version}-x86_64-unknown-linux-gnu";

  nativeBuildInputs = [
    autoPatchelfHook
    makeWrapper
  ];

  buildInputs = [
    stdenv.cc.cc.lib
    glib
    gdk-pixbuf
    libxkbcommon
  ];

  runtimeDependencies = loadedLibraries;

  dontBuild = true;
  dontConfigure = true;

  installPhase = ''
    runHook preInstall

    install -Dm755 strata "$out/bin/strata"
    install -Dm644 io.github.lgse.Strata.desktop \
      "$out/share/applications/io.github.lgse.Strata.desktop"
    substituteInPlace "$out/share/applications/io.github.lgse.Strata.desktop" \
      --replace-fail 'Exec=strata' "Exec=$out/bin/strata"
    install -Dm644 io.github.lgse.Strata.svg \
      "$out/share/icons/hicolor/scalable/apps/io.github.lgse.Strata.svg"

    install -d "$out/share/strata"
    cp -r plugins "$out/share/strata/plugins"
    chmod -R u+w "$out/share/strata/plugins"

    install -Dm644 io.github.lgse.Strata.FileManager1.service \
      "$out/share/strata/io.github.lgse.Strata.FileManager1.service"
    install -Dm644 portal/strata.portal "$out/share/strata/portal/strata.portal"
    install -Dm644 portal/org.freedesktop.impl.portal.desktop.strata.service.in \
      "$out/share/strata/portal/org.freedesktop.impl.portal.desktop.strata.service.in"
    install -Dm644 portal/portals.conf "$out/share/strata/portal/portals.conf"

    install -Dm644 LICENSE "$out/share/licenses/strata/LICENSE"
    install -Dm644 THIRD_PARTY_LICENSES.md "$out/share/licenses/strata/THIRD_PARTY_LICENSES.md"
    install -Dm644 UnRAR.txt "$out/share/licenses/strata/UnRAR.txt"

    runHook postInstall
  '';

  postFixup = ''
    wrapProgram "$out/bin/strata" \
      --prefix PATH : ${lib.makeBinPath helpers} \
      --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath loadedLibraries} \
      --set GDK_PIXBUF_MODULE_FILE "${librsvg}/lib/gdk-pixbuf-2.0/2.10.0/loaders.cache" \
      --set STRATA_SANDBOX_ROOT "/nix/store" \
      --set STRATA_SANDBOX_PATH "${lib.makeBinPath helpers}" \
      --set STRATA_SANDBOX_PRLIMIT "${lib.getBin util-linux}/bin/prlimit" \
      --set STRATA_SANDBOX_GDK_PIXBUF_MODULE_FILE "${librsvg}/lib/gdk-pixbuf-2.0/2.10.0/loaders.cache" \
      --prefix XDG_DATA_DIRS : "$out/share:${gsettings-desktop-schemas}/share"
  '';

  passthru = {
    fileChooserPortal = integrationFiles "file-chooser-portal" finalAttrs.finalPackage [
      {
        source = "${finalAttrs.finalPackage}/share/strata/portal/strata.portal";
        target = "share/xdg-desktop-portal/portals/strata.portal";
      }
      {
        source = "${finalAttrs.finalPackage}/share/strata/portal/org.freedesktop.impl.portal.desktop.strata.service.in";
        target = "share/dbus-1/services/org.freedesktop.impl.portal.desktop.strata.service";
      }
    ];
    fileManagerService = integrationFiles "file-manager-service" finalAttrs.finalPackage [
      {
        source = "${finalAttrs.finalPackage}/share/strata/io.github.lgse.Strata.FileManager1.service";
        target = "share/dbus-1/services/io.github.lgse.Strata.FileManager1.service";
      }
    ];
  };

  meta = {
    description = "Fast, keyboard-first file manager with rich previews";
    homepage = "https://github.com/lgse/strata";
    # Upstream releases bundle UnRAR support, so the UnRAR license applies too.
    license = [
      lib.licenses.mit
      lib.licenses.unfreeRedistributable
    ];
    platforms = [ "x86_64-linux" ];
    sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
    mainProgram = "strata";
  };
})
