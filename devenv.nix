{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

{
  # https://devenv.sh/packages/
  packages = with pkgs; [
    git
    just
  ];

  # Prevent cargo fmt and cargo clippy from picking global rustup proxies
  # in ~/.cargo/bin instead of the tools provided by devenv.
  env.CARGO_HOME = "${config.devenv.state}/cargo";

  languages.rust = {
    enable = true;
    toolchainFile = ./rust-toolchain.toml;
  };
}
