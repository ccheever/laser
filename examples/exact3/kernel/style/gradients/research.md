# Gradient experiments

[observed] The first fix-up submitted three nested loops in one
function. Lean reported “style.function 640 failed Lean cutpoint
check”. A forward scan from a known stop to the next one can hand
the gap to a helper. This form proved on both targets. A stray
colon on a renamed edit argument gave “unexpected : in expression”.
The generated comparator first borrowed the error one extra time
(E0308, &&str against &str). Mapping both references back to the
static string restored the comparison.

[observed] Rust aborts at gradient/placed.rs line 81 when a zero
box and a long repeating px ramp round the last cycle down to
minus one while the first is zero. The first harvest stopped
with “index out of bounds: the len is 0 but the index is 0”.
catch_unwind cannot observe this release profile's abort. The
oracle now runs zero-box repetitions in separate processes for
both builds and records the panic message. Ordinary successes
are still checked. The K placement status distinguishes this
case from a zero period, which paints the last stop.

[observed] The first comparison matched 1,712 fixed records.
The position parser requests a color before reporting a bad
length, so a missing or profiled color takes precedence. A
color hint with no name makes no request. The integrated example
agreed on the input token and result for every call. All 72
focused replays passed on the three native arms and Node Wasm.
The initial six generated comparisons passed a million inputs
each, including invalid bytes and 2,048 nested parentheses.

[observed] The five 40-change sweeps refused 179 changes initially.
The remaining 21 exposed 16 gaps and five equivalent edits. The
new tests cover signed zero, empty radial arguments, the exact
repeat ceiling, the layer maximum, short slices, clamping and
the transparent average. Reapplying the edits refused all 16,
including both choices of disjunction on the short slice line.
The five unchanged results are explained in mutation-survivors.tsv.
The first geometry probe used out for its local array. K reported
LSR0002, expected binding name, found out. With answer instead,
all 78 focused tests passed under O3, ASan with UBSan, Pilot and
Node Wasm.

[observed] A source-only build with the Rust tree unset gave the
same production source, 901,880-byte archive and 937,059-byte Wasm
as the full build. The repository checks passed 22 tests, issue
format and 1,701 references in 271 LLP documents.

[observed] The gradients group check on 2f0700f0 compared
16,216 fixed records and 47,000,000 generated inputs across entries.
All 647 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 42 seeded changes
and distinguished all 128 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 3,835 approved and 1,553 residual
sites. Wasm had 3,835 approved and 1,553 residual sites.

## Authored color publication

[observed] On 335a4d45, 1,718 records matched the integrated
example. Six additions cover all seven variants, signed motion
lanes, repeated references, dark and light averaging, callback
order and retaining or discarding an explicit interpolation.
Skipping ks_grad_publish aborted the example. All eight targeted
changes were distinguished. The final 82 focused tests passed on
O3, ASan with UBSan, Pilot and Node Wasm with 337 approved and
404 residual sites in the Wasm replay.

[observed] The first record slice probe failed LSR0107 on take and
as_mut_slice. The fixed test array now uses explicit slots with
invalid padding. The typed replay failed the Lean cutpoint check
in ks_gt_place. Factoring out input and geometry traversals
resolved it. The publish sweep refused 37 of 40 initially. Two
additional short output probes check for early writes, leaving
one equivalent change. The shared color sweep also refused 37 of
40. Reruns caught all three with a same-tag lookup and negative
contract checks. Native and Wasm report status 4 on all three
invalid calls. Pilot reports precondition violations. The first
combined run was interrupted while running calc.

## Timing plan for the gradient group

Measure ordered gradient parsing and canonical CSS through the Rust
interface. A batch contains a corner, repeating lengths, two layers,
none, and a refusal. Compare the five outputs and the byte total.
Use release Cargo and release K with 100 warmup batches and 3,000
timed batches. Rotate and reverse order across nine trials with a
second Rust invocation as a noise control. Report the paired median
time ratio and process high-water RSS. This includes ABI copying,
allocation and dispatch. No replacement decision follows.

