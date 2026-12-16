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

## Faults and coverage

[observed] The [module samples](oracle/failures/mutations.tsv) include
40 faults per implementation, 320 in all. The tests refused 316 and
none timed out. The three path index survivors and one overlay setter
survivor are equivalent under the loan invariants. Their reasoning is
in [the survivor list](mutation-survivors.tsv), together with an
earlier equivalent lower-bound pivot. The samples were taken as each
module landed across updates 5 and 6. The final direct suite repeats
seven targeted changes under update 6, independent of that sampling.

[observed] A failure in the first Cargo adapter build exposed the
private dependency on missing_file_key. The symlink mirror then
violated package containment. A physical SDK copy fixed that part of
the check. The source scan and all seven behavioral cases passed in
the first physical mirror. The broader CLI run aborted in a stack
test on a 2 MiB thread. The same test aborts in the unmodified Rust
control. Isolate just that named case in a child process and run
the full selection so an abort cannot hide later results.

[observed] The [update 6 run](bench-update6.csv) repeated the 11 pairs.
The median ID ratio was 1.743 (1.444–1.792), the control 0.996
(0.806–1.015), and the ratio including path packing 1.352
(0.714–5.865). Allocation counts and requested bytes were unchanged.
This is a shared machine with concurrent integration work. The wide
spread leaves the magnitude of the overhead unresolved. These timings
exercise observation, excluding cache traversal. They do not justify
adoption of the subsystem.

## Integration outcome

[observed] On compiler 335a4d45 the [full check](evidence.json)
passed all eight incremental cases and all 19 exact-agent-mcp tests.
The contract totals were 2,273 passed, 118 failed, two ignored and one
separate abort. The [Rust control](oracle/failures/control.json) ran
the eight assigned cases and the 119 unsuccessful names. It passed
the same eight, reproduced all 118 panic locations and aborted the
same isolated test with signal 6. Compare the [adapter excerpts](oracle/failures/integrated.txt)
with [unmodified Rust](oracle/failures/control.txt). For example, the
Notes ceiling of 33,762,858 instructions was exceeded by the adapter
(35,323,529) and control (34,732,203). All limits remained unchanged.

[inferred] The matching failures show that the current pin and host
already fail those checks. They do not establish that every behavior is
equivalent. Rung 3 requires a passing crate. Report the assigned test
file as replayed with no rung claim. The direct three-arm tests cover
selected traces, and the original large workloads ran only natively.
The adapter still depends on the foreign payloads and joins identified
in [the blocker report](BLOCKERS.md).

## Update 6 ownership pass

[observed] The [pre-edit rerun](oracle/baseline.json) used the same
335a4d45 compiler. It matched the prior 118 failed test names, one
separate abort, two ignored cases and 2,292 passes across both packages.

[observed] The original adapter stored the overlay map, found the
candidates in Rust and lent two IDs to K. Session overlays now use one
byte loan with sorted CliRange pairs. K reserves both names, compares
Unix components, shifts the suffix, invalidates the old text, returns
the winning range and snapshots the live prefix for temporary edits.
The cross-module edit in overlay_rows.lsrk takes the shared numeric row
type. A borrowed record array cannot be created in the local K test
([diagnostics](oracle/failures/rows.txt)). The native generator and the
Wasm test instead supply disjoint initialized row arrays. An overlay
costs 16 index bytes plus both byte ranges per key before spare capacity.

[observed] K now opens and closes observation frames and owns their
IDs, offsets, bytes and depth. The parent already holds the compacted
child suffix when it resumes. The unchanged sources and lowering
callers still write through a temporary Rust vector. Resolution and
edits need a temporary BTreeMap. No such map survives in CompileSession.
The new benchmark keeps the nested sixteen-name workload and charges
the adapter for the fresh backing and both output conversions.

### Retention

[observed] K now sequences the Forma parse requests and keeps the
source ID path bytes as ordered ranges. Repeated paths must survive
this capture. The retention owner also compares the two debug byte
sequences and chooses the first refusal. Rust still has to produce
the projection. Shapes.field_indexes is a crate-private shared mutex
in contract/types/src/lib.rs. Public fields alone do not characterize
the pinned Debug output. The lowerer also retains the real typed scan
and capture until its call returns. Retaining a path costs its length
plus an offset and an ID in the reused observation backing.

