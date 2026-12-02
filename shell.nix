{ pkgs ? import <nixpkgs> { } }:

pkgs.mkShell {
  packages = with pkgs; [
    cargo
    rustc
    rustfmt
    clippy
    rust-analyzer
    aoc-cli
    cargo-nextest
  ];

  RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
}
