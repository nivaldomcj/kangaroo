#!/usr/bin/env bash
# Every check the project has. A step is done only when it passes.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

readonly OTHER_SYSTEM=x86_64-pc-windows-gnu
failed=""
not_run=""

step() {
  local name=$1
  shift
  echo "== $name"
  "$@" || failed="$failed $name;"
}

# Runs a tool on the files that match, tracked or about to be.
on_files() {
  local pattern=$1
  shift
  git ls-files -z --cached --others --exclude-standard -- "$pattern" | xargs -0 "$@"
}

step "format" cargo fmt --check
step "clippy" cargo clippy --all-targets --locked -- -D warnings
step "tests" cargo test --locked --quiet

# On the Mac, the Windows side is checked too, though not built or run.
if [[ $(uname) == Darwin ]]; then
  if [[ -d "$(rustc --print sysroot)/lib/rustlib/$OTHER_SYSTEM" ]]; then
    step "clippy for Windows" \
      cargo clippy --all-targets --locked --target "$OTHER_SYSTEM" -- -D warnings
  else
    not_run="$not_run clippy for Windows (rustup target add $OTHER_SYSTEM);"
  fi
fi

if command -v uvx >/dev/null; then
  step "markdown" on_files '*.md' uvx --quiet rumdl@0.4.2 check --no-cache
else
  not_run="$not_run markdown (install uv);"
fi
if command -v shellcheck >/dev/null; then
  step "shell scripts" on_files '*.sh' shellcheck
else
  not_run="$not_run shell scripts (install shellcheck);"
fi

if [[ -n $not_run ]]; then
  echo "check: NOT RUN:$not_run"
fi
if [[ -n $failed ]]; then
  echo "check: FAILED:$failed" >&2
  exit 1
fi
echo "check: passed"
