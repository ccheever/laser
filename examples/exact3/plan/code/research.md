# Plan code port study

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Exact3
**Author:** Codex
**Date:** 2026-12-15

Local contribution to [LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md).
Scope is the four code-group files. The lane brief excludes other
agents, reviewers and remote commands. Astra 6.3, Fable and Neon seats
remain open. All interpretations here are the author's.

## Assembly and validation

[observed] The first roster slice checked every Stdlib and Opcode wire
value. Seven tests then exercised assembly, schema binding, the reader
and validation on three arms. The first run let the index comparison
change from >= to >. Adding a slot operand exactly equal to the row
count exposed it. The next run rejected all 25 changes. See
[evidence](evidence.json) and [mutations](oracle/mutations.tsv).
A separate four-byte Arena probe still fails on native. See BLOCKERS.md
in the lane root. The native assembler owner uses unbounded arenas.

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

[observed] The final repeat took median 0.660 ms in Rust, 0.958 ms in
K and 0.663 ms in the Rust control per 200,004 decoded instructions.
The median paired change was +45.47% for K, with sample quartiles
+41.02% and +99.59%. The repeated Rust arm changed +0.22% with
quartiles −0.02% and +0.90%. K varied considerably during concurrent
work on this host. The previous baseline at f38b4323 was +44.57%
[+43.71%, +45.50%]. These are sample spreads, not confidence bounds.
Keep shipping Rust. Integrated performance remains unmeasured.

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
* The toolchain on this host needed llvm-ar for deterministic archives
  and Rust ThinLTO for the oracle link. The scratch runner resolves both
  without touching compiler sources. The pin's workarounds also exposed
  two dynamic eq_at test expressions. Both now compare bytes explicitly.

[inferred] Keep the current syntax for this port. A local binding before
stack indexing satisfied Lean without wrapping arithmetic. For repeated
owner and callback diagnostics see the lane BLOCKERS.md. The existing
record-import trial and Arena budget issue cover the actionable compiler
work. No new language feature is proposed here. The large residual count
and the costs of projection, key deduplication and per-call marshalling
remain work for a separate integrated pass.

## Final checks

[observed] The native and freestanding checks in evidence.json ran
against Exact3 fa6a2bcc and compiler dc92ac9b. The owner had 605 of
931 sites approved by Lean. The other 326 retain runtime checks.
The 17 K tests passed on all three arms, including all 61 opcode
layouts, 721 decode steps, 456 validator cases, 166 query keys,
14 pairs of page projections and 42 number cases. Node replayed all
721 decode steps against Wasm. The 54 mutations each failed their
named test. A prior run rejected 50 mutations before adding the
convenience methods and retry probes.

[observed] Stock and overlay each passed 164 exact-plan checks including
doctests and 28 exact-plan-analysis checks. The same three upstream
ignores remained in both runs. Two require unstripped binaries and one
concerns a full body allocation in the ordinary collection decoder.
The overlay regenerated the K descriptors in the Cargo build script
and checked them against the linked library's input. The standalone
build succeeded with RUST_TREE pointing to a nonexistent directory.
These results cover the four assigned files through rung 3 only.