### Traversal loans

The shared CliFileLoad now carries the tick and spill binding through path
interning, probing and data publication. Rust executes the resulting Arc
transfers. Preserving the parser's real File and summary with their shared
identity still needs contract_syntax. A byte copy cannot remap the tree.

### Context keys

The K continuation now distinguishes NotFound from other errors and
from a dangling symlink. It constructs parent requests and joined names
using cli_parent and cli_end from the paths group's root.lsrk. A bare
design name requests the empty parent. A missing contract name uses dot.
The adapter forwards OS operations and converts Unix bytes. Resolve,
sources and edits still borrow or edit the actual BTreeMap. There are
no floating parameters at these entry points.

### Ownership controls and test scope

[observed] The staged modules contain 43 calls to 38 distinct K bindings.
A fixed [inventory](oracle/bindings.txt) prevents a deleted call from
shrinking the set of controls. In-memory replacements of one call in
each staged source with a Rust call were rejected. The binding probe
also changes each binding to return a default answer. For calls emitted
only by the staging scripts, it tests request semantics separately from
the caller. This does not show that every path through the CLI visits K.

[observed] In the [additional sample](oracle/failures/ownership-mutations.tsv)
178 of 213 changes failed immediately. Capacity, alias, overflow and
short-loan tests caught 30 more on replay. The original Wasm samples
were replayed for 34 survivors. A native-only case in generated.rs
checks the remaining maximum-length join. A zeroed, demand-paged parent
touches the final byte of each prefix. The correct code requested
4,294,967,295 bytes. The changed comparison returned status 7 instead.
The isolated correct process used 2,506,752 resident bytes at peak.
This virtual-size test assumes a 64-bit Unix host. Five changes preserve
the allowed calls. Their reasons are in mutation-survivors.tsv. This
sample overlaps the earlier retention sample and is reported separately.

[inferred] Shared record editing removed the reason for storing a
second overlay map in CompileSession. Numeric row loans still need
explicit capacity and byte positions. CompileCx remains expensive to
convert because the other groups expose mutable map fields. A future
join should let consumers borrow shared range rows directly. Forcing
conversion through the current Rust resolver is not a useful basis
for adopting K. No language change or sub-RFC is proposed. The
foreign object lifetimes need an integration design. The lane rule
prohibiting reviewers leaves Astra 6.3, Fable and Neon open.

### Timings after moving storage

[observed] The [first run](bench-steer.csv) and [repeat](bench-steer-repeat.csv)
use the same release binary, with eleven alternating pairs per run. Each
sample measures 10,000 turns. The repeat follows severe scheduling
noise in the Rust control. No samples were discarded. Ratios below are
medians with the full range in parentheses.

| Comparison | First | Repeat |
|---|---|---|
| K / equivalent optimized Rust, interned IDs | 1.654 (1.400–17.330) | 1.615 (0.035–1.799) |
| Second Rust / first Rust, interned IDs | 1.000 (0.780–34.834) | 1.001 (0.020–22.633) |
| K adapter / shipping Rust, nested paths | 1.064 (0.325–1.705) | 2.022 (0.575–3.559) |

[observed] The [meter](memory-steer.csv) gave the same result on both
runs. The ID arms requested zero heap bytes. Including path conversion,
shipping Rust requested 1,222 bytes in 25 allocations or reallocations.
K plus the adapter requested 1,252 bytes in 24. These figures cover
host allocation requests in one fresh observation turn. They exclude
stack, peak live bytes and the driver's temporary maps and payloads.

[inferred] No parity claim. The second run moved the path median by
almost a factor of two, and even the Rust control has large outliers.
The ID loop crosses the ABI on every record. A future optimization pass
should measure whole batches and reuse packed backing before profiling
the integrated driver. The full driver's time and peak space remain
unresolved. Keep the Rust implementation.

### Final integration rerun

[observed] After the ownership changes, the [33 target summaries](evidence.json)
matched the [pre-edit run](oracle/baseline.json). The unmodified control
again passed eight assigned cases, reproduced the 118 panic locations
and aborted the same small-stack case. The Notes instruction count
was 35,127,112 in the staged build and 34,661,137 in the control.
Both exceeded the unchanged limit of 33,762,858. These single
instruction counts suggest a regression. Paired driver timing is still needed.
The reports in oracle/failures now refer to this rerun.

