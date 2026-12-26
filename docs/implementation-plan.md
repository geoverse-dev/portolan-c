# Implementation plan

1. Compile against sibling Rust SDK, fix upstream defects upstream. Run C smoke and Rust tests; add sanitizer/Valgrind and repeated allocation/free checks. Pin upstream commit and lockfile. Verify ABI exports on Linux, macOS, Windows.
2. Complete Read Profile v1 through the C adapter. Test all eight operations, URI redirects, errors, unknown fields, cycles and numeric fidelity. Keep protocol normalization separate from domain logic.
3. Complete Write Profile v1.3, delegate graph edits and planning to Rust; materialize only in the test adapter with a temporary directory and safe keys. Require publication sidecars through the Rust planner. No implicit deletion or asset byte processing. Registry and metadata validation only when upstream exposes them.
4. Add ergonomic opaque handles for catalog, graph, editor, plan, error and iterators. Define ownership, lifetime, thread safety, buffer lengths, status codes and destructors. Keep JSON import/export for extensibility. Never expose Rust layout, Vec, String or enum ABI. Add API compatibility tests and C++ smoke.
5. Publish header, shared/static binaries, CMake/pkg-config metadata and platform-specific linking instructions. Pin Conformance v0.8.0 and the upstream Rust release. Require all supported profile tests and 85% coverage target, including FFI failure paths. Do not claim normative catalog validity; Rashid remains independent.

Reference repositories: geoverse-dev/portolan-python, portolan-java, portolan-conformance (Read v1, Write v1.3), and portolan-rust. No duplicate implementation in C. The dispatch module mirrors Rust adapter translation until the upstream protocol mapping becomes a stable public API.
