#!/usr/bin/env sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

if ! command -v clang >/dev/null 2>&1; then
  echo "clang is required to build the X8A7 WebAssembly boot component." >&2
  exit 1
fi

tmp_wasm=$(mktemp)
trap 'rm -f "$tmp_wasm"' EXIT HUP INT TERM

clang --target=wasm32 -O2 -nostdlib core/boot.c \
  -Wl,--no-entry \
  -Wl,--export-memory \
  -Wl,--export=x8a7_power_on \
  -Wl,--allow-undefined \
  -Wl,--strip-all \
  -o "$tmp_wasm"

encoded=$(base64 < "$tmp_wasm" | tr -d '\n')
printf '/* Generated from core/boot.c by scripts/build-wasm.sh. */\nwindow.X8A7_BOOT_WASM_BASE64 = "%s";\n' "$encoded" > core/boot-wasm.js

echo "Built core/boot-wasm.js"