[observed] The isolated group check on compiler 3214567e now runs
the original style and SVG suites without depending on the shared
ledger. Both builds passed 153 and 30 tests respectively. The
first slice matched 1,718 records, 82 tests and 50 seeded changes.
The rendering pass compared 3,264 records including 203 complete
sample sequences and 337 image spellings. No arithmetic tolerance
was needed. An early benchmark using wait4 after a Python fork
reported identical RSS for every invocation because it included
the Python parent. The replacement uses the system time tool.

[observed] The first layer transaction replay passed all 151 tests,
then the generated comparison aborted at gradients_candidate.inc
with “invalid K layer transaction”. The Rust binding accepted only
diagnostics 1 through 29. The header parser also returns 30 and 31
for invalid positions. The adapter now transports both.

[observed] The adapter range repair passed the full generated comparison.
The replay then failed the Wasm Lean gate in ks_gt_reader and its caller
with “Lean cutpoint check failed” (1,703 of 2,555 sites approved).
The provider loop can run at most three times for each trace record
of at least eight bytes plus one final step. Bounding it by trace
length plus one and separating the readback produced a certified Wasm
replay with 1,728 of 2,557 sites approved. Node passed all 152 tests.

## Reader and benchmark

[observed] The callback binding used to own a per-argument loop and
resize three vectors for up to twice the number of arguments. The
K reader now keeps the cursor, pending provider, delayed error and
staged count in a caller-lent frame. It reuses 66 slots, including
the maximum possible two-stop overflow. The external lookup for
each color is still observable in order, even after overflow.
The caller supplies scratch proportional to the layer byte length
for the two span lists and the token. On failure it drops all three
and discards the frame. The adapter returns only committed layers.

[observed] On the [nine paired trials](baseline.json) the medians
were 48.51 ms Rust, 48.24 ms Rust control and 106.14 ms through the
K overlay. The median of paired K/Rust ratios was 2.13. All three
peak process RSS values were 2,359,296 bytes. This coarse process
measure cannot isolate live heap or callback costs. Shared-machine
noise was substantial. There is no evidence for replacing shipping
Rust on performance grounds.

[observed] Providers came from the parent vendor snapshot, colors,
roles and shared/color.lsrk. No external helper was ported locally.
The whole joined style source passed the compiler check (107 landed
module paths, zero diagnostics). The parent check stopped before
that point in oracle/shared.py waiting() with
`KeyError: ('StyleValue', 'kernel/style/src/style/cells.rs')`.
The group check builds its own isolated overlay. It cannot certify
the full crate. The group still uses a flat join because it consumes
private provider functions and shared definitions together. No new
record declaration or duplicate provider is required.

[observed] The standalone build with RUST_TREE, LANE_ROOT and
EXACT3_BASE unset produced the same production K SHA-256 as the
benchmark (50674ea6f57854e040033ec1ec46694e1d27d1cedfd6e27b53a2698788c7dd25).
The image sweep initially accepted three mutations and the text
sweep one. A three-position request in a three-slot destination
and a short header with empty columns exposed the two real gaps.
The ten final sweeps rejected 392 of 400 edits. The eight equivalent
edits have [individual explanations](mutation-survivors.tsv).
The reader replay uses the same fixed image and mask records as the
component replay. It exercises provider retries by returning the
recorded aggregate answer to the third request. The integrated
example also takes early success paths through the actual providers.

[observed] After the reader change the overlay forwarded the whole
argument list through ks_gradient_step. The two suites again passed
153 and 30 tests and both the stock oracle and the integrated example
matched 3,264 records. The style tests reached 18 gradient bindings.
The dependent reached none of the gradient bindings, so this is
integration compatibility evidence only for that suite. The example
distinguished 22 skipped bindings. Standalone K uses the owner-sized
caller buffers in NOTES.md. The Rust shell provides their physical
backing and retains its own public Vec and String representations.

