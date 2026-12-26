# Portolan C

A C11-compatible ABI for the native Portolan Rust SDK, part of geoverse.dev. Version `1.0.0-rc.3` aligns the C distribution with Portolan Conformance v0.8.0.

## Architecture

C application → `portolan.h` → Rust FFI library (`libportolan_c`) → `portolan-rust`. The C SDK does not implement an independent reader, writer, or normative validator. The ABI offers opaque native handles and the shared UTF-8 JSON protocol. Both paths delegate to the Rust SDK.

## Build (Linux)

Rust 1.88, Cargo, a C11 compiler, a C++17 compiler, Make, CMake, `pkg-config`, `uv`, `cargo-llvm-cov`, and `cargo-audit` are required for all checks. The build resolves `portolan-rust 1.0.0-rc.3` from crates.io. Run `make test` for native tests or `make release-check` for every local and distribution gate. `cargo build --no-default-features` disables HTTP.

## Linux distribution

Download `portolan-c-1.0.0-rc.3-linux-x86_64.tar.gz` and `SHA256SUMS` from the GitHub release. The archive contains the public header, shared and static libraries, CMake package metadata, `pkg-config` metadata, the license, and this README.

After extraction, set `PKG_CONFIG_PATH` to `<prefix>/lib/pkgconfig` or set `PortolanC_DIR` to `<prefix>/lib/cmake/PortolanC`. The shared library requires `<prefix>/lib` in the runtime loader path unless the application installs it in a standard location.

## API

The public header exposes catalog, graph, editor, and write-plan handles. It also exposes `ptl_execute` for the complete shared adapter protocol. ABI success for `ptl_execute` means a JSON response is available. Domain errors are in its `status` field. See [docs/abi.md](docs/abi.md).

## Status

The candidate passes C, C++, shared-library, static-library, Rust, coverage, audit, package-consumer, and all 123 shared conformance cases. Its writer requires the Portolan 0.3.0 `README.md` and `AGENTS.md` publication sidecars through the Rust implementation. Linux x86-64 is verified. Windows, macOS, Linux ARM64, and system package managers remain future work.
