## First differential

The pinned release Rust tests passed (85 cases, 10 ignored in the two
packages together). The first replay uses explicit u32 lengths, borrowed
bytes and fixed-width wrapping arithmetic. See evidence.json for counts.
No replacement timing claim follows from scalar tests. Shipping Rust stays.

## Generated operations

202 schedules of 400 steps include every seed in the reference test,
the maximum seed and a fixed additional seed. The unmodified generator is
included by path in the oracle. Six ordered prefix lengths and rolling
FNV-1a digests per seed cover all encoded bytes. A digest collision is
possible. The adapter replaces generate.rs in a scratch copy, including
the module used directly by the dependent. The Wasm replay explicitly
requests 8-byte takeover suffixes to match the native Rust oracle.
The production encoder allows both 4 and 8. The record import update
does not cover passing an edited ScStream to sc_pick.

The bench alternates nine 32-seed pairs after a warmup. Medians were
10.36 ms Rust and 10.05 ms K. Requested allocation totals were 10,754,811
and 3,715,072 bytes, including one output buffer per seed. The allocator
counts Rust heap requests, including the loans, with no tracking of stack,
peak RSS or allocator reuse. K uses no heap internally. Both hash the same
encoded bytes. The encoding cost and instrumentation favor no conclusion
about trait-level throughput. Raw samples are in oracle/baseline.csv.

## Driver and reference model

The driver uses the local copies of store/api and store/memory.
The memory copy was refreshed at the audit merge with the existing
API prefix mapping. No changes were made to the original examples
or other lanes. The reference is a private single-directory registry.
The handle slots hold at most one current and one new writer. A step
submits up to 279 initial writes, including the duplicate single-byte
keys. Later writes cannot introduce more than two fresh keys, because
only the first takeover commits the successor batch. The original fixed buffers covered those schedules but failed larger
direct model tests. Both the registry and the row index now grow. The adapter supplies
the backing loans, and K owns cursors, batch charging, last-write resolution,
merge staging, publication and lease state. A refusal discards the stage.
The first stale commit must fail before publication, and a second refusal
is checked on the actual handle.

The reference lookup borrows offsets until the next registry edit. It
runs on a private immutable reference view during nested reads. It cannot
replace an unrestricted Store with arbitrarily many keys. The driver
always drops the private registry at exit. The integrated workspace
replaces generate.rs and lib.rs in full. A tagged request table
covers each closed set of operations. K chooses the next call for
stale reads, interleaved snapshots, invalid probes, reverse lookups,
reopen and destroy. The host moves a writer through the caller's
FnOnce and invokes arbitrary implementations while the Rust loans are
valid. The compiler cannot express the callback type directly. The
request interface keeps this an external effect.

K records offsets and bytes in caller-supplied buffers for the nested
keys, stale projection and visitor results. The host can grow a loan
between calls. Equality compares complete typed packets in K before
the adapter renders a failed pair with Rust Debug. The diagnostic
includes a UTF-8 preview of each side. A mutation capitalizing the
delimiter was initially accepted by the length and ellipsis check.
The updated test compares the suffix through the final byte.
The tests also cover refusal variants, zero-length values versus
absence, invalid spans, capacity exhaustion and competing errors.

The private harness runs the defects in src/tests.rs and records the
seed, first failing step, operation and complete rendered detail. A
second harness runs those same inputs with the adapter. Laser replays
the formatting from the observed fields, plus the generator, a stale
commit and a successor commit. The three-arm tests alone do not exercise
the Rust closures. The real directory, races, snapshots and failure
propagation run at the integration boundary.

The extra memory test links the vendored registry for seven cases from
answers.rs and the interface-only unit test, using the original case
bodies. The fixtures use explicit close. The ordinary suite still runs
against the stock dependencies. The subsidiary SQLite check exercises
the same Rust test modules with the adapted native store, including the
five file-host schedules and crash cuts. The driver, file-host and
supplementary counts overlap. They are separate executions.

## Audit on the second compiler update

The joined sources contain no dynamic eq_at needles, duplicate names,
f32 arithmetic, i64 slices or exported arenas. The compiler checks
unresolved calls. At this pin, record-valued helpers required a fixed source join.
The Wasm test build used two separate linker arguments for a 2 MiB
stack. The 112,000-byte output scratch array is confined to the replay.

The kmutate sample uses seed 1 and 12 faults per implementation file.
It exposed missing cases for a short interleave loan, exact preview
length, disk equality, missing takeover and invalid output widths.
The drive cases were added to the main replay. A smaller three-arm
guard test also runs on every full check. It requires valid commit,
lookup and space result shapes and a two-word cursor. Each of the four
corresponding guard mutations was rejected. The independent native
mutation runner includes both groups.

