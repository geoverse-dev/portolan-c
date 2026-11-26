# Implementation plan

1. Compile against sibling Rust SDK, fix upstream defects upstream. Run C smoke and Rust tests; add sanitizer/Valgrind and repeated allocation/free checks. Pin upstream commit and lockfile. Verify ABI exports on Linux, macOS, Windows.
2. Complete Read Profile v1 through the C adapter. Test all eight operations, URI redirects, errors, unknown fields, cycles and numeric fidelity. Keep protocol normalization separate from domain logic.
3. Complete Write Profile v1.1 (W01–W36/R01–R08), delegate graph edits and planning to Rust; materialize only in test adapter with temporary directory and safe keys. No implicit deletion or asset byte processing. Registry and metadata validation only when upstream exposes them.
4. Add ergonomic opaque handles for catalog, graph, editor, plan, error and iterators. Define ownership, lifetime, thread safety, buffer lengths, status codes and destructors. Keep JSON import/export for extensibility. Never expose Rust layout, Vec, String or enum ABI. Add API compatibility tests and C++ smoke.
5. Publish header, shared/static binaries, CMake/pkg-config metadata and platform-specific linking instructions. Pin conformance 0.3.0 and upstream Rust release. Require all supported profile tests and 85% coverage target, including FFI failure paths. Do not claim normative catalog validity; Rashid remains independent.

Reference repositories: geoverse-dev/portolan-python, portolan-java, portolan-conformance (Read v1, Write v1.1), portolan-rust kickoff 0.1.0. No duplicate implementation in C. The dispatch module initially mirrors Rust adapter translation; move reusable protocol mapping into upstream Rust public API when stabilized.