## Shared session types and the audit on update 7

[observed] The checkout at 03cc742837 supplies the shared K definitions.
The compiler reports 3214567e49a7c269f30b969994aa3e2fde1541a2.
The four partial rows now borrow the same context, session, policy,
retention, compile, diagnostic and cache records as their sibling groups.
The native join stages modules unchanged and emits a single continuation
from callbacks.lsrk. A failed release build caught a dependency on the
test-only storage constructor. It now lives in storage.lsrk. The context
can hold an active policy while the Rust producer returns an ordinary
refusal. Driver stages 10 and 11 select read and lowered output for the
single-error and all-errors path calls. Warning ranking and budget charging
have direct K vectors. Real warning production and workspace reads still
take place in other groups.

[observed] I reproduced the two audit failures in separate processes with
the original and adapted cache modules linked together. In the first,
step 1026 counted a miss instead of a hit. Step 1027 supplied the wrong
file even though the cumulative counters agreed again. The second
unwrapped an absent slot. The live table's spill metadata belonged to the
last load even as the caller supplied an older load's Arc vector. Now a
load has its own path bytes and digests. Eviction copies the victim path
before its session ID can be recycled. Promotion reuses the corresponding
hole or retires it when no old victim is eligible. A clear keeps the
private load alive. The four traces in oracle/loads.rs compare File,
all four FileRefSummary sets and both counters after every read.

[inferred] The loan approach fixes the observed traversal conflict but
still pays for a private 6,146-word table per active file load, plus
name storage. The load reclaims those bytes on drop. The 1,024-row
bound assumes one session and no tick wrap during a traversal. A
FileLoad moved between sessions or a wrap while 1,024 older victims
are held has no parity proof. Shared cache_tables reserves an arena for
each transfer. The ABI cannot yet hold the same arena across calls.
Neither the storage bound nor the opaque Arc lifetimes satisfy R12 for
an unrestricted replacement.

### Observation ordering and cost

[observed] The old insertion loop moved the whole prefix for descending
paths. The first replacement checked direction, then used heapsort for
mixed input and kept the lowest encounter ID of equal paths. That
selection rule was wrong for raw spellings. See the section on matching
sort_unstable below. The comparator walks Unix path components, so
longer common prefixes increase the cost of a comparison.

[observed] The [scale trial](scale-shared.csv) uses eleven alternating
pairs after warmup, with the shipping Rust API and the K observation
adapter. Both include recording and materializing the result. Both
must equal the independently ordered paths. The input uses distinct,
equal-width ASCII names. Times are medians in milliseconds. Ratios
are the median and observed range of paired K time divided by Rust time.

| Order | Paths | Rust | K | Ratio | Range |
|---|---:|---:|---:|---:|---:|
| Descending | 20,000 | 1.24 | 1.80 | 1.59 | 1.43–1.70 |
| Descending | 40,000 | 2.50 | 3.62 | 1.47 | 0.36–5.10 |
| Descending | 80,000 | 5.04 | 7.26 | 1.44 | 0.55–2.32 |
| Mixed | 20,000 | 8.91 | 19.95 | 2.35 | 1.12–2.80 |
| Mixed | 40,000 | 20.46 | 58.72 | 2.71 | 1.82–3.80 |
| Mixed | 80,000 | 62.90 | 176.86 | 2.91 | 1.49–3.89 |

[observed] On [10,000 nested turns](bench-shared.csv), K divided by
optimized Rust on 16 interned IDs measured 5.11 (4.87–11.90). The
Rust repeat measured 1.004 (0.928–1.028). The adapter including conversion
versus shipping Rust measured 1.39 (0.50–3.05). The Rust ID control
still uses ordered insertion and has a short fixed input. It cannot
predict large-path performance. The [allocator trial](memory-shared.csv)
counted zero requests for both ID loops, 25 requests for 1,222 bytes in
shipping Rust and 24 for 1,252 bytes in the adapter for one nested turn.
These are Rust allocator requests, excluding stack, allocator internals
and any memory directly requested by the K runtime.

