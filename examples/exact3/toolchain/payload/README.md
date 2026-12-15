# Payload verification

Run `./payload/check.sh` from the toolchain directory with the environment
in the [crate README](../README.md). The check compiles the payload source
order alone with the shared types, base primitives and target policy. The
[ledger](coverage.csv) and [evidence](evidence.json) cover this group.
The binary and directory vectors, Rust oracle, adapter and test generator
live in the [shared harness](../oracle). The joined check reuses them
against the full graph. The two runs write different reports.

K owns platform policy, binary decoding, traversal order, mode checks,
diagnostics, pending operations and cleanup. The Rust adapter supplies
Unix directory and file calls and allocates initialized buffers at K's
request. The job uses u32 offsets. There is no live NT driver. An APFS
host can reject the non-UTF-8 fixture before enumeration. The private
protocol check exercises that byte sequence directly.

The integration report records all nine original payload tests. Eight
reach payload checks directly. The ninth tests the archive limit on
raw and compressed bytes, so its seven calls are measured with the
archive group present. See the [combined evidence](../evidence.json).
