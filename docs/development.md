# Development

The build uses the exact published Rust SDK version in `Cargo.toml`. Run `make test` during development. Run `make release-check` before a release. The complete check formats, lints both feature modes, tests C and C++, checks coverage and ABI symbols, runs Conformance, audits dependencies, creates the Linux archive, and builds consumers through `pkg-config` and CMake.

CI currently targets Linux x86-64. Release archives are attached to GitHub prereleases. They are not published as a Rust crate or system package.