[inferred] The shared machine produced wide ranges. The descending trial
supports removing the quadratic loop. None of the primary comparisons
establishes parity. Keep shipping Rust and profile full compilation,
including callback conversion, table reservation and file remapping in
a separate integrated pass. The existing closure and arena workarounds
cover this experiment. No language change is proposed. The lane fence
kept all review seats open.

### Rechecking ownership before the Kept join

[observed] The [implementation table](oracle/failures/mutations.tsv)
and [additional samples](oracle/failures/ownership-mutations.tsv)
previously contained one final outcome per sampled fault. The retained sample
appears once. Of 619 entries, 600 were refused and 19 preserved the
tested results. No sample timed out. Update 7 accounts for 339 entries,
including 324 refusals. Earlier samples cover unchanged implementations.
The original combined update 5 and 6 file did not record a per-row pin,
so its historical compiler field gives both possibilities.

[observed] The reruns rejected 12 file-load, six lease, two context and
one overlay fault that originally survived. New tests exercise malformed
bulk offsets, mixed validity of the two snapshot row spans, live-key
priority, private spill retirement, refusal and exact transfer limits.
The [remaining cases](mutation-survivors.tsv) include shortcuts whose
removal changes runtime but leaves the output intact. Two branches concern
the first insertion into a fresh arena. They do not establish handling of
allocator exhaustion. The native callback check pins all four rendered
sources and compiles the extracted graph method. Reinstating the early
Rust return left the name counts unchanged and suppressed both expected
stub failures. The new source digest refused the change.

[observed] The update 7 integrated run reached all 33 suites. The
unmodified control reproduced all 118 ordinary failures at the same
Rust panic locations and the isolated stack overflow. The eight
assigned cases passed in each build and all 19 dependent tests passed
in the integrated run. The check remains red. These results leave
the source rows at rung 2, with the native test file at rung 0.

## Shared retained rows

[observed] The session now binds a slot once and asks K to resolve it
on each access. A mutable Rust caller can take, replace or clone the
value without a callback. A cached K presence flag would be stale after
such a write. The cell test exercises the rendered getters around an
external take. A lease guard would help only if callers could accept
a different Rust return type.

[observed] K now chooses a generation above the current cursor and
the incoming loan. The cursor travels with the session through each
compilation. A new standalone context can inherit an offered generation.
Checks lacking a result never publish a header. A checked pair uses the
same generation in its file and checked headers. The shared functions
consume a valid offer once, transfer the scan on save and preserve the
old backing on refusal. Tests cover distinct type and expansion IDs,
disabled keep, an unrelated root, stale generation and exhausted IDs.

[observed] The authored loan contains one opaque root. The Rust caller
can identify the Checked.file borrow but cannot export the private
syntax fields of a File. K seals and releases a local seven-word header.
That validates this transfer only. It cannot detect an already stale
Rust result that arrives with the same file reference. The checker
and parser must provide their original tables and generations for that
claim. Numeric handles do not implement Rust object ownership.

[observed] The two changed implementations contributed 52 sampled
faults. The slot test rejected all 12. The retention tests rejected
37 of 40. Replacing a strict maximum comparison with a non-strict one
leaves an equal ID unchanged. Deferring generation rejection to the
syntax and type owners costs extra work on a refusal. No valid first
push into a fresh arena exhausts its indices. Allocation failure was
not simulated. The combined tables now contain 631 rows with 610
refusals, 21 survivors and zero timeouts. All other samples were kept.

### Public retained checks and baseline

[observed] [One driver](oracle/kept.rs) exercised the unchanged Cargo
release library and a release build of the staged CLI linked against the
same optimized dependencies. Both use one codegen unit, abort on panic
and disabled LTO. We compared 30 public observations in each of two
modes, normal and EXACT_FORMA_RETENTION_VERIFY=1. All matched. The
[trace](oracle/kept-trace.txt) covers both stops, a syntax error, a
missing file, restoration, a cloned loan transferred to another session,
a Forma alias edit, a malformed design and its repair. A temporary path
is removed only after comparing the complete lines. The unchanged SDK
also passed all 26 forma_retention_reuse cases.

