#!/bin/sh
# Wrap the linker driver and strip toolchain metadata from linked ELFs.
set -eu

output=""
prev=""
for arg in "$@"; do
    if [ "$prev" = "-o" ]; then
        output="$arg"
    fi
    prev="$arg"
done

linker="${RUST_MIN_LINKER:-cc}"
"$linker" "$@"
status=$?

if [ "$status" -eq 0 ] && [ -n "$output" ] && [ -f "$output" ]; then
    objcopy="${RUST_MIN_OBJCOPY:-llvm-objcopy}"
    "$objcopy" --remove-section=.comment "$output" 2>/dev/null || true

  case "$output" in
    */release/rust-min|*/release/deps/rust_min-*)
      "$objcopy" --strip-sections "$output" 2>/dev/null || true
      ;;
  esac
fi

exit "$status"
