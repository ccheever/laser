# Contract CLI research

## Scope and dependencies

The render group uses base snapshot 002 for UTF-8 scalar decoding,
validation and decimal output. No local Exact3 stand-in is needed for
these operations. Vendor contains the available K files at c1d03708
for contract/syntax, engine/core-eval, filesystem, grants, layout/api,
layout/grid, modules/schema, num, plan and route. The remaining
dependencies have no implementation here. The other group writers
can consume these snapshots without changing their shared schemas.
No upstream test or coverage result transfers to this crate.

## Measurement rule

Measure the release implementations of diagnostic rendering on the
same preloaded UTF-8 inputs. Verify all output bytes before timing,
alternate order in each pair and keep the raw nanoseconds. Compare
allocations and peak resident memory as a baseline. No performance
gate or shipping replacement follows from these samples.

## First slice

The pinned Rust release library and the original private quoted body
provided the 78 answers in oracle/vectors.tsv. The harness executes
both inline tests with their calls redirected to record the arguments.
It also extracts the refused overlay from tests/it/unsaved.rs. K owns
selection between overlay and disk, line splitting, Unicode trimming,
column conversion, clipping, sizing and byte publication. The caller
owns the output loan. The private quoted helper uses a bounded pad and
decimal scratch. The shared CliSpan declaration imports directly.

All three arms matched the answers. Lean initially rejected the
nested output loop, including the arithmetic upper bound. Factoring
byte writes and binding the window limit let the build pass. An early
mutation to CR removal was invisible because trim_end removes that
same trailing CR. Mutating LF recognition changes the selected line.
Another mutation showed that testing only the terminal result missed
an unnecessary overlay lookup at line zero. Test the request first.

The first [nine pairs](oracle/bench.csv) use 2,000 quoted strings each
after a warmup on each arm. Median batch times were 1.884 ms Rust and
13.111 ms K. The metered Rust allocator saw 28,000 calls requesting
9,998,000 bytes for Rust and 2,000 requesting 426,000 bytes for K's
returned String copies. K also uses a 1,024-byte stack loan. The meter
counts cumulative Rust requests including growth, excludes C and stack
memory, and adds unequal overhead. This is a shared-host baseline only.
K decodes the text repeatedly and pays boundary and validation costs.
The result favors keeping Rust in production.

## Ordered diagnostic selection

K validates nine-word diagnostic keys, hashes their coordinates and
UTF-8 text, compares Unix path components and returns a stable list
of original indices. No payload reconstruction is needed. A retained
exemption consumes a position. A rejected ordinary key cannot become
exempt later because its id is part of the key. Skipping it before
the lookup therefore preserves the observable order. Fourteen
Rust batches matched with the smallest full-size slot loans. One
additional test covers malformed rows, invalid text, bad ranges and
capacity refusals. The slots and output remain private on refusal.
All eleven cap mutations failed replay. Windows path semantics have
no evidence. Native record imports let this module and the excerpt
module consume shared types without a source join.
