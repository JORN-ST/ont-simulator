#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
target="${TARGET:-x86_64-unknown-linux-musl}"
case "$target" in
  x86_64-unknown-linux-musl) compiler="${LIBTRMODERN_CC:-musl-gcc}" ;;
  aarch64-unknown-linux-musl) compiler="${LIBTRMODERN_CC:?set LIBTRMODERN_CC to AArch64 musl C compiler}" ;;
  *) echo "Unsupported static target: $target" >&2; exit 1 ;;
esac
export LIBTRMODERN_CC="$compiler"
key="${target^^}"
key="${key//-/_}"
export "CARGO_TARGET_${key}_LINKER=$compiler"
export RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+crt-static"
cargo build --locked --release --target "$target" -j2
bin="target/$target/release/ont-simulator"
file "$bin"
readelf -h "$bin"
segments="$(readelf -l "$bin")"
dynamic="$(readelf -d "$bin")"
if grep -q INTERP <<<"$segments"; then echo "Unexpected ELF interpreter" >&2; exit 1; fi
if grep -q NEEDED <<<"$dynamic"; then echo "Unexpected dynamic dependency" >&2; exit 1; fi
echo "PASS: no ELF INTERP or DT_NEEDED"
