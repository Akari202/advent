{
  pkgs,
  lib,
  config,
  inputs,
  ...
}: {
  scripts.aoc.exec = ''
    /Users/akari/Code/advent/aoc-runner/target/release/aoc-runner "$@"
  '';

  packages = with pkgs; [
    sbcl
    # (sbcl.withPackages (lispPkgs:
    #   with lispPkgs; [
    #     split-sequence
    #     parse-float
    #     gtwiwtg
    #   ]))
  ];

  languages = {
    c.enable = true;
    go.enable = true;
    haskell.enable = true;
    elixir.enable = true;
    kotlin.enable = true;
    julia.enable = true;
    python = {
      enable = true;
      package = pkgs.python3.withPackages (ps: [
        inputs.western-hognose.packages.${pkgs.stdenv.hostPlatform.system}.default
        inputs.vec-utils-py.packages.${pkgs.stdenv.hostPlatform.system}.default
        ps.numpy
        ps.pyperclip
        ps.more-itertools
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