One changed comparison in sc_commit produces the same result. If a
key fills the rest of the packet, the next four-byte value length is
missing. Either check refuses before any state can be published.
The exact edit is in mutation-survivors.tsv. Nine malformed prefixes
exercise both length fields and the missing value. The original loop
over these prefixes failed the Lean cutpoint check. Using nine constant
prefixes avoids that failure without dropping an input.

Repeating the generator sample on a stable copy after the new tests
compiled found one additional fault. Combining the short pool and
invalid state checks with AND allowed the maintenance step to succeed
without a key pool. The guard test now supplies an empty pool with a
valid state and enough output space. The exact mutation is retained.


The expanded sample and the separate replay of each survivor are in
oracle/kmutate.tsv. The replay edits one line in a fresh source copy
and runs `./check.sh mutate`. A dash means the initial check already
refused the edit. The recheck refused every behavior-changing survivor.

## Third compiler update

The shared compiler changed while the earlier checks were running.
The replacement runs use a byte-identical scratch copy of the binary
named by the environment so that every invocation uses the same pin.
The update accepts more record imports and checks edits of fields and
elements. The crate already uses local variables or writable slices.
The existing source join preserves the original vendored files, their
private helper names and the single ABI used by the adapter.
The Wasm replay now uses a single linker argument for the 2 MiB stack.

The full run on 2f0700f0 passed 329 replays on the three native arms
and Wasm, a separate native guard case, 66 explicit mutation checks,
14 integrated defect and model traces, 32 crate cases, 8 memory fixture
cases and 1,007 enabled file-host tests. Nine additional paired samples
are in oracle/paired-2f0700f0.csv. The generation medians were 22.735 ms
Rust and 15.395 ms K. The allocation counts matched the first samples.

## Archive audit

The seed 1 sample covers 40 faults per production file. Of 160
changes, 144 failed initially and 13 more failed in the expanded replay.
Three equivalent edits are explained in mutation-survivors.tsv. The
new cases include invalid UTF-8 on either side of a comparison, exact
and short message buffers, a key crossing 1,024 bytes, malformed registry
and visitor loans, non-durable opens, refusal before publication and
the first nested failure taking priority.

The reference schedule generator and preview formatter come from the
pinned source. The release comparison uses 1,000 seeds with 1,000 steps
each, including the initial large commit and repeated takeovers. It
compares complete step bytes. The formatting cases vary UTF-8 and
lengths around byte 512. The private visitor tape has no stock Rust
decoder, so a separate checked Rust cursor reads its three lengths.
Valid commit packets go through stock Batch::new and the truncated
packets must fail before publication. The runner also compares reply
bytes, refusal text and Difference display. The adapter passes the
visited row count at full width. For the private reference, even the
unbounded range fits the offset loan. The generator has 277 initial
keys and only the first takeover publishes two extra keys.

## Fourth compiler update

The previous tests depended on properties of the current generator.
The reference can now accept a 131,073-byte value and return 281 rows.
The linked Rust probes compare both behaviors with the memory store.
A separate invalid generator exercises the independent validation step
before the candidate builder. Both the refusal and the operation name
must match. On mismatches the adapter supplies full Debug strings
within the ABI width. K decides how to truncate and join them.

The linked schedule check observes the actual decoded Step values
and must fail with the shift changed from 30 to 29. The instrumented
bindings also test whether callers depend on successful answers. The
transcript includes missing keys as well as messages. See
AUDIT-RESPONSE.md for the findings and the new 160 seeded mutations.

Nine paired generation samples on 9d7587d8 are in oracle/paired-9d7587d8.csv.
The medians were 16.361 ms for Rust and 15.387 ms for K. Each Rust
sample requested 10,754,811 bytes and each K sample requested 3,715,072.
These measurements cover schedule generation only.

The clean Linux archive on 9d7587d8 passed 343 native and Wasm cases,
one additional native guard, 64 explicit changes and five guard changes.
Lean approved 454 sites and retained 281 runtime checks per target.
The linked driver matched 18 stock traces. The three linked probes
passed and the altered generator failed at seed zero, step zero.
All 34 altered answers and all 34 bypasses were detected. The eight
generated comparisons matched a million inputs each. The ordinary and
ignored suites passed 29 and three tests. The memory fixture passed
eight and file-host passed 1,007 with 117 ignored by default.

## Fifth compiler update

