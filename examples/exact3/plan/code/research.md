# Plan code port study

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Exact3
**Author:** Codex
**Date:** 2026-12-15

Local contribution to [LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md).
Scope is the four code-group files. The lane brief excludes other
agents, reviewers and remote commands. The coordinator supplied the
independent Linux audit. See [the response](AUDIT-RESPONSE.md).

## Assembly and validation

[observed] The first roster slice checked every Stdlib and Opcode wire
value. Seven tests then exercised assembly, schema binding, the reader
and validation on three arms. The first run let the index comparison
change from >= to >. Adding a slot operand exactly equal to the row
count exposed it. The next run rejected all 25 changes. See
[evidence](evidence.json) and [mutations](oracle/mutations.tsv).
A separate four-byte Arena probe failed on dc92ac9b and passed on
378c10b8. The native assembler owner uses unbounded arenas.

[observed] PLAN.md fixes the shared types, order and reader implementation.
The schema dependency was absent at the first merge. I spent additional
work on the temporary schema transport in oracle/schema.py and a K
descriptor compiler. It takes table and enum spellings in order, binds
each operand and emits counts, page gates, widths by kind, table IDs and
enum bounds. The interpreter replaces Rust source generation with data
generation. No frozen checker output. The host still reads the JSON.
The full lane cannot replace the schema, codec or builder groups.

[inferred] Prefer this explicit join over multiple local record definitions.
The scalar and slice ABI needs copies of row projections. Check allocation
and ordering before treating a passing adapter as a performance result.

## Decoder baseline

[observed] [Raw pairs](bench.csv) compare Rust bytecode::decode with the
generated K binding, including reader creation, an initialized six-word
result and the same checksum. Each timed arm processes 50,001 groups of
Number, Unit, LoadParam and Send. Rust is the shipping implementation
with ThinLTO, K the release static library. One warm-up precedes 17
rotating triples. Both algorithms use a borrowed input and zero heap
allocation per decode. The six u64 outputs cost 48 bytes. The Rust harness
owns the four input buffers and output array outside the timed loop.
No measurement of peak stack or process RSS. The first pilot measurement
used an even iteration count and produced a cancelling checksum. The
published run uses an odd iteration count and a nonzero checksum.

[inferred] The per-instruction ABI and dynamic width loop are candidates
for profiling. Try batched iteration and constant-width reads before a
language change. This baseline cannot establish integrated parity.

[observed] With the updated compiler and pinned Rust the median times
per 200,004 instructions were 0.783 ms for Rust, 1.387 ms for K and
0.712 ms for the Rust control. The median paired change for K was
+48.29% with inclusive sample quartiles of −0.03% and +98.47%.
The control changed −0.26% with quartiles of −36.93% and +0.76%.
The control shows substantial interference during concurrent work.
These are sample spreads. Integrated latency and peak memory remain
unmeasured. Retain shipping Rust.

## Ownership and authoring

[observed] The assembler writes through the lead's writer. Every branch
records an absolute operand position. Finish verifies every label before
appending Return, patches in place, and exposes the buffer once. The
native owner is a K session behind the generated bindings. Dropping a
session cancels the writer. Tests include a label at zero, replacement,
failed finish followed by retry, missing and extra operands, misaligned
and crossing jumps, capacity rollback and a short output sentinel.
A trap discards the unpublished candidate. No recoverable balance or
work budget is part of these four Rust APIs.

[observed] The read_code_in adapter requests the frame mapping from
Rust one frame at a time. This lets the caller observe the same reverse
order and early stop as in Rust. A 65th alias fails here, whereas a
static read returns after 64. The K traversal uses a visited bitset and
a LIFO work list, keeping each local pc and continuing other pending
bodies after malformed code. The key walks through derives to reject
forbidden calls but inserts only direct reads in first-use order.
The temporary bitset costs eight bytes per group of 64 possible indices
through the highest visited derive. Each distinct key uses eight bytes
before arena capacity and output. Membership scans previous pairs, so
all-distinct keys can take quadratic time versus Rust's BTreeSet.

[observed] The JS formatter uses the unmodified base snapshot 002
number.lsrk, SHA-256
499afd8946265a4571ac92f25f6c1a777366941ed7df6123b68c461690ca5aeb.
No other Exact3 crate or external Rust implementation runs inside the
K code. The adapter allocates projected row arrays and may run a walk
twice for sized output. The inline arena threshold is a compiler detail.
The passing Rust allocation test counts Rust global allocator calls
only. It gives no bound on native allocations through C.

## Split and integration

[observed] The coordinated split required the following extra work.

* The frozen shared types contain sums, private and nested records and
  booleans. Joined functions take and return records, including
  PlanInstruction and PlanReader. Only the independent public integer
  declaration PlanCodePatch could move into an import. The owner option
  still needs one standalone file, so its build reuses the declaration
  by concatenation. Both forms are checked.
* The schema group did not yet provide an opcode accessor at the merge.
  The local K descriptor generator takes an ordered projection. The
  Python harness transports JSON fields to it. Cargo also supplies the
  actual enum, table and opcode descriptions through the build adapter.
  These inputs must yield identical bytes. The committed K layout makes
  the library buildable without Exact3. The generator remains exercised.
