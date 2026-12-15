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

## Target diagnostic text

The API snapshot renders a different set of non-ASCII scalars from the
pinned Rust compiler. The payload formatter in message.lsrk toggles the
50 differing intervals. The vendor source stays byte-identical. The
native check runs Target::parse on each Unicode scalar, including ASCII,
and checks the exact bytes, size and output sentinel of xtc_diagnostic.
The directory corpus covers the interval edges and their neighbors in
the three K builds and Wasm.

To regenerate the intervals after a Rust or API update, use rustc from
the pinned workspace to compile api/oracle/escape.rs. Its stdout and the
byte literal in vendor/api/unicode.lsrk are both lists of little-endian
u32 transitions encoded as hex byte escapes. Take the sorted symmetric
difference of these lists and encode each remaining value as four
little-endian bytes. Each pair starts and ends a half-open interval.
If the difference is empty, remove the correction and call xtc_escaped
directly. Rerun the scalar scan and replace the interval cases and edits
when the transition set changes.
