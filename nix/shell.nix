{
  pkgs ? import ./pkgs.nix,
}:

let
  default = import ./default.nix { pkgs = pkgs; };
  utils = import /mnt/nixfiles/utils.nix { };
in
pkgs.mkShell {
  inputsFrom = [ default ];

  packages = [
    pkgs.clippy
    pkgs.rustfmt

    pkgs.cargo-shear
    pkgs.cargo-supply-chain

    (utils.optionalVSCodiumWithExtensions [
      pkgs.vscode-extensions.rust-lang.rust-analyzer
    ])
  ];
}
