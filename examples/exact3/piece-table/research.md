# Piece-table port study

## Ownership and scope

K scans physical lines with a call-local Rust lexer. It distinguishes nested
comments, quotes, raw-string hashes, lifetimes and adjacent tokens. The table
reader builds a parent-linked tree and a byte pool, then links rows in path
order. Growth validation retains signed intermediate sums in two words.
A revision first tests retention and retirement, then checks nested transfers,
combined allowances and splits. It answers the whole query batch before
releasing the index. Rust owns the interface values needed by consumers.

Shared snapshot 007 supplies UTF-8, radix and decimal operations. The
TOML reader comes from base/snapshot/007/toml. K copies decoded values
into persistent nodes before reusing the reader buffers. Fold checks
compare packed dates and times, normalized signed zero, IEEE binary64
values and nested tables by key. NaN compares unequal. Local helpers
implement blank text, path framing, output formatting, pools and ordering.
The 374,730-byte table and the Rust error seeds are covered. Snapshot 007
provides the error location, width and reason. The matching shared
diagnostic module formats the context. Earlier synthetic offset tests
now use full reference answers for the same tokens, including malformed
radices, nested arrays and duplicate keys. The growth parser treats a
date or time as its normalized string for duplicates and retention.
Calendar metadata remains typed. Both text and typed paths use the K
calendar renderer, including for comparisons against quoted reasons.
No Exact3 workspace dependency was reimplemented.

The batch format escapes control bytes in paths. The Rust adapter replays
a revision per separate query, so a large number of queries can cost much
more than retaining a Rust map.

## Independent audit

The previous event allocation scaled with the full incoming byte count.
The typed path now passes table values directly to K. The text path retries
on actual scratch pressure. The new capacity tests cover a 1 MiB comment
and a 65,537-byte path, plus arithmetic at the u32 event and input bounds.
The adapter still needs memory for node, event and output arenas. The
input-length test alone cannot guarantee that a dense document will fit.

The latest results are in [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) and
[evidence.json](evidence.json). Each crate now verifies its vendored base
snapshot. Named regressions, generated comparisons and observed FFI
calls cover different failure modes. A second probe now changes
the reply after a successful K call and checks the public result. This
also catches an adapter that calls K and discards its reply.

## Earlier evidence before the independent audit

With both 378c10b8 and 2f0700f0, Rust 1.100.1 and both targets, Lean
approved 793 of 1,467 sites with 674 residual. The Wasm replay approved
1,045 of 1,721. All 141 Rust vectors and 18 K tests passed on optimized
native, ASan/UBSan, Pilot and Wasm. All 19 named mutations caused an
assertion failure. Additional optimized calls matched 5,000 source counts,
1,000 classifications, 419 maps or exact errors, three single rows,
400 transitions and 602 revision results with 4,816 owner queries.

Kmutate sampled each implementation file through an independent
Wasm build and the committed vectors. The searches recorded in
`oracle/faults.tsv` include 303 seeds, 242 refusals, one timeout and
60 survivors. These figures precede the final private tests. Coverage
added after the searches includes path escaping, Unicode whitespace,
scanner cursor positions, short storage, event links, numeric fold
metadata and failure attribution. Equivalent changes are explained in
`mutation-survivors.tsv`. On recheck the expanded suite refused 53 of the 60 survivors and
seven were equivalent. The non-advancing scanner mutation still timed
out. Timeouts earn no refusal credit. For entries with multiple instances
of one operator on a line, the recheck tried each matching position.

Both clean archive checks ran on arm64 macOS. The evidence summaries
differ only in the compiler pin. Reharvesting all six Rust
tests and extra cases reproduced the committed vectors byte for byte. The
new cases exercise opposite old/new failure precedence for transitions and
revisions, duplicate rows with invalid growth, and sums on either side of the
64-bit limit. Native assertions cover individual length, event count and
allocation arithmetic limits without making large allocations. The separate
Wasm trace reached all 65 pt_ functions, including the pt_case test helper.
The check left source bytes and timestamps unchanged.

The audit reran the default fault sample per local implementation file.
See `oracle/audit-faults.tsv`. The replay refused 295 of 303. Seven
equivalent changes are in `mutation-survivors.tsv`. One mutation in
source.lsrk at line 70 changed the progress check and timed out. The
timeout earns no refusal credit.

