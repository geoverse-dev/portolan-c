# Conformance

The C executable reads one request from standard input. It invokes the exported C ABI and prints the response. Domain errors exit zero. ABI failures exit nonzero.

Run `make conformance`. The script pins Conformance revision `0f7f1b1c20be80e7705b2fe1a6e32b6ef26379a9`. It checks the read, resource resolution, compatibility, metadata validation, and write profiles. The current result is 101 of 101 cases.

Reports go to a temporary directory by default. Set `PORTOLAN_REPORT_DIR` to retain them as CI artifacts. Do not commit reports. Do not alter expected fixtures to make tests pass.