* Before schema and semantics integration I had to specify the u32
  projection strides and copy the columns through the Rust boundary.
  Pagination uses a local binary search over resource IDs. Retire the
  transport and share that lookup when the table implementations join.
  No shared type change was needed.
* The merge added debug and pool to the join, plus standalone audit
  requirements. I repeated the builds with these files and replaced a
  prototype build-time Stdlib/operator lookup with live calls. Rust
  loses const evaluation of those four helpers in this temporary overlay.
  Code in other groups remains Rust in the integration test.
* The first compiler needed llvm-ar for deterministic archives. Update 2
  uses the system archiver. The new name checker rejected a reader join
  without base_validate. Including the lead's shared text snapshot fixed
  the join. I had to repeat the build and every focused mutation because
  the reader pulls in that dependency even for a byte-only client.
* Rust ThinLTO needs Cargo's artifact directories. On this host Cargo
  shards rlibs below release/build. Assuming release/deps failed with
  E0463. The driver now takes the filenames from Cargo artifact messages.
  The ordinary Rust oracle and the overlay share no production changes.

[inferred] Keep the current syntax for this port. A local binding before
stack indexing satisfied Lean without wrapping arithmetic. For repeated
owner and callback diagnostics see the lane BLOCKERS.md. The existing
record-import trial covers the remaining module constraints. No new language feature is proposed here. The large residual count
and the costs of projection, key deduplication and per-call marshalling
remain work for a separate integrated pass.

## Audit preparation

[observed] A Label from another assembler can acquire a local target
after the jump is written. Rust checks that reference at finish. The
session now defers it too. Immediate place and is_placed calls still
refuse invalid labels. The session probe checks publication, retry,
invalid arity, width, jumps and independent writers. New negative cases
distinguish bad plan references from a missing projection and preserve
the owner callback order before dereferencing a body. The validator
keeps the first operand error. The internal row-order check also keeps
the reader's needed and available byte counts.

[observed] The first run on Update 2 stopped at the undeclared reader
dependency. A run started with the old line counter subsequently failed
when the CSV switched to wc -l. Both the driver and ledger now count
newline bytes. The archived driver runs from a fresh directory with
ordinary tools, including the system archiver. The K-only run unsets
RUST_TREE. No platform math function occurs in these four files.

[inferred] The separate Rust integration target is useful here because
a K-only replay would miss owner routing and adapter mistakes. The
same target exercises the original crate and the K overlay, including
all assembler convenience methods, every opcode and Stdlib entry,
15 byte streams and the refusal cases. The two upstream suites retain
their original test bodies and run separately.

## Final checks

[observed] The compiler at 378c10b8 verified the joined owner with
675 of 1,030 sites approved by Lean and 355 residual runtime checks.
The ordinary library had 441 of 615 approved and 174 residual sites.
The three-arm tests cover 61 opcodes, 733 decode steps, 460 validator
cases, 166 query keys, 14 pairs of page projections and 42 number
inputs, plus the protocol boundaries. Node replays all 733 steps on
Wasm. Freestanding Arena consumers still fail to compile. The native
session uses unbounded arenas and explicitly tests short host output.

[observed] The first mutation sweep exposed tests missing a branch
beginning exactly at a callback end and another targeting its header.
Two search mutations made the loops repeat forever. Probing beyond
the last jump boundary and looking up a page in an empty slice first
turn those changes into observable checked failures. Other survivors
led to cases for a future label, a missing patch, prefix spellings in
the schema, the first forbidden Stdlib ordinal, page row bounds, a full
visit set and the shortest decimal on the rounding boundary at 1e23.
The repeated sweep tests unchanged controls in isolated copies.

[observed] The [final sweeps](mutation-results.tsv) used the default
seed on 11 group files and the unmodified number dependency. The
declaration and layout have no eligible faults. Of 400 seeds, 367
were refused and 33 were equivalent for this port. See the
[per-change reasons](mutation-survivors.tsv). Of these, 29 affect only
text parsing functions the group never calls. The remaining four are
two equivalent owner routes, a nonempty formatted length and a leading
zero limb normalized before use. No credit is claimed for vendor parsing.

[observed] A previous combined sweep timed out on a pagination
search that could repeat a matching midpoint. The decoder now runs
the empty-list test first inside a single sequential test so a trap
terminates the mutant before it can enter the loop. The named replay
includes the audit's self-targeting jump. The first jump makes the
second jump's start a valid boundary, so a strict forward test is
the only remaining reason to reject that target.

[observed] The independent audit passed on Linux x86-64 before these
changes. This archive run used macOS arm64. The driver takes its
paths from the environment, uses system ar and writes scratch receipts.
The adapter retains fixed schema mappings and has different assembler
diagnostics. Keep the port experimental.

[observed] The final [receipt](evidence.json) records 23 passing K
tests on all three arms. Stock and overlay each passed 164 exact-plan
tests and 28 exact-plan-analysis tests. The same three upstream ignores
remained. Both extra integration targets passed the two audit tests
with identical results on all 15 runtime streams. Hashes of all 63
files in the archive's code directory matched before and after both
the K-only and full runs.
