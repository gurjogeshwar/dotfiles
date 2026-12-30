{
  description = "NixOS from Scratch";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    nixpkgs-stable.url = "github:nixos/nixpkgs/nixos-26.11";
    nix-darwin = {
      url = "github:nix-darwin/nix-darwin/master";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    home-manager = {
      url = "github:nix-community/home-manager/master";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    nixos-hardware.url = "github:oxodx/nixos-hardware";
    nixcord.url = "github:kaylorben/nixcord";
    nix-nanobrew = {
      url = "github:kiyors/nix-nanobrew";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    nix-homebrew = {
      url = "github:zhaofengli-wip/nix-homebrew";
      inputs.brew-src.url = "github:Homebrew/brew";
    };
    homebrew-core = {
      url = "github:homebrew/homebrew-core";
      flake = false;
    };
    homebrew-cask = {
      url = "github:homebrew/homebrew-cask";
      flake = false;
    };
    disko = {
      url = "github:nix-community/disko/latest";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    sops-nix = {
      url = "github:Mic92/sops-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    zen-browser = {
      url = "github:0xc000022070/zen-browser-flake";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    amane = {
      url = "github:MystiaFin/amane";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    hex = {
      url = "github:anomalyco/hex";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # Keep AsusFanControl's pinned nixpkgs so gpui builds with its supported rustc
    # and reuses the already-built store derivation.
    asus-fan-control.url = "github:gurjogeshwar/AsusFanControl";
    # Only used for Strata's flake source/metadata; the package itself is
    # built from the official prebuilt release in pkgs/strata.nix.
    strata.url = "github:lgse/strata";
    vicinae.url = "github:vicinaehq/vicinae";
    vicinae-extensions = {
      url = "github:vicinaehq/extensions";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    betterfox = {
      url = "github:yokoffing/Betterfox";
      flake = false;
    };
    spicetify-nix = {
      url = "github:Gerg-L/spicetify-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    determinate = {
      url = "https://flakehub.com/f/DeterminateSystems/determinate/3";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    nix-cachyos-kernel.url = "github:xddxdd/nix-cachyos-kernel/release";
    coffee = {
      url = "github:kiyors/coffee";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    rex = {
      url = "https://pkgs.superlogical.com/rex/nix/stable.tar.gz";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      disko,
      ...
    }@inputs:
    let
      # Initialize our custom library
      lib = import ./lib { inherit inputs; };

      # Define our hosts
      hosts = {
        terminator = {
          isNixos = true;
          hostname = "terminator";
          username = "grax";
          system = lib.systems.x86_64-linux;
        };
        coffee = {
          isDarwin = true;
          hostname = "coffee";
          username = "grax";
          system = lib.systems.aarch64-darwin;
        };
      };

      # Generate all configurations
      configs = lib.mkConfigurations hosts;
    in
    {
      # Expose lib for use within the flake and by other flakes
      inherit lib;

      # Standard formatter for all supported systems
      formatter = lib.forAllSystems (system: nixpkgs.legacyPackages.${system}.nixfmt);

      # Common overlays
      inherit (lib) overlays;

      # Automatically unpack generated configurations
      inherit (configs) nixosConfigurations darwinConfigurations homeConfigurations;
    };
}
