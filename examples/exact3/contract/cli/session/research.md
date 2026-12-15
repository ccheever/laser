# Session state across incremental compiles

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Scope and decision rule

[observed] The session group owns the five paths in coverage.csv. The
interface follows PLAN v1 and the checked loans in LLP 0041, What the
ports taught us. The portable widths follow LLP 0041.004, One decision
before verification. Scope excludes replacement of shipping Rust. The
lane fence leaves Astra, Fable and Neon seats open. No review was run.

[inferred] Measure nested path observation before widening. Use 16
pre-interned IDs with duplicates, eight in a nested frame, compare each
sorted unique result with optimized Rust using the same loan. Also run
shipping CompileSession with the corresponding Paths including conversion
back to IDs. Alternate order over 11 pairs after warm-up and include a
second Rust time as a noise control. Report median paired ratio and
range, elapsed nanoseconds and allocation costs. Require a repeatable
improvement including integrated builds before proposing adoption.

## Path observations

[observed] Seventeen deterministic traces include the empty frame and
an inner refusal. The host supplies IDs in Path order. The K suffix
uses binary insertion in one loan, 64 bytes for sixteen u32 observations.
The equivalent Rust loan has the same storage. The shipping call also
allocates the two Vecs and PathBufs. Neither loan measures interning.
The short-loan test and flipped ordering mutation are in evidence.json.

[observed] The first [paired samples](bench.csv) put K at 1.409 times
the optimized ID comparator (range 1.111 to 1.457, control median 1.003).
Shipping Rust including path conversion is a different scope. Keep the
reference. Repeated host calls and input ordering need integrated timing.

## Cache, context and retention

[observed] In the initial combined replay 28/28 passed on three native
test arms and Wasm, and five targeted mutations failed. K borrows 9+6N
u64 words per table, doubling N for the file spill. At full capacity
that is 196,824 bytes across all tables plus 56 bytes for stats and tick,
excluding payloads. The prototype reserves full backing on first use.
It scans up to 1024 live keys before looking in spill. Path interning,
ASTs and remapping are Rust costs. No end-to-end parity claim.

[inferred] Keep the private numeric tables. An index keyed by digest and
path would reduce scans. A generational artifact store should precede
optimization. The join keeps the shared schema unchanged. Base snapshot
006 supplies digest and text validation unchanged. Rust callbacks own
contract-syntax, exact-forma, contract-types and contract-lower data until
their document IDs and equality operations are available in the driver.

## Callback and byte boundaries

[observed] The session now issues identity-checked requests for back
edges in PLAN v1. A refused graph base is already a graph. Requiring
a tail callback on that path would change the result. Sequence
exhaustion is an explicit overflow. The state tests exercise refusal,
cancellation, stale replies and nested contexts. The Rust adapter
currently runs those compiler calls synchronously in Rust.

[observed] Each of three K cache entry points agreed with Rust SHA-256
and UTF-8 on 505718 valid and 494282 invalid inputs in the first seeded
run. The generator checks digest bytes and whether insertion was
permitted. Parser correctness depends on other groups and is outside
that comparison. The reserve and publish split made cancellation
testable without any host callback in the K test.

[inferred] No language change proposed. Existing scalar and slice loans
cover these state transitions. Directly importing the shared record types
removed duplicate layouts. The graph still needs pinned payloads, which
a copied record alone cannot provide.

## Raw path follow-up

[inferred] Sorting paths to make ordered IDs in the host duplicated
the K work. Replace it with direct K component comparison on raw Unix
bytes. Repeat the ID baseline and add a second pair on the same sixteen
names. That pair includes packing, all PathBuf copies, nested restoration
and conversion back to the same checked IDs on both sides. Use the same
11 alternating samples, median ratio and full range. Count requested
allocation bytes in a separate single-turn run. Retain Rust if either
comparison regresses or is unresolved.

[observed] The [repeat](bench-paths.csv) gave a median K/Rust time
ratio of 1.716 (1.247–2.234) on ordered IDs. Rust/Rust was 1.032
(0.781–1.656). Including packing, K/shipping was 1.238 (0.844–1.679).
A separate [one-turn counter](memory.csv) found no heap allocation in
either ID loop. Shipping requested 1,222 bytes across 25 allocations
and reallocations. The adapter requested 2,576 across 55. These sums
measure allocation traffic. Peak residency and whole-compiler cost
remain open. The two ID runs agree on direction, with variable size.
Keep shipping Rust. Follow up with a packed path loan supplied directly
by the workspace and measure the full pass again.

## Owning the cache path index

[observed] The first adapter searched Rust PathBufs and computed the
free ID from live leases. In the follow-up, K stores paths in two
packed byte loans and chooses their IDs. cli_cache_path marks IDs
from both the main and spill tables, matches by Unix components and
replaces only an unpinned range. A pending parse prevents a second
intern. A short loan is detected before a suffix moves. The host
receives a grow request and retries with the original bytes.

[observed] This adds 12,304 bytes for 3,076 u32 endpoints at production
limits, plus the two byte loans and a 2,049 byte temporary bitmap.
The original cache size above excludes these. Unused spans remain
available until reuse or reset. A large replacement may shift the
packed suffix. The arrays persist across calls in host backing.
The typed AST, diagnostic and Forma payloads still require Rust leases.
Compiler update 6 can pass records and editable arenas within one K
call. It cannot put those foreign objects in a K arena or turn the
driver's captured Rust closure into a private named operation.

[observed] A shorter mutable prefix made with take was read-only.
The [diagnostics](oracle/failures/path-loan.txt) led to lending the
whole bounded bitmap and validating against the endpoint count.
An initial bypass of cli_missing_file_key survived because the probe's
successful ID was zero. The negative control now asks the binding
directly to reject an existing entry. The new interning probe uses the
same data at a second path so a constant ID cannot pass.

[inferred] An index with separate ranges per slot could avoid shifting
long suffixes, but must account for fragmentation and compaction.
Measure full traversal time and memory after the graph and syntax
leases are joined. This experiment proposes no language change.
