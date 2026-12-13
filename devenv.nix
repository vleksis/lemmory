{
  pkgs,
  config,
  ...
}:

{
  # https://devenv.sh/packages/
  packages = with pkgs; [
    git
    just
    cargo-sort

    # tools for top-level visualiztion
    # cargo-modules
    # graphviz
  ];

  # Prevent cargo fmt and cargo clippy from picking global rustup proxies
  # in ~/.cargo/bin instead of the tools provided by devenv.
  env.CARGO_HOME = "${config.devenv.state}/cargo";

  languages.rust = {
    enable = true;
    toolchainFile = ./rust-toolchain.toml;
  };

  languages.nix.enable = true;

  git-hooks.hooks = {
    rustfmt = {
      enable = true;
      settings.check = true;
    };

    clippy = {
      enable = true;
      files = "\\.rs$|(^|/)Cargo\\.(toml|lock)$";

      settings = {
        denyWarnings = true;
        extraArgs = "--workspace --all-targets";
      };
    };

    cargo-sort.enable = true;

    deadnix.enable = true;
    statix.enable = true;

    yamllint = {
      enable = true;
      files = "^decks/";
    };
    # markdown
    rumdl.enable = true;

    gitleaks.enable = true;
    check-merge-conflicts = {
      enable = true;
      args = [ "--assume-in-merge" ];
    };

    check-case-conflicts.enable = true;
    trim-trailing-whitespace.enable = true;
    end-of-file-fixer.enable = true;
  };
}
