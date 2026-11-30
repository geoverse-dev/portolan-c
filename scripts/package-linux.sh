#!/usr/bin/env bash
set -euo pipefail

readonly VERSION="${1:?version is required}"
readonly DIST_DIR="${2:?distribution directory is required}"
readonly ARCH="$(uname -m)"
if [[ "$ARCH" != "x86_64" ]]; then
  echo "Linux packaging currently supports x86_64 only." >&2
  exit 2
fi

readonly PACKAGE_NAME="portolan-c-${VERSION}-linux-x86_64"
readonly PACKAGE_ROOT="${DIST_DIR}/${PACKAGE_NAME}"
readonly ARCHIVE="${DIST_DIR}/${PACKAGE_NAME}.tar.gz"

mkdir -p "${PACKAGE_ROOT}/include" "${PACKAGE_ROOT}/lib/pkgconfig" \
  "${PACKAGE_ROOT}/lib/cmake/PortolanC"
install -m 0644 include/portolan.h "${PACKAGE_ROOT}/include/portolan.h"
install -m 0644 target/release/libportolan_c.so "${PACKAGE_ROOT}/lib/libportolan_c.so"
install -m 0644 target/release/libportolan_c.a "${PACKAGE_ROOT}/lib/libportolan_c.a"
install -m 0644 cmake/PortolanCConfig.cmake \
  "${PACKAGE_ROOT}/lib/cmake/PortolanC/PortolanCConfig.cmake"
sed "s/@VERSION@/${VERSION}/g" pkgconfig/portolan-c.pc.in \
  > "${PACKAGE_ROOT}/lib/pkgconfig/portolan-c.pc"
install -m 0644 LICENSE README.md "${PACKAGE_ROOT}/"

tar --sort=name --mtime='UTC 1970-01-01' --owner=0 --group=0 --numeric-owner \
  -czf "$ARCHIVE" -C "$DIST_DIR" "$PACKAGE_NAME"
(cd "$DIST_DIR" && sha256sum "${PACKAGE_NAME}.tar.gz") > "${DIST_DIR}/SHA256SUMS"
echo "$ARCHIVE"
