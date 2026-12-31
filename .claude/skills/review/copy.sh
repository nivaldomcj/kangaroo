#!/usr/bin/env bash
# Makes the copy that the reviewers read: copy.sh <new folder> [<base>]
#
# It holds what git tracks or would add, and nothing else: the private local
# files can't be read there, and nothing a reviewer does there reaches the real
# tree. The whole change since <base> (main, if not given) lies in it as
# uncommitted work, whether it is committed here or not, and once more as
# <new folder>/change.patch.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

mkdir "$1"
folder=$(cd "$1" && pwd)
base=$(git merge-base HEAD "${2:-main}")
copy=$folder/kangaroo
# Named here too, because the change itself may be to .gitignore.
readonly PUBLIC=(. ':(exclude,glob)**/TODO.md' ':(exclude,glob)**/*.local.*'
  ':(exclude,glob)**/.local/**')
mkdir "$copy"

inCopy() {
  git -C "$copy" -c user.name=review -c user.email=review@localhost \
    -c commit.gpgsign=false -c core.hooksPath=/dev/null "$@"
}

git archive "$base" -- "${PUBLIC[@]}" | tar -xf - -C "$copy"
inCopy init -q
inCopy add -A -f
inCopy commit -q -m "The state before the change"

find "$copy" -mindepth 1 -maxdepth 1 ! -name .git -exec rm -r {} +
# Only files and links: a deleted one is still listed, and a folder in place of
# a file would bring along everything in it.
git ls-files -z --cached --others --exclude-standard -- "${PUBLIC[@]}" |
  while IFS= read -r -d '' file; do
    if [[ -f $file || -L $file ]]; then printf '%s\0' "$file"; fi
  done | tar -cf - --null -T - | tar -xf - -C "$copy"

inCopy add -A -N -f
inCopy diff HEAD -M >"$folder/change.patch"
if [[ ! -s $folder/change.patch ]]; then
  echo "copy: nothing changed since $base" >&2
  exit 1
fi
inCopy diff HEAD -M --stat
echo "copy: $copy"
