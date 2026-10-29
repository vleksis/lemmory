# ---------------------------------------------------------------------------- #
#                                   SETTINGS                                   #
# ---------------------------------------------------------------------------- #

set minimum-version := "1.55.0"
set shell := ["bash", "-euo", "pipefail", "-c"]
set default-list

# ---------------------------------------------------------------------------- #
#                                 DEPENDENCIES                                 #
# ---------------------------------------------------------------------------- #

# Rust: https://rust-lang.org/tools/install
_cargo := require("cargo")
_rustc := require("rustc")

# ---------------------------------------------------------------------------- #
#                                  FORMATTING                                  #
# ---------------------------------------------------------------------------- #

# Format Rust code
fmt-rust:
    cargo +nightly fmt --all

# Format the justfile
fmt-just:
    just --fmt

# Format the codebase
[parallel]
fmt: fmt-rust fmt-just

# ---------------------------------------------------------------------------- #
#                                    CHECKS                                    #
# ---------------------------------------------------------------------------- #

# Check code formatting without modifying files
check-format:
    cargo +nightly fmt --all --check
    just --fmt --check

# Run Clippy
check-lint:
    cargo clippy --workspace --all-targets --no-deps -- -D warnings

# Run tests; additional arguments are passed to cargo test
[positional-arguments]
check-tests *args:
    cargo test --workspace "$@"

# Run all checks
[parallel]
check: check-format check-lint check-tests
