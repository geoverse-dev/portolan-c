# Portolan C

A C11-compatible ABI for the native Portolan Rust SDK, part of geoverse.dev. Apache-2.0. This is a kickoff, not a certified release.

## Architecture

C application → `portolan.h` → Rust FFI library (`libportolan_c`) → `portolan-rust`. No independent STAC reader, writer or normative validator. The initial ABI exchanges UTF-8 JSON using the existing language-neutral protocol. This preserves unknown fields and arbitrary-precision numbers without introducing a C JSON dependency. The future typed handle API is described in docs/implementation-plan.md.

## Build (Linux)

Place the Portolan Rust kickoff or compatible checkout in `../portolan-rust`. Rust 1.85+, Cargo, C11 compiler and Make required. Run `make test`. For the adapter, set `LD_LIBRARY_PATH=target/release` and run `build/conformance-adapter`. `cargo build --no-default-features` disables HTTP. Cargo produces shared and static libraries; static linking system dependencies and Windows/macOS packaging need separate verification.

## API

`ptl_abi_version`, `ptl_execute`, `ptl_string_free`. ABI success means a JSON response is available; domain errors are in its `status` field. See docs/abi.md. Read operations and initial plan_write delegate to Rust. Registry, edits, round-trip adapter and strict validation are not yet wired.

## Status

C syntax checked; Rust compilation and linked tests pending. Conformance is not claimed. The sibling path dependency is intentional for parallel development; pin an immutable upstream release or commit before publication.
