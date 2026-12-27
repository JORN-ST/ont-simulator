#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
commit=e82ea9e2ad85b62da6e8e978a54d0fe46a8c1505
dir="${LIBTRMODERN_DIR:-$PWD/.deps/libtrmodern}"
if [[ ! -d "$dir/.git" ]]; then
    mkdir -p "$(dirname "$dir")"
    git clone --branch c --single-branch https://github.com/JORN-ST/libtrModern.git "$dir"
    git -C "$dir" checkout --detach "$commit"
fi
[[ "$(git -C "$dir" rev-parse HEAD)" == "$commit" ]] || { echo "libtrModern checkout differs from pinned commit: $commit" >&2; exit 1; }
printf 'LIBTRMODERN_DIR=%s\n' "$dir"
