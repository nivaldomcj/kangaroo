#!/usr/bin/env bash
# Makes the setup for the system it runs on, in target/setup: a .dmg on macOS, a
# setup.exe on Windows. What goes in is set in Cargo.toml.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

readonly TOOLS=target/tools

# Does nothing if this version is there already.
cargo install cargo-packager@0.11.8 --locked --quiet --root "$TOOLS"
# The app's icon for light and dark mode. Only Apple's tool, a part of Xcode, can
# make it. Windows has nothing in this folder, and its setup goes without.
if [[ $(uname) == Darwin ]]; then
  rm -rf target/icon
  mkdir -p target/icon
  xcrun actool assets/icons/app-macos.icon --compile target/icon \
    --app-icon app-macos --output-partial-info-plist target/icon/Info.plist \
    --platform macosx --target-device mac --minimum-deployment-target 13.0 \
    --warnings --errors --output-format human-readable-text
fi

# cargo-packager gives up if Spotlight looks into the new .dmg just when it is to be
# closed, and leaves it mounted. With a disk of that name there, it would next time
# unmount the first disk image it finds, whatever that is: so ours goes first.
readonly DISK=/Volumes/Kangaroo
for attempt in 1 2 3; do
  if [[ -e $DISK ]]; then diskutil eject "$DISK"; fi
  rm -f target/setup/rw.*.dmg
  if "$TOOLS/bin/cargo-packager" --release; then exit 0; fi
  echo "The setup wasn't finished (attempt $attempt of 3)." >&2
  sleep 5
done
exit 1