[observed] The [baseline](bench-kept.csv) and [repeat](bench-kept-repeat.csv)
each alternate order over 11 pairs. Each process warms ten checks and
then times 200 check_path_reusing calls at Stop::View with retained
take, write and read. The tiny app uses the unchanged overlay-A fixture
on disk. Reuse must succeed without a refusal. Verification is disabled
during timing. The first run overlapped integration. Its median paired
adapter/Rust ratio was 1.072, range 0.249–3.283. After the lane's other
runs ended, the median ratio was 1.166, range 0.687–1.624. Median peak
RSS from macOS time -l in the repeat was 8.42 MiB for the adapter and
7.67 MiB for the Cargo release. This measures the entire process.

[inferred] The relative cost includes other adapted modules, the cache
and the language boundary. A bare loan operation has no equivalent
public Rust entry. These runs establish neither a speedup nor parity.
Keep Rust and measure full compilation separately before adoption.
The issue is producer access and durable ownership. No new syntax is
needed to represent the borrowed IDs.

[observed] For this join the integrated run again passed 2,292 tests
including eight incremental cases and 19 dependent cases. The original
control reproduced all 118 ordinary failures at the same panic locations
and the isolated stack abort. No source row advances. The remaining
producer and mutable borrow requirements are recorded in NOTES.md.

## Matching sort_unstable ties (audit F7)

[observed] CompileSession::observe_source_paths calls sort_unstable then
dedup on PathBuf (session.rs:48–49). Path equality compares components,
so `w/d1/f0.contract`, `w/d1//f0.contract` and `w/d1/./f0.contract` are
equal but keep different bytes. dedup keeps the first element of each
equal run, so the returned spelling depends on where the unstable sort
leaves ties. The previous K rule kept the lowest encounter ID. Audit
seed 2 (oracle/observe.rs, audit_frame) produced a different spelling
from the pinned session. coverage.csv lowered session.rs to rung 1.

[observed] observe.lsrk now follows the same decisions Rust 1.100.1
makes for a 24-byte Freeze type. An extent of at most 32 uses a stable
insertion sort, which equals both Rust's insertion sort up to 20 and
its stable small sort up to 32. Longer extents first test for a full
non-descending or strictly descending run. Otherwise the quicksort has
a limit of 2·floor(log2 n). The pivot is median-of-three below 64 and
the recursive pseudo-median above it. Partitioning is the cyclic Lomuto
pass, and an ancestor pivot that is not less than the new pivot selects
the equal partition. The heapsort fallback uses the same sift rule. The
recursion is an explicit stack of at most 62 frames in a 192-word
FixedArray. dedup then keeps the first ID of each run. The toolchain
here ships without rust-src, so these decisions were checked only
against outputs, never against the library source.

[observed] The oracle drives the pinned CompileSession and records its
answers. `observe` covers 20 raw byte spellings, the 36-path audit
frame, six tie partitions from 32 to 512 paths at a nonzero start and
17 nested traces. `observe_boundary` builds a 63-path input that puts
the second-smallest element at the pivot ten times, which forces the
heap fallback with four choices of tied representative, plus a
descending run broken by one tie. Fresh Rust output equalled the
committed vectors byte for byte (25 and 5 tests). K passed all 79 group
tests on native O3, ASan/UBSan and Pilot and in Wasm.

[observed] The mutation sweep of the new observe.lsrk sampled 40 faults.
32 were refused by the regular vectors. retry.py replayed the 8
survivors with the boundary vectors and refused four more:
both heap cases, the descending tie and an empty extent. It also killed
the cx_keys capacity survivor through the native join check. The other
four survivors are equivalent. They are a final self-swap, the
small-extent shortcut and two disablings of the strictly descending
shortcut, whose input has a unique order. The reasons are in
mutation-survivors.tsv. The tables also gained the 13 overlay_rows
samples (two equivalent survivors) that the previous publish had
dropped. The final count is 631 samples, 615 refused and 16 explained
survivors, with no timeouts. The receipt is
oracle/failures/mutation-replay.json.

[observed] [scale-audit.csv](scale-audit.csv) repeats the paired trial
with the new sort over 11 alternating pairs. Times are medians in ms.

