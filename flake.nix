{
  description = "NixOS configuration for terminator";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
    in {
      nixosConfigurations.terminator = nixpkgs.lib.nixosSystem {
        inherit system;
        modules = [
          ./hosts/terminator/configuration.nix
        ];
      };
    };
}
