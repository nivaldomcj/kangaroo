#!/usr/bin/env bash
# Makes the setup for the system it runs on, in target/setup: a .dmg on macOS, a
# setup.exe on Windows. What goes in is set in Cargo.toml.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

readonly TOOLS=target/tools

# Does nothing if this version is there already.
cargo install cargo-packager@0.11.8 --locked --quiet --root "$TOOLS"
"$TOOLS/bin/cargo-packager" --release