| Order | Paths | Rust | K | Ratio | Range |
|---|---:|---:|---:|---:|---:|
| Descending | 20,000 | 1.24 | 1.87 | 1.48 | 1.45–1.97 |
| Descending | 40,000 | 2.50 | 6.27 | 2.47 | 1.51–4.54 |
| Descending | 80,000 | 5.76 | 10.43 | 1.46 | 1.02–3.80 |
| Mixed | 20,000 | 11.06 | 21.99 | 2.51 | 0.69–3.40 |
| Mixed | 40,000 | 25.38 | 57.91 | 1.94 | 1.36–3.65 |
| Mixed | 80,000 | 60.22 | 82.73 | 1.40 | 1.08–1.83 |

[observed] [bench-audit.csv](bench-audit.csv) gives 16 nested IDs over
10,000 turns. K over optimized Rust has a median ratio of 1.469
(1.430–1.619). The Rust repeat is 0.998 (0.847–1.212). The adapter
including path conversion over shipping Rust is 1.060 (0.382–3.681).
[memory-audit.csv](memory-audit.csv) counts no allocator requests in
either ID loop. One nested turn makes 25 requests for 1,222 bytes in
shipping Rust and 24 for 1,252 bytes in the adapter.

[inferred] Mixed input at 80,000 paths fell from 176.86 ms with the
heap to 82.73 ms with the quicksort, because the same pivots split the
work as evenly as Rust's do. The remaining gap comes from comparisons:
each K comparison re-scans both byte ranges for component boundaries,
while Rust's compare_components skips the shared byte prefix first.
Caching component offsets per path or adding the same prefix skip would
be a library change in path_order.lsrk, not a language change. Every
range is wide on this shared machine, and none of these results shows
parity. Keep shipping Rust.

[inferred] Copying a library's unstable tie order is brittle. A future
toolchain can change ipnsort, and the vectors will then fail rather
than drift silently, because check.py regenerates them from the pinned
toolchain. A stable contract for the observed spelling, such as the
first-encountered one, would need a Rust change outside this lane.

[observed] The full check for this change exited 0 in 24 minutes. The
integrated run passed 2,292 contract tests, including all eight
incremental cases, plus 19 exact-agent-mcp tests. 118 failed and one
small-stack case aborted. The stock control compared 2,413 outcomes
by name and all matched, with the 119 shared failures at identical
panic locations. The source rows stay partial at rung 2 and the test
file at rung 0. Rung 3 remains blocked by failures present at the
Exact3 pin.

## Steering pass on 3214567e (2026-12-16)

[observed] origin/port/exact3 had no new commits and the compiler was
still 3214567e (update 7), the pin of the full check recorded above.
That check therefore stands as the rerun on this compiler. No K text,
vector or test changed in this pass, so every mutation record keeps its
pin and no sweep ran.

[observed] The review list in WORKAROUNDS.md applies as follows. R9 is
checked per adapter entry: 75 bindings are each replaced and refused.
R13 compares vendored base files by content with snapshot 007. Cached
mutation results are keyed by K file, vectors, scripts, vendored files
and pin. The check passes where the stock suite fails, by comparing
failures by name. The float items do not apply, since no float crosses
these files. For overflow, the LRU tick uses K's wrapping `+%` as Rust
uses wrapping_add. The six hit and miss counters use `+=`, so K traps
at 2^64. Debug Rust, which cargo test runs, panics there and release
Rust wraps. That point cannot be reached through the public API, so
I recorded it and did not change it. The R12 defect at 4 GiB of
overlay or observation bytes remains: K slices are u32. Raising it
needs the lead's CliRange to carry parts, and the 4 GiB defect is noted
in REPORT.md.

[observed] For each partial row I asked what Rust still holds. The
answer is other crates' objects (File, Design, Types, Expanded, Strings,
Plan), FnOnce closures that Rust callers supply, the Rust Option that
retained_mut lends, and the BTreeMap that other groups' resolve.rs and
edits.rs take. The paths group's resolve.rs, the driver group's lib.rs
and edits.rs are each still partial. Their adapters take Rust types.
None of these can move inside the session group. The five repros
still fail on 3214567e. BLOCKERS.md now counts the lines each
capability holds back: 41 in session.rs (plus 184 waiting on
producers), 20 in retained.rs, 87 in cache.rs and 20 in cx.rs. All 473
lines of the test file wait for a driver. NOTES.md gives the exact
store-based interface that would let cx.rs drop the BTreeMap.

[inferred] No row is raised in this pass. The next step that moves
work is in the paths and edits groups, then the syntax and types crates'
handles, not in new K syntax for this group.
