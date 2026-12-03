let
  rust-overlay = import (builtins.fetchTarball "https://github.com/oxalica/rust-overlay/archive/master.tar.gz");
in
{ pkgs ? import <nixpkgs> { overlays = [ rust-overlay ]; } }:

let
  rust = pkgs.rust-bin.selectLatestNightlyWith (toolchain: toolchain.default.override {
    extensions = [ "rust-src" "rust-analyzer" "clippy" "rustfmt" ];
  });
in
pkgs.mkShell {
  packages = with pkgs; [
    rust
    aoc-cli
    cargo-nextest
  ];

  RUST_SRC_PATH = "${rust}/lib/rustlib/src/rust/library";
}
