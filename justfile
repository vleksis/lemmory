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
    cargo fmt --all

# Format the justfile
fmt-just:
    just --fmt

# Format Markdown files
fmt-md:
    rumdl fmt .

# Format the codebase
[parallel]
fmt: fmt-rust fmt-just fmt-md

# ---------------------------------------------------------------------------- #
#                                    CHECKS                                    #
# ---------------------------------------------------------------------------- #

# Check code formatting without modifying files
check-format:
    prek run rustfmt --all-files
    just --fmt --check

# Lint Rust, YAML, and Markdown
check-lint:
    prek run clippy yamllint rumdl --all-files

# Run all Git hooks without modifying files
check-hooks:
    prek run --all-files

# Run tests; additional arguments are passed to cargo test
[positional-arguments]
check-tests *args:
    cargo test --workspace "$@"

# Run all checks
[parallel]
check: check-format check-lint check-tests
