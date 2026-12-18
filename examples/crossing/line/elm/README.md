# Elm line index

**Locked entry** — `native/lib.a` built from `elm.lsrk` and `space.lsrk`.
Include `native/elm.h` with `native/laser_rt.h`. Two callable symbols,
`elm_fit` and `elm_hit`. No prior exposure to this problem before the
brief. Independent local Darwin Arm64 development exercise, ac21e0854.
No Rust or handwritten Arm64 comparison was available to this author.

## Run

Run from the elm directory. Output directories for laser builds must
be fresh. The scripts set the required absolute paths and LLVM tools.

```sh
./build.sh rebuilt
./test.sh rebuilt
./build.sh replay --require-linked-entries rebuilt/bench
cmp rebuilt/lib.a replay/lib.a
./compare.sh rebuilt-portable
./controls.sh fresh-controls
python3 measure.py fresh-measurement
```

The last two commands use the supplied native and portable benchmarks.
For a fresh directory with just sources and scripts, run `./build.sh`,
`./test.sh` and `./compare.sh` first to create those defaults. The C
files are drivers only. `measure.py` reuses an existing paired CSV when
present. For another linked client use `./build.sh NEW_DIR
--require-linked-entries IMAGE`. Check the final image separately after
any relink.

## Meaning and cost

Each committed word is an inclusive end. A shorter prefix remains valid
without repair. Fit loads the prior end once and lends only the writable
tail to append. It scans two groups of four before issuing any store.
Nonnegative advances imply all eight fit exactly when the eighth fits.
At most nine u32 terms including the previous width contribute to any
u64 sum, so even the explicit modular additions are exact here. A failed
group restarts at its first glyph, with at most seven extra lookahead
words. The scalar loop handles both that case and the final partial group.
No write occurs for a rejected advance. If the old width exceeds the
limit, even zero is rejected. Binary search finds the first strictly
greater end, including the cases of repeated ends and zero. The last
word check handles past-end queries. The explicit mid guard is redundant
mathematically but supplies the checker with a storage bound.

Time is linear in inspected advances and logarithmic in committed glyphs
for a hit. The line costs four caller bytes per slot. No scratch array,
heap, library call, extra persistent state or cleanup. The archive has
1,248 bytes, with 328 bytes for fit and 132 for hit. The only stack
adjustment saves x19 and x20 in fit (16 bytes). Hit uses no stack.
`evidence/release.log` records a 2.67 s build and 706,576,384 bytes
maximum resident set from Darwin time on a warm development machine.
These include compiler and proof work. See `evidence/archive.s` and
`evidence/symbols` for the actual object.

## What is checked

* The compiler checked 52/52 portable sites and emitted zero ordinary
  checks. `available` supplies storage bounds at the append call.
  `advance` returns exactly the requested step within n, preserving both
  loop invariants. Removing the destination clause loses one approval.
  Removing the progress clauses defeats the append postcondition. See
  `evidence/negative.log`, `native/elm.portable.json` and
  `native/elm.selection.json`. The append count and upper bound are
  separately certified. No proof of array contents, maximality, successful
  termination or binary-search semantics is claimed.
* The ordinary build selects scan and its remapped instance finish.
  Their shared running width travels through x9. Each block uses six specific
  64-bit additions. The K body remains the executable portable model.
  Two checked four-word blocks avoid the six-input limit. The build
  requires both sequences in order in a fit loop of at most 31 instructions
  and call-free object entries. `check.py` also checks exact words and
  proof coverage. A limit of 30 was rejected. The object has the two
  sequences at fit byte offsets 100 and 128. Compiler-controlled loads,
  stores, checks and instruction placement outside the blocks remain.
* `verified/selection.json` records matching linked entry bytes in
  `native/bench`. The replay archive compared byte-identically.
  Replaying against `portable/bench` failed at byte 8. These checks do
  not establish dataflow, dynamic binding, runtime execution, full caller
  equivalence or the correctness of C lowering. The caller must uphold
  initialization, shape of the backing allocations, alignment, disjointness
  and prior line construction. The two compiler verification flags for
  whole caller and whole link remain false.

## Trials

Both archives passed 189,360 fit and 1,153,690 hit calls, including
random rollback histories, arithmetic extremes, null empties, guarded
pages, primary lengths, exact ties, invalid shapes and maximum capacity.
The sanitizer run instruments the test driver only. See
`evidence/{test,portable,san}.log`.

Median ns per operation group from `evidence/summary.csv`. Each cell
gives integrated, two fits alone and isolated second fit.

| Total | Full | Late | Early |
|---|---|---|---|
| 17 | 22.52 / 6.55 / 3.42 | 21.13 / 6.02 / 2.90 | 17.32 / 5.76 / 2.47 |
| 257 | 83.65 / 41.84 / 26.14 | 81.33 / 40.45 / 25.81 | 49.90 / 16.16 / 2.50 |
| 4096 | 670.47 / 555.90 / 367.34 | 640.94 / 560.42 / 377.70 | 268.23 / 193.62 / 2.55 |

See `timing.md` for the initial screen. Each of 24 paired rounds used
the same 32 cases per workload on warm buffers with varied offsets,
limits and probes. The integrated path includes both fits and eight
hits. Relative to `--portable-blocks` on this source, the median of
paired relative changes in geometric mean time across the nine integrated
workloads was −20.28% (95% bootstrap interval −20.48% to −19.56%).
Same-binary repeat +0.42% [−0.91%, +1.07%]. Full figures including
misses are in `evidence/paired.csv` and `evidence/aggregate.log`.
The 17 early integrated interval crosses zero. Isolated 257 early
extension regressed 2.81% [1.94%, 3.38%]. Within-machine tuning
and repeated data limit inference. No external parity claim.

## Abandoned work

The development directory retains exploratory K, diagnostics, measurements
and scripts. Historical scripts there assumed the original scratch paths.
Only the root scripts rebuild the locked submission.

* `attempts/tail.log` lost mutability. A named tail_mut and reading
  capacity before borrowing resolved this and `attempts/alias.log`.
  `attempts/returned.log` missed a two-field result fact. Returning a
  scalar count and editing a local width record works.
* `proofs/publish.log` shows a stronger client could not reuse
  count >= used after an editing call. The smallest missing capability
  is transferring facts about scalar results and unchanged scalar inputs
  across such calls. See result_hint in witness_ctrl.rs. The final
  design reuses pure storage and progress facts and proves the count in
  the helper itself. It never needs a later index computed from that count.
* `variants/machine88/build` refuses nine inputs. The four-word body
  used twice initially needed register copies. A second register map
  leaves the first four outputs live. The step-only block and scalar,
  serial, paired, wider and alternative search versions remain diagnostic
  controls. Twelve and sixteen lanes lost portable contract approvals.
* `machines/checks` records that the loop constraint needs an import
  graph and `machines/graph/only.log` that asm-for needs a direct chain.
  Moving the min helper across modules lost one proof and added a symbol.
  A separate Copy record module preserves both. The graph verification
  command rejected native alternatives (`attempts/graphverify.log`).
  The actual graph build performs Lean replay and reports its masks.
