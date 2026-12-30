{
  lib,
  appimageTools,
  fetchurl,
  makeDesktopItem,
  symlinkJoin,
  writeShellApplication,
  zenity,
}:
let
  pname = "shadps4plus-pkg-extractor";
  version = "1.1";

  src = fetchurl {
    url = "https://github.com/AzaharPlus/shadPS4Plus/releases/download/PKG_EXTRACTOR_1_1/ShadPs4Plus-PkgExtractor-${version}-linux.AppImage";
    hash = "sha256-s2C8aRqj2JBxqnByJBVfbq3jSNMUz3eYrFUOMcEae8w=";
  };

  cli = appimageTools.wrapType2 {
    inherit pname version src;
  };

  gui = writeShellApplication {
    name = "shadps4plus-pkg-extractor-gui";
    runtimeInputs = [
      zenity
      cli
    ];
    text = ''
      pkg="$(zenity --file-selection \
        --title="Select PS4 PKG file" \
        --file-filter="PS4 Packages (*.pkg) | *.pkg" \
        --file-filter="All files | *")" || exit 0

      out="$(zenity --file-selection --directory \
        --title="Select output folder (Cancel = extract next to PKG)" \
        --filename="$(dirname "$pkg")/" || true)"

      if [ -n "$out" ]; then
        exec ghostty -e shadps4plus-pkg-extractor "$pkg" "$out"
      else
        exec ghostty -e shadps4plus-pkg-extractor "$pkg"
      fi
    '';
  };

  desktopItem = makeDesktopItem {
    name = "shadps4plus-pkg-extractor-gui";
    desktopName = "PS4 PKG Extractor";
    comment = "Extract PS4 PKG files using ShadPs4Plus-PkgExtractor 1.1";
    exec = "shadps4plus-pkg-extractor-gui";
    icon = "application-x-archive";
    categories = [
      "Game"
      "Utility"
    ];
    terminal = false;
  };
in
symlinkJoin {
  name = "${pname}-${version}";
  paths = [
    cli
    gui
    desktopItem
  ];

  meta = {
    description = "Standalone PS4 PKG extractor based on shadPS4 (with GUI file picker)";
    homepage = "https://github.com/AzaharPlus/shadPS4Plus";
    license = lib.licenses.gpl2Plus;
    platforms = [ "x86_64-linux" ];
    sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
    mainProgram = "shadps4plus-pkg-extractor";
  };
}
