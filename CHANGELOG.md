# Changelog

## 1.0.0-rc.3 — 2026-12-26

- Resolve `portolan-rust 1.0.0-rc.3` from crates.io.
- Support Write Profile v1.3 and its required publication sidecars.
- Generate canonical `describedby` and `agents` links through the Rust SDK.
- Update `serde_json` to 1.0.157 for current RustSec fixes.
- Pass all 123 Portolan Conformance v0.8.0 cases.

## 1.0.0-rc.2 — 2026-12-03

- Resolve `portolan-rust 1.0.0-rc.2` from crates.io.
- Support Write Profile v1.2 while retaining v1.1 compatibility.
- Add tolerant collection and recursive item traversal with diagnostics.
- Pass all 115 Portolan Conformance v0.7.0 cases.

## 1.0.0-rc.1 — 2026-11-30

- Add catalog, graph, editor, and write-plan opaque handles.
- Delegate all behavior to the native Rust SDK.
- Support all shared read and write adapter operations.
- Verify C11, C++17, shared, and static consumers.
- Pass 101 shared Conformance cases.
- Resolve the Rust implementation from crates.io.
- Package Linux x86-64 shared and static libraries with CMake and `pkg-config` metadata.
