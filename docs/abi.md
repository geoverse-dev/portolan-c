# ABI and ownership

ABI version 1 uses fixed-width status integers and NUL-terminated UTF-8 strings. Inputs stay borrowed only during a synchronous call. The caller owns each returned string and opaque handle. Free it exactly once with the matching `ptl_*_free` function. Never use libc `free`. A null free is safe.

Opaque handles do not share mutable state. A graph remains valid after its editor is created. An editor builds a new graph and does not modify the source graph. A write plan owns its operations. Strings returned for an operation remain independent of the plan.

The library catches unwinding Rust panics at ABI boundaries. It cannot make invalid pointers, use after free, double free, aborts, or allocation failure safe. The API keeps no global error state. Independent handles can run on different threads, subject to upstream transport behavior.

HTTP and file access require caller authorization. Do not expose unrestricted URI reading to untrusted callers. A write plan describes put and delete operations. It does not write storage.
