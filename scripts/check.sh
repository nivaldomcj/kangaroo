#!/usr/bin/env bash
# Every check the project has. A step is done only when it passes. GitHub runs
# this too, on both systems, for every push.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

readonly OTHER_SYSTEM=x86_64-pc-windows-gnu
# Checks on the other computer, if this one has a script for it. It is private,
# because it knows the way there. It ends with 75 if nobody answers.
readonly OTHER_COMPUTER=.local/other-computer.sh
readonly NOBODY_THERE=75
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

# It takes longest, so it runs beside everything else and is reported last.
other=""
if [[ -e $OTHER_COMPUTER ]]; then
  other_log=$(mktemp)
  # With job control it gets a process group of its own, so that Ctrl-C here can
  # end it together with everything it started.
  trap '[[ -z $other ]] || kill -- "-$other" 2>/dev/null; rm -f "$other_log"' EXIT
  set -m
  "$OTHER_COMPUTER" </dev/null >"$other_log" 2>&1 &
  other=$!
  set +m
fi

step "format" cargo fmt --check
step "clippy" cargo clippy --all-targets --locked -- -D warnings
step "tests" cargo test --locked --quiet

# On the Mac, the Windows side is checked too, though not built or run.
if [[ $(uname) == Darwin ]]; then
  step "clippy for Windows" \
    cargo clippy --all-targets --locked --target "$OTHER_SYSTEM" -- -D warnings
fi

if command -v uvx >/dev/null; then
  step "markdown" on_files '*.md' uvx --quiet rumdl@0.4.2 check --no-cache
  step "shell scripts" on_files '*.sh' \
    uvx --quiet --from shellcheck-py==0.11.0.1 shellcheck
else
  not_run="$not_run markdown and shell scripts (install uv);"
fi

if [[ -n $other ]]; then
  echo "== the other computer"
  wait "$other"
  result=$?
  other=""
  cat "$other_log"
  if ((result == NOBODY_THERE)); then
    not_run="$not_run the other computer (it doesn't answer);"
  elif ((result != 0)); then
    failed="$failed the other computer;"
  fi
fi

if [[ -n $not_run ]]; then
  echo "check: NOT RUN:$not_run"
  # Nobody would read that on GitHub, where everything is there to run.
  if [[ -n ${GITHUB_ACTIONS:-} ]]; then
    failed="$failed something was not run;"
  fi
fi
if [[ -n $failed ]]; then
  echo "check: FAILED:$failed" >&2
  exit 1
fi
echo "check: passed"
