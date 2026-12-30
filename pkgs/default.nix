{ pkgs, ... }:
{
  gitprompt = pkgs.callPackage ./gitprompt.nix { };
  glb-preview = pkgs.callPackage ./glb-preview.nix { };
  leaf = pkgs.callPackage ./leaf.nix { };
  maia = pkgs.callPackage ./maia.nix { };
  notebooklm-mcp-cli = pkgs.callPackage ./notebooklm-mcp-cli.nix { };
  nxnative = pkgs.callPackage ./nxnative.nix { };
  nxplay = pkgs.callPackage ./nxplay.nix { };
  sesh = pkgs.callPackage ./sesh.nix { };
  shadps4plus-pkg-extractor = pkgs.callPackage ./shadps4plus-pkg-extractor.nix { };
  strata = pkgs.callPackage ./strata.nix { };
  swipeaerospace = pkgs.callPackage ./swipeaerospace.nix { };
  usb-android-tethering = pkgs.callPackage ./usb-android-tethering.nix { };
  zuse = pkgs.callPackage ./zuse.nix { };
}