The Rust workspace needs an offline-unavailable ibex Git dependency.
The harness isolates pinned crate copies under scratch, prunes the lock with
offline metadata and checks locked registry versions before release builds.
The integration runner compiles both stock and K-backed suites, then restores
the full pinned repository as test data. Each ran 48 tests. Six piece-table,
20 governs unit and 18 governs pieces tests passed. One of four design-record
tests passed. The same three failed with unchanged Rust. The failures concern
the check resolver, header syntax and ungoverned paths. Rung 2 is the limit.
The separate exact-loop probe is recorded in the lane report.

## Authoring

A field named short survived the K front end and failed in C. The writer now
uses full. The Lean gate accepted computed loop bounds after hoisting the
bound or writing an explicit while loop. Wasm needed guarded wrapping
multiplication to avoid a missing __multi3. Native linking uses the Apple
linker for this SDK. Update 1 imports public integer record declarations.
The private revision and writer carry booleans and cross function boundaries,
so the deterministic join remains necessary. All types live in types.lsrk.

## Timing check at 378c10b8

The archive benchmark ran 2,000 counts of source.rs per implementation
per sample in one optimized process. Both implementations returned 276,000
lines each time. Combined peak RSS was 2,179,072 bytes. The shared host
also ran other jobs. These are raw observations for this workload.

| Rust ns | K ns |
|---:|---:|
| 77691791 | 107280125 |
| 43652542 | 116698542 |
| 47244750 | 109821292 |

## Single timing run on the earlier dc92ac9b compiler

`bash check.sh bench` counted source.rs 2,000 times per sample in one
optimized process. Order alternated, starting with Rust. Peak RSS for the
pair was 2,228,224 bytes. The K call also validates UTF-8. It was slower on
all three pairs. This shared-host observation does not measure table parsing.

| Rust ns | K ns | Lines on both |
|---:|---:|---:|
| 21378291 | 28899709 | 276000 |
| 25911166 | 27233375 | 276000 |
| 20567291 | 29247250 | 276000 |

## Update 7

The generator now runs another million TOML comparisons with malformed
values, repeated fields, Unicode paths, control characters, multiple
headers and CRLF. It compares the whole error string. The typed test
passes metadata with both zero signs, both infinities, a NaN with a
payload and the smallest positive subnormal. Direct inspection of K's
ingested values checks all 64 bits. Typed and textual inputs include
growth reasons that compare equal after calendar conversion.

Compiler 3214567e sampled four edited implementation files. See
`oracle/u7-faults.tsv`. The first pass refused 149 of 160 mutations.
A cursor mutation at api.lsrk line 46 timed out and earns no credit.
New tests refused eight survivors in isolation. Two changes are
equivalent on supported inputs, as recorded in mutation-survivors.tsv.
Unedited modules retain their recorded sweeps in oracle/audit-faults.tsv
(2f0700f0). The intervening round 3 sample used 9d7587d8.

### Source counting on 3214567e

The clean archive's native release harness ran in `bench` mode on the
shared host. Each sample counted source.rs 2,000 times per implementation,
yielding 276,000 lines each time. The process running both implementations
peaked at 2,244,608 bytes RSS. K also checks UTF-8 in this workload.

| Rust ns | K ns |
|---:|---:|
| 29674750 | 71351334 |
| 25864750 | 78470958 |
| 30194041 | 73791875 |

## Round 4

Stable merge sorting replaces the pairwise duplicate scan and linear
insertion into the piece list. Each pass visits each node a constant
number of times, and the run length doubles. The cost is O(n log n)
key comparisons per list with one index link per existing node. Growth
pairs order by delta bits and normalized reason. The order is private.
Pair equality and the original sequence determine retention. Missing
paths, invalid rows and duplicate rows still fail in source order.
Single owner queries and repeated path lookups remain separate costs.

The release comparison on 3214567e measured entire calls to ceilings,
including deserialization, the K adapter's buffer retries and returned
map construction. Inputs had permuted keys or equal deltas with distinct
reasons. Rust and K returned identical maps. The final duplicate in the
growth list also produced the same full error. These are single samples
on a shared host. The earlier audit used a different machine and load.

| Input | Rust ms | K adapter ms |
|---|---:|---:|
| 20,000 rows | 49.31 | 41.53 |
| 100,000 rows | 309.49 | 307.24 |
| 20,000 growths | 7.19 | 36.07 |