[observed] A negative row test tried taking a one-element window from
a two-record slice and reusing that source. It failed with LSR0107
for take and LSR1003 for conflicting loans. Separate fixed arrays
sufficed. An early attempt to isolate the reader tests included two
copies of ks_gt_record and ks_replay_gradients (LSR0102). Selecting
only the replay helpers before the original dispatcher resolved it.

## Shared gradient session

[observed] The lead's selected modules supply the ramp mixer. Selecting
the mix implementation twice in the flat source produced a duplicate
ColorEndpoint. The gradient provider now contributes the formatter
and its dependencies. The parent module selector generated one api.lsrk
for grammar_ops, gradient_ramp, paint, role_sheet and wide_values. Two
sibling import tests cover linked layer admission, grammar calls, role
text, wire text, the role sheet, lookup, resolution and interpolation.
The parent vendor CLI encountered the storage ledger mismatch in
oracle/groups.py before selecting sources. The focused run passes the
same source manifests directly to the production join and module selector.

[observed] The first Wasm probe rejected record array windows and a
zero-sized record array. The fixed replay specializes the sample cases
by stop count. Splitting preparation and output comparison resolved the
Wasm proof failure at ks_gt_session_2, _3 and _4. The genuine empty
slice also runs through the public Rust method. During the first live
harness edit a process loaded the old run.py and the new sweep.py and
failed with AttributeError for run.isolated. The rerun starts with
consistent imports.

[observed] The initial session sweep rejected 35 of 40 mutations. Four
survivors preserve the result for the reasons in mutation-survivors.tsv.
The fifth combined two independent refusal conditions. A new vector
isolates each of the three guards. Both possible changes of or to and
fail on that fixture. The original TSV retains the initial observation.

## Shared gradient placement

[observed] Passing an edited stop slice directly as a shared parameter
failed with LSR0105. The call now ends the edit before the immutable
loan for resolution. The caller retains the original registry for both
passes. The adapter does not rebuild a temporary Rust gradient during
averaging. The focused K replay checks short and exact capacities,
the two stop orderings and the interpolation and repeat fields of the
published descriptor. All 31 available placement mutations were refused
by the Wasm replay.

[observed] The reference and candidate agreed on one million inputs
to each of the six earlier grammar paths, linked image parsing and
the shared color parser. Of the latter two, the accepted counts were
99,024 and 147,090. Each entry checks the result or refusal directly.

[observed] The nine new ordered timing pairs in baseline.json measured
2.2785 times the Rust duration at the median. Both paths peaked at
2,359,296 bytes. The measurements were taken on a shared Linux x86-64
host with concurrent builds. They support retaining the Rust shipping
path. They do not predict frame latency or a different target.

## Archive verification after both source rows

[observed] The clean archive of 3e9fa0e20a passed 158 tests on native
O3, ASan/UBSan, Pilot and Node Wasm. Two sibling import cases passed on
the first three targets. Native and Wasm builds retained 834 runtime
checks each, with 2,022 sites approved by Lean on each target. Building
without a Rust tree produced the same K source hash as the replay and
benchmark. The original and integrated suites both passed 153 style and
30 SVG file tests. Style reached 25 distinct bindings. The dependent
linked the overlay without a direct gradient call. The fixed oracle
reached 30, and each individual skip and result replacement changed
the outcome. The 3,264 records matched for both implementations.

[observed] During the first session check I edited the replay helper
while it was in use. The process reported `AttributeError: module 'run'
has no attribute 'isolated'`. Restarting with consistent sources passed.
The clean archive verified the recorded sweeps for the ten unchanged
files and the two new files. Across 471 mutations, 458 failed initially,
one failed on recheck and 12 were equivalent. This Linux run provides
no macOS results. The parent ledger issue is recorded in NOTES.md.
