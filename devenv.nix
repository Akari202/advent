{
  pkgs,
  lib,
  config,
  inputs,
  ...
}: {
  scripts.aoc.exec = ''
    ${DEVENV_ROOT}/aoc-runner/target/release/aoc-runner "$@"
  '';
  languages = {
    python = {
      enable = true;
      package = pkgs.python3.withPackages (ps: [
        inputs.western-hognose.packages.${pkgs.stdenv.hostPlatform.system}.default
        inputs.vec-utils-py.packages.${pkgs.stdenv.hostPlatform.system}.default
        ps.numpy
        ps.pyperclip
      ]);
    };
    rust = {
      enable = true;
      toolchainPackage = inputs.fenix.packages.${builtins.currentSystem}.latest.withComponents [
        "cargo"
        "rust-src"
        "rust-docs"
        "rustc"
        "clippy"
        "rustfmt"
      ];
    };
  };
}
