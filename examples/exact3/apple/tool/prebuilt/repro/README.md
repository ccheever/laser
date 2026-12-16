# Provider probes

Run python3 -B oracle/probe.py after the joined build. It checks the
proposed names against the joined source, then builds each isolated
caller with the shared layout. Missing providers give LSR0102. These
are integration requests. The workspace probe is a
positive control. It can compile but the unmodified missing-parent
seed never calls the port. It passes its own Rust closure to its own
Rust helper. No call to this K can observe it.
