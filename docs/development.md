# Development

Use the exact sibling Rust revision listed in the README. Run `make test` during development. Run `make check` before a commit. The complete check formats, lints both feature modes, tests C and C++, checks coverage and ABI symbols, runs Conformance, and audits dependencies.

CI currently targets Linux. The Cargo path dependency supports coordinated development. Replace it with an immutable published Rust dependency before a C release.
