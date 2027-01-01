{
  lib,
  stdenv,
  fetchurl,
  autoPatchelfHook,
  makeWrapper,
  wayland,
  vulkan-loader,
  libxkbcommon,
  libx11,
  libxcb,
  fontconfig,
  icu,
  symlinkJoin,
  writeTextDir,
}:
let
  # Loaded dynamically at runtime via dlopen rather than listed as DT_NEEDED.
  loadedLibraries = [
    wayland
    vulkan-loader
    libxkbcommon
    libx11
    libxcb
    fontconfig
    icu
  ];
in
stdenv.mkDerivation (finalAttrs: {
  pname = "maia";
  version = "0.8.1";

  # Package the official prebuilt release instead of rebuilding the whole Rust
  # workspace on every profile switch.
  src = fetchurl {
    url = "https://github.com/yappologistic/Maia/releases/download/v${finalAttrs.version}/maia-${finalAttrs.version}-linux-x86_64.tar.gz";
    hash = "sha256-Y5XWBYXL6c+Slv8p6KWcJghQcqQ90isRB1qG6ZJXonw=";
  };

  sourceRoot = "maia-${finalAttrs.version}-linux-x86_64";

  nativeBuildInputs = [
    autoPatchelfHook
    makeWrapper
  ];
  buildInputs = [ stdenv.cc.cc.lib ];
  runtimeDependencies = loadedLibraries;

  dontBuild = true;
  dontConfigure = true;

  installPhase = ''
    runHook preInstall

    install -Dm755 bin/maia "$out/bin/maia"
    install -Dm644 share/applications/io.github.yappologistic.Maia.desktop \
      "$out/share/applications/io.github.yappologistic.Maia.desktop"
    substituteInPlace "$out/share/applications/io.github.yappologistic.Maia.desktop" \
      --replace-fail 'Exec=maia' "Exec=$out/bin/maia"
    install -Dm644 share/icons/hicolor/256x256/apps/io.github.yappologistic.Maia.png \
      "$out/share/icons/hicolor/256x256/apps/io.github.yappologistic.Maia.png"
    install -Dm644 share/metainfo/io.github.yappologistic.Maia.metainfo.xml \
      "$out/share/metainfo/io.github.yappologistic.Maia.metainfo.xml"
    install -Dm644 share/licenses/maia/LICENSE "$out/share/licenses/maia/LICENSE"
    install -Dm644 share/licenses/maia/THIRD-PARTY-NOTICES.txt \
      "$out/share/licenses/maia/THIRD-PARTY-NOTICES.txt"

    runHook postInstall
  '';

  postFixup = ''
    wrapProgram "$out/bin/maia" \
      --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath loadedLibraries}
  '';

  passthru = {
    fileChooserPortal = symlinkJoin {
      name = "maia-file-chooser-portal";
      paths = [
        (writeTextDir "share/xdg-desktop-portal/portals/maia.portal" ''
          [portal]
          DBusName=org.freedesktop.impl.portal.desktop.maia
          Interfaces=org.freedesktop.impl.portal.FileChooser;
        '')
        (writeTextDir "share/dbus-1/services/org.freedesktop.impl.portal.desktop.maia.service" ''
          [D-BUS Service]
          Name=org.freedesktop.impl.portal.desktop.maia
          Exec=${lib.getExe finalAttrs.finalPackage} --portal
        '')
      ];
    };
    fileManagerService =
      writeTextDir "share/dbus-1/services/io.github.yappologistic.Maia.FileManager1.service"
        ''
          [D-BUS Service]
          Name=org.freedesktop.FileManager1
          Exec=${lib.getExe finalAttrs.finalPackage} --fm1
        '';
  };

  meta = {
    description = "Fast, keyboard-first file manager with built-in previews";
    homepage = "https://github.com/yappologistic/Maia";
    license = lib.licenses.gpl3Plus;
    platforms = [ "x86_64-linux" ];
    sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
    mainProgram = "maia";
  };
})
