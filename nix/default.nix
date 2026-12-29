{
  pkgs ? import ./pkgs.nix,
}:

pkgs.callPackage ./package.nix { }