The nine paired samples in oracle/paired-91ed8193.csv give medians
of 15.351 ms for Rust and 14.555 ms for K. The schedule checksum
and allocation counts match those on the fourth update.

The full check passed again on Linux with 91ed8193. The compiler
and Lean checker hashes stayed fixed. Lean approved 457 sites and
retained 278 checks per target. The remaining evidence, including
the operation transcripts and both sets of 34 runtime witnesses,
matched the fourth update.

## Compiler updates 6 and 7

The unchanged run on 335a4d45 passed 343 cases per native arm and
343 Wasm cases. Lean approved 457 sites and retained 278 checks per
target. The separate guard and its five negative tests passed. The
paired schedule medians were 14.388 ms for Rust and 13.361 ms for K.
Requested bytes remained 10,754,811 and 3,715,072 respectively.

The update 7 runner requires a version 2 report with exactly the
requested complete entry, no entry errors or fuel exhaustion and an
explicit status for every test. A negative probe needs a failing
assertion. Conformance K, vectors and cases are unchanged. The four
seed 5 samples retain their original compiler in oracle/kmutate-pins.tsv.
Of the 160 independent edits, 154 were rejected after replay and six
were equivalent. See mutation-survivors.tsv. The combined SQLite
driver now also crosses the stage and diagnostic bindings.

On 3214567e the same 457 sites were approved and 278 checks remained
per target. Nine paired schedule samples in oracle/paired-3214567e.csv
gave medians of 15.391 ms for Rust and 14.042 ms for K. The allocation
counts and output checksum matched the previous run.

The full update 7 run reproduced the update 6 counts and witnesses.
The enabled file-host tests passed 1,007 cases, leaving 117 ignored
by default. The other runs passed 29 ordinary tests, three ignored
tests, eight memory fixtures and three linked probes. The altered
generator failed at seed zero, step zero. All 18 traces and eight
million generated inputs matched. Both kinds of fault were detected
at all 34 direct bindings.

## Second independent audit

The reviewer found no different answer on the generated schedules.
The private reference still uses a packed u32-addressed memory store.
A merged registry above 4,294,967,295 bytes can return Full. The
adapter previously refused when just the upper estimate exceeded
the limit. sc_loan now caps the estimate, letting sm_apply use the
actual merged size. The replay straddles u32::MAX without requiring
a four GiB allocation. A real registry of that size was not run.

Key offsets are local to a byte and span loan. When sc_remember
reports a short loan, the adapter retries on a new page. Earlier
keys remain available in order. sc_visitor receives the full u64
visit count. The linked loan_pages probe crosses the span and byte
limits separately. It also checks a full row page, the first row
on the next page, a third page and failure priority. One encoded
row, with its nested reply, must still fit a u32 slice.

The first sample found a changed result outside the calling driver's
normal use. If a batch entry fails, writing cost.detail into credit
can consume the remaining bytes. The driver discards the failed
batch so the error status alone did not catch this. The shared
test_model_loans now checks seven bytes of remaining credit, a refusal
one byte above budget and a successful exact charge afterward. It
also verifies an unchanged driver counter on a short loan. The
unmodified replay passed. The original unconditional credit write
and the reviewer's exact sc_view branch exchange both failed with
exit 1 from the comparison binary. The revised shared test reaches
all four files. The earlier sample is excluded from current counts.

The final two-job sample on 3214567e rejected 154 of 160 edits in
the file-specific replay. The remaining six also passed the full replay.
Their equivalences are in mutation-survivors.tsv, including the equality
case where either branch of sc_loan returns u32::MAX. No run timed out.
Deliberate edits to the source, committed vectors, test code, replay
script, vendored code, check.sh and results each invalidated the cache.
The wrong compiler pin was rejected separately.

The clean archive of 5853bba5ff passed 345 tests per native arm and
345 Wasm cases, one extra guard, 66 mutations and six guard mutations.
On both targets Lean approved 458 sites and kept 279 checks. This
includes a residual overflow check on the guarded sc_loan sum.
The linked Rust runs passed 29 ordinary, three ignored, 1,007 enabled
file-host, eight memory and four linked tests. All 18 traces and eight
million generated inputs matched. All 35 direct bindings had both
bypass and changed-answer witnesses. The generator shift was rejected.

The new nine paired samples in oracle/paired-audit2.csv give median
schedule generation times of 11.897 ms Rust and 12.015 ms K. Requested
bytes were 10,754,811 and 3,715,072. The checksum matched the earlier
runs. These timings do not cover the paged visitor.
