#!/usr/bin/env bash
set -euo pipefail

readonly ARCHIVE="${1:?archive is required}"
readonly TEST_ROOT="$(mktemp -d)"
trap 'rm -rf -- "$TEST_ROOT"' EXIT
tar -xzf "$ARCHIVE" -C "$TEST_ROOT"
readonly PREFIX="$(find "$TEST_ROOT" -mindepth 1 -maxdepth 1 -type d -print -quit)"

PKG_CONFIG_PATH="${PREFIX}/lib/pkgconfig" \
  cc -std=c11 -Wall -Wextra -Werror tests/smoke.c \
  $(PKG_CONFIG_PATH="${PREFIX}/lib/pkgconfig" pkg-config --cflags --libs portolan-c) \
  -o "${TEST_ROOT}/pkg-config-smoke"
LD_LIBRARY_PATH="${PREFIX}/lib" "${TEST_ROOT}/pkg-config-smoke"

cmake -S tests/distribution -B "${TEST_ROOT}/cmake-build" \
  -DPortolanC_DIR="${PREFIX}/lib/cmake/PortolanC"
cmake --build "${TEST_ROOT}/cmake-build"
LD_LIBRARY_PATH="${PREFIX}/lib" "${TEST_ROOT}/cmake-build/portolan-cmake-smoke"
echo "distribution smoke passed: pkg-config and CMake consumers"
