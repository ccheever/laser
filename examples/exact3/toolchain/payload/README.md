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
request. The job uses u32 offsets. The Windows adapter retains the
original UTF-16 for each OS call beside the sortable encoded name.
K treats a reparse attribute as a link even on a directory. It changes
backslashes to archive separators after stat. These branches have
simulated K tests. Native Windows behavior remains unverified. An APFS
host can reject the non-UTF-8 fixture before enumeration. The private
protocol check exercises that byte sequence directly.

The integration report records all nine original payload tests. Eight
reach payload checks directly. The ninth tests the archive limit on
raw and compressed bytes, so its seven calls are measured with the
archive group present. See the [combined evidence](../evidence.json).

## File lifetime and limits

Each successful read lends a separate immutable file to xtc_payload_step.
The reported length must match the loan. The driver retains it through
binary diagnostics and releases it before the next host operation. The
directory pool now holds names and host errors only. The native
[large-loan test](../oracle/loan.rs) uses read-only anonymous mappings
on 64-bit Unix to compare five sizes through 4,294,967,295 bytes. It
checks the live binding and a synthetic directory read. The test
touches only the ELF header. It does not measure the cost of reading
that much data from disk. Larger inputs and name pools still need paging.

The private replay covers short inputs, untouched bytes after refusal,
a read canceled after closing the directory and a size mismatch followed
by a valid reply on the same ticket. The last stack growth saturates at
the maximum u32 capacity. Its boundary test uses synthetic counters.

## Sorted directory frames

The walker imports [XtcDirectoryEntries](../shared/entries/xtc_entries.lsrk).
Each directory records the height of its parent stack. A binary search
within the current frame finds the insertion point before any move.
Entries are ordered by encoded bytes in descending order so a pop
selects the least remaining sibling. A malformed descriptor leaves the
request outstanding. The group check reruns the standalone frame probe
and reverses its comparison in a separate build of the Rust replay.

The joined check also compares an independent Rust PathBuf sort against
each stat and read requested by the K job. The [order probe](../oracle/entry_order.rs)
generates shuffled siblings before and after a child directory, Unicode
and prefix-related names, and refusal cases. It runs the same tree
with Unix modes and simulated Windows attributes. These are synthetic
completions and count separately from live host comparisons.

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
