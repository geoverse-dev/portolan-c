# Portolan C

A C11-compatible ABI for the native Portolan Rust SDK, part of geoverse.dev. Apache-2.0. This is a development candidate, not a published release.

## Architecture

C application → `portolan.h` → Rust FFI library (`libportolan_c`) → `portolan-rust`. The C SDK does not implement an independent reader, writer, or normative validator. The ABI offers opaque native handles and the shared UTF-8 JSON protocol. Both paths delegate to the Rust SDK.

## Build (Linux)

Place Portolan Rust revision `601fb0ab24672eb7dd2a244e7e3955ef1ab5464d` in `../portolan-rust`. Rust 1.88, Cargo, a C11 compiler, a C++17 compiler, Make, `uv`, `cargo-llvm-cov`, and `cargo-audit` are required for all checks. Run `make test` for native tests or `make check` for every local gate. `cargo build --no-default-features` disables HTTP.

## API

The public header exposes catalog, graph, editor, and write-plan handles. It also exposes `ptl_execute` for the complete shared adapter protocol. ABI success for `ptl_execute` means a JSON response is available. Domain errors are in its `status` field. See [docs/abi.md](docs/abi.md).

## Status

The candidate passes C, C++, shared-library, static-library, Rust, coverage, audit, and all 101 shared conformance cases. Linux is verified. Windows and macOS packaging remain future work. No version was published.
