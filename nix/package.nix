{
  lib,
  makeBinaryWrapper,
  nix-gitignore,
  openssl,
  pkg-config,
  rustPlatform,
  yt-dlp,
}:

rustPlatform.buildRustPackage rec {
  pname = "yt-dlp-telegram-bot";
  version = "0.1.0";

  src = nix-gitignore.gitignoreSource [ ] (lib.cleanSource ../.);
  cargoHash = "sha256-VMgn+G1Vcfk03gPXih6x1fJVMAdwsj8G1IFK6ckyWzw=";

  nativeBuildInputs = [
    makeBinaryWrapper
    pkg-config
  ];

  buildInputs = [ openssl ];

  postFixup = ''
    wrapProgram $out/bin/${pname} \
      --set YT_DLP_PATH ${yt-dlp}/bin
  '';
}
