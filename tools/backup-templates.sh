#!/usr/bin/env bash
# Download every template in Proxyshop's list (and its plugins') into a folder, to keep a copy in
# case the links stop working. Run it again at any time: what is already there is skipped, and
# what failed (Google Drive limits how often a file can be downloaded in a day) is tried again.
#
#   tools/backup-templates.sh <archive-dir> [--psd] [name...]
#
# <archive-dir>/templates/<name>.7z   the archives as Proxyshop downloads them
# <archive-dir>/psd/<name>.psd        with --psd, each unpacked as well (about three times larger)
# <archive-dir>/list.txt              the list the copy was made from, with Drive ids
#
# With no names, everything in the list. `cardsmith templates list` shows the names.
set -euo pipefail

if [[ $# -lt 1 || "$1" == "-h" || "$1" == "--help" ]]; then
  sed -n '2,13p' "$0" | sed 's/^# \{0,1\}//'
  exit 1
fi
out="$1"; shift
psd=()
names=()
for arg in "$@"; do
  case "$arg" in
    --psd) psd=(--psd) ;;
    *) names+=("$arg") ;;
  esac
done
[[ ${#names[@]} -eq 0 ]] && names=(all)

root="$(cd "$(dirname "$0")/.." && pwd)"
bin="$root/target/release/cardsmith"
if [[ ! -x "$bin" || -n "$(find "$root/crates" -newer "$bin" -name '*.rs' -print -quit)" ]]; then
  echo "Building cardsmith ..." >&2
  (cd "$root" && cargo build --release -p cardsmith-cli >&2)
fi

mkdir -p "$out"
# Free space check: the whole list is about 3 GB packed, plus the plugins (whose sizes are not listed); unpacked PSDs take several times that.
need=$(( ${#psd[@]} ? 18 : 5 ))
free=$(df -Pk "$out" | awk 'NR==2 { print int($4 / 1048576) }')
if [[ "${names[*]}" == "all" && "$free" -lt "$need" ]]; then
  echo "Only ${free} GB free in $out; the whole list needs about ${need} GB." >&2
  exit 1
fi

"$bin" templates list > "$out/list.txt"
"$bin" templates download "${names[@]}" --out "$out" "${psd[@]}"
