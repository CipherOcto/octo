#!/bin/sh
# Repository CI gate (D035): canonical formatting check, then the full
# workspace test suite under each requested Clang executable.
#
# Usage: scripts/ci.sh [clang ...]
# With no arguments the pinned reference `clang-19` is used. Each Clang runs
# through SNAKE_CLANG; every test harness honors it so the IR snapshot suite,
# run/golden tests, wasm host tests, and Rust interop tests all exercise the
# selected compiler. The helper prints one line per matrix leg so CI logs show
# exactly which LLVM versions passed.
set -eu

if [ "$#" -eq 0 ]; then
    set -- clang-19
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo not found in PATH" >&2
    exit 1
fi

echo "==> fmt: cargo fmt --all -- --check"
cargo fmt --all -- --check

for clang in "$@"; do
    if ! command -v "$clang" >/dev/null 2>&1; then
        echo "error: Clang executable \`$clang\` not found in PATH" >&2
        exit 1
    fi
    version=$("$clang" --version | head -n 1)
    echo "==> matrix: $clang ($version)"
    SNAKE_CLANG="$clang" cargo test --workspace
done

echo "==> matrix: ok (fmt + workspace tests with: $*)"
