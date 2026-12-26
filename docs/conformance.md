# Conformance

The C executable reads one request from standard input. It invokes the exported C ABI and prints the response. Domain errors exit zero. ABI failures exit nonzero.

Run `make conformance`. The script pins Conformance `v0.8.0`. It checks the read, resource resolution, compatibility, metadata validation, Write Profile v1.3, and traversal resilience profiles. The current result is 123 of 123 cases.

Reports go to a temporary directory by default. Set `PORTOLAN_REPORT_DIR` to retain them as CI artifacts. Do not commit reports. Do not alter expected fixtures to make tests pass.
