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
