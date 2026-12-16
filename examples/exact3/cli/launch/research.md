# Executable launch

The sibling tool harness compiles dev_preflight.rs, tui.rs and session.rs
verbatim. Separate processes receive the same arguments and environment.
The test child reports its executable and arguments and exits 37. The
session provider double checks installed handlers, records join and
returns a deterministic startup result. A read-only stdout descriptor
exercises publication failure. Compare the exact stdout, stderr and
status. The separate joined Cargo runner uses real session providers.

The host keeps the process handle, carrier closures and paths. K
decides each probe, the tool arguments, which startup response to
publish, whether to flush or join and the terminal code. The
continuation takes a four-word loan. The existing lossy conversion
handles an invalid byte in an executable's displayed path. No new
compiler capability was required. Session tests use a local stand-in at
the foreign call only. The adapter retains no mock on the real path.
