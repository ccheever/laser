# V2 through clang: a small shape gain and a large compiler residual

**Status:** Unproved measurement; the approximately 3% control criterion is not met reliably
**Author:** Codex, lane sc-v2clang
**Date:** 2026-10-27 UTC

[inferred] **V2's shape does not reveal a large hidden advantage under
clang.** Against the frozen program through the same translation, V2
executes **4.48% fewer core instructions** and uses **9.4% / 5.2% fewer
process cycles**. In the two source-control sessions, V2 is faster than the
control with non-overlapping ranges (2.845 vs 3.012 ms and 2.848 vs 3.035 ms).
The proved compiler's image executes **3.583×** clang-on-V2's instructions
and takes **2.91× / 2.87× its cycles**. The roughly 2.82× arm-(c) gap is
therefore predominantly a compiler gap. Here "compiler" bundles inlining
decisions, check policy and backend quality. These are local, unofficial
measurements. Sources: `raw/v2clang/results.json`, `final-{1,2}.jsonl`,
`cycles-{1,2}.jsonl`, and the basic-block counters.

[observed] **Studio A** ([record](../../bench/recorded/2026-10-27-studio-a-v2clang.md),
added by the orchestrator after this lane) gives the following, relative to
recorded arm (c):

| Image | Dev | Held-out |
|---|---:|---:|
| Route control (frozen IR → C → clang) | 1.033–1.035× | 1.041× |
| Clang-on-V2 | 0.974–0.982× | 0.987× |
| Clang-on-inlined-V2 | 0.914–0.920× | 0.921× |
| Proved V2 | 2.795–2.799× | 2.821× |

On Studio A, proved V2 takes **2.85–2.87×** clang-on-V2's time. V2 is
5.1–5.8% faster than the control, with non-overlapping ranges in all three
sessions.

[observed] **The control matters:** the final translation of the frozen
program is about **4.4–4.6% slower than arm (c)** in two additional, steadier
control sessions. This exceeds the requested approximately 3% tolerance.
The six-row sessions also contain substantial timing variation. The report
therefore retains a separate route/control factor instead of silently
attributing it to shape or compiler. Studio A must rerun the bundle before
an official two-factor elapsed-time split can be claimed.

## Route, fidelity, and scope

[observed] Governing context is [RESULT.md §1](../../RESULT.md#1-what-is-proved),
[LLP 0002.003 §§3.3–3.6](../../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary),
[LLP 0002.003.001 §§2–4](../../../../llp/0002.003.001-s4-search-record.research.md#2-where-the-full-shape-variant-stands),
[SHAPE.md](SHAPE.md), [PARITY.md](PARITY.md), and [V2PROMO.md](V2PROMO.md).
Foundation is empty. The brief and this lane's choices are [inferred]
(orchestrator/lane), not confirmed human decisions. The frozen specification,
all validator packages, existing proofs, deployed images, receipts and default
build definitions are unchanged. No Lean process, subagent, remote command,
staging operation or commit was used.

[inferred] **Route (b) was chosen:** translate the literal scalar IR to C,
then use arm (c)'s clang flags and common harness. There is no existing V2
`.lsr` variant in this checkout. Reconstructing high-level source for route
(a) would require validating another elaboration of V2's explicit guards,
scalar Options and cleaned predicate preparations. The available serialized
IR supplies a more direct pin of the measured shape. This is a fidelity
choice, not a claim that a Laser transcription is impossible. No V2 Laser
transcription was attempted. A separate native-emitter frozen-source
diagnostic is reported below.

[observed] The input is the archived
`sc-s4meas/showcase/lexer/arm-d/experiments/raw/shape-all-no-inline-range-base.ir.txt`,
copied read-only into this lane's raw bundle. Its SHA-256 is
`1d324bd2a502a2d562934965bbc7341d42c974e519059639246c1b278f28170e`, exactly
the serialization pinned by
[V2/QuoteChecks.lean](../../../../validator-s4shape/S4Shape/V2/QuoteChecks.lean).
That existing check identifies all 18 functions with
[V2/Program.lean](../../../../validator-s4shape/S4Shape/V2/Program.lean)'s
literal program. This lane checks the hash, without replaying Lean or issuing
any receipt. The unchanged frozen functions are restored from the archived
`ident-table` and `emit-flat` constructor serializations: the former has
unchanged emit/scanner/root; the latter has unchanged ident_end. The selection
is explicit in `make_frozen` and follows
[ShapeRewrite.lean](ShapeRewrite.lean)'s construction. Archive hashes and
hashes of every current frozen IR source are retained in `inputs.json`.

[observed] [v2clang_ir.py](v2clang_ir.py) reads these constructor terms with
a fail-closed parser. It emits all 18 functions, retaining structured
control, calls, scalar snapshots, widths, the original threshold bytes,
explicit guards and indexed bounds checks. It preserves the native emitter's
record/inout ABI, borrowed descriptors, and two 5,794-element scratch arrays.
Source views expose `n+64`, as the frozen IR requires. Machine-width unsigned
arithmetic represents bit-vector wrap; explicit range/overflow guards retain
the source policy. Checked add/subtract/multiply use clang's overflow
builtins, as the native runtime does. No guard is replaced with an optimizer
assumption. Facts and loop annotations remain logical obligations; accesses
are conservatively bounds-checked even when their IR check cites a fact.
There is no allocation or external library call on the counted core paths.
The generated C is unproved.

[observed] The four relevant local counts are:

| Program | emit | ident_end | scan_line | lex_spans |
|---|---:|---:|---:|---:|
| Frozen IR | 40 | 68 | 455 | 375 |
| Literal V2 | 12 | 5 | 88 | 80 |
| V2 with helper bodies inlined | 12 | 5 | 129 | 121 |

[observed] The optional inline construction ports SHAPE's `inlineFn` and
continuation-passing `returnsTo` to the parsed V2 program: clone emit,
ident_end and punct into scanner/root, rename locals, snapshot value
arguments and directly alias inout arguments. It adds no tables and applies
no further IR cleanup. Unused cloned declarations remain for clang to
discard. It was built and checked by 15:23:14Z and timed by 15:25:12Z,
inside the optional 30-minute budget. It is an unproved additional shape,
not the existing proved V2 shape.

## Frozen control and the calibration limit

[observed] Arm (c) is freshly built with `laser build --target native
--emitter c`, through the unchanged [arm-c/build.rs](../../arm-c/build.rs).
The GAP wrapper used for counting/cycles has **byte-identical object text**
to arm (c)'s ordinary O3 object; its core count reproduces GAP's exact
**64,016,356**. The ordinary arm-c executable also passed the input comparisons.
All C rows use:

```text
clang -std=c11 -O3 -ffp-contract=off -mcpu=native -g -w -fno-strict-aliasing -DLSR_COUNT_ALLOC
```

[observed] The first valid control used generic wide-intermediate overflow
predicates. It took **3.133 ms / 1.058× arm (c)** at M1. Matching the emitter's
typed overflow-builtin idiom reduced subsequent checkpoint ratios to
**1.034× / 1.039×**. These changes were applied uniformly to frozen and V2
and both were rechecked before timing. The final binaries were then measured
in the full-list sessions below. The wide-intermediate source, checked
bindings, objects and counter records remain in `wide-safety/`; checkpoint
timings remain in `control-1.jsonl`, `initial-{1,2}.jsonl` and
`typed-{1,2}.jsonl`.

[observed] A further diagnostic compiles an unchanged copy of the frozen
fragment's `lexer.lsr`, `scan.lsr` and `number.lsr` through Laser's own C
emitter, using arm (c)'s unused main scaffold and bridge, with the view
length corrected to `n+64`. It also passes all 343 inputs. This is
`frozen-laser`, not a new V2 source port. Two additional interleaved sessions
on the **final** binaries give:

| Row | Control session 1 ms [range] | /c | Control session 2 ms [range] | /c |
|---|---:|---:|---:|---:|
| arm-c | 2.878 [2.867–2.913] | 1.000× | 2.907 [2.881–2.991] | 1.000× |
| Frozen IR through this route | 3.012 [2.988–3.063] | 1.046× | 3.035 [2.995–3.070] | 1.044× |
| Frozen Laser through native C emitter | 3.275 [3.212–3.328] | 1.138× | 3.223 [3.182–3.280] | 1.109× |
| Literal V2 through this route | 2.845 [2.817–2.885] | 0.989× | 2.848 [2.831–2.936] | 0.979× |

[observed] Sources are `source-control-{1,2}.jsonl`, their logs, and
`gap-frozen-laser-dynamic.json`. The native frozen-source diagnostic executes
**81,433,242** core instructions. Unlike arm (c), it retains a standalone
ident_end, executing **12,805,414** instructions. The source comparison also
shows that arm (c) constructs a whole Token record in emit, whereas the
frozen fragment performs four field assignments, and adds entry assertions
and padded-view exposure. Thus arm (c) and the literal frozen fragment are
not identical compilation inputs even before V2's later reshaping.

[inferred] This helps explain why the requested calibration is substantive;
it does not establish that any one source difference causes the entire
4–5% residual. The mechanical route also differs from native C elaboration.
**The approximately 3% criterion remains unmet.** No further rewrite was
selected merely to force agreement with arm (c). The same-route frozen/V2
comparison is useful, but an exact two-way attribution against arm (c) would
hide a measured third factor.

## Two full-list timing sessions

[observed] These are **unofficial shared Studio B**, macOS 27.0.1 Arm64;
the lane brief identifies the machine as an Apple M5 Ultra. Tools are Rust
1.99.1, Apple clang 21.0.0, Node 26.11.1 and Python 3.9.6. A read-only CPU
brand sysctl was denied; no settings or privileges were changed. The
unchanged `bench/run.mjs` rotates nine rounds, 50 timed samples/process,
five warmups, calibrated batch one. Session two reverses the list. Cells
are medians of nine process medians, with min–max. Every ratio uses its own
session's arm-(c) median. All **108/108 rows** succeed and carry
`official:false`. One-minute load averages were **20.0–22.6 / 19.5–21.5**.
Sources: `final-{1,2}.jsonl`, logs, `environment.json`, `results.json`.

| Row | Session 1 ms [range] | /c | Session 2 ms [range] | /c |
|---|---:|---:|---:|---:|
| arm-c | 3.042 [2.930–3.309] | 1.000× | 3.250 [2.880–3.935] | 1.000× |
| Frozen route control | 3.133 [3.044–3.361] | 1.030× | 3.067 [3.026–4.023] | 0.944× |
| clang-on-V2 | 3.059 [2.871–3.351] | 1.006× | 2.881 [2.824–3.793] | 0.887× |
| clang-on-inlined-V2 | 2.766 [2.677–2.980] | 0.909× | 2.704 [2.680–3.558] | 0.832× |
| Proved V2 | 8.493 [8.281–9.191] | 2.792× | 8.286 [8.164–11.095] | 2.550× |
| arm-b | 1.577 [1.499–1.844] | 0.518× | 1.697 [1.495–2.068] | 0.522× |

[observed] Session two's clang denominator is conspicuously elevated. The
control even crosses from slower to faster than arm (c). Those rows are
retained rather than replaced with a favorable session. Within the same
route, frozen/V2 speedups are **1.024× / 1.065×**; the steadier diagnostic
pair gives **1.059× / 1.066×**. Inlining further speeds V2 by **1.106× /
1.066×** in the full-list sessions. No percentage-point distinction smaller
than the calibration/noise is sold as established performance.

[observed] Inputs were only the **310 dev files**, their accepted
concatenation, and **32 goldens**. Every final ordinary and instrumented
binary passed all **343 span comparisons before its first measurement**;
applicable wrappers also passed all 32 expected projections. `checked.json`
binds the final **15 executable versions**. The concatenation has
**1,451,061 bytes, 259,741 tokens, zero refusals**, SHA-256
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
Only dev inputs and that concatenation were copied from the warm corpus.
Held-out inputs were never opened or executed.

## Core instructions and IPC

[observed] GAP's original-instruction block weights are reused. The local
[v2clang_count.py](v2clang_count.py) extends GAP's byte jump-table widening
to clang's halfword tables, preserving one original load's weight. Probes
preserve scratch registers, NZCV, SP and the red zone; enlarged branch
trampolines and probes are excluded. Counter binaries are never benchmarked.
Every counter binary passes the same input suite. All counted core paths
execute zero external library calls.

[observed] A separate GAP wrapper for the existing V2 words supplies its
counter/cycle boundary. Its complete **33,296-byte** assembled round trip
and linked core match the deployed pin
`f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf`.
Its count reproduces V2PROMO's **216,101,350** exactly. This wrapper is
measurement glue with no new receipt; the timed `proved-v2` row is the
existing deployed harness, copied from the warm s4 gate bundle.
Sources: `v2-core-{roundtrip,linked}.json`, `v2-frames.json`,
`gap-*-{blocks.json,counts.txt,dynamic.json}`.

[observed] Separate process-accounting sessions rotate nine rounds around
50 warmed calls, using unchanged `gap_usage.c` / `proc_pid_rusage`.
All **90/90 rows** succeed. Process instruction counts exceed the software
core counts by **0.0066–0.0277%**. IPC is software core instructions divided
by median process cycles/call: an estimate with small driver/kernel
overhead, not per-PC hardware attribution. Arm (b) has no software core
counter or GAP cycle entry in this lane.

| Core | Instructions | Instructions/byte | Session 1 M cycles / IPC | Session 2 M cycles / IPC |
|---|---:|---:|---:|---:|
| arm-c | 64,016,356 | 44.1169 | 12.573 / 5.091 | 12.589 / 5.085 |
| Frozen route control | 63,149,988 | 43.5199 | 13.445 / 4.697 | 13.048 / 4.840 |
| clang-on-V2 | 60,320,123 | 41.5697 | 12.185 / 4.950 | 12.366 / 4.878 |
| clang-on-inlined-V2 | 54,039,103 | 37.2411 | 11.912 / 4.537 | 11.602 / 4.658 |
| Proved V2 core | 216,101,350 | 148.9264 | 35.459 / 6.094 | 35.539 / 6.081 |
| arm-b | unavailable | — | — | — |

[observed] V2 removes **2,829,865 / 4.48%** of the frozen route's
instructions; inlining removes another **6,281,020 / 10.41%** of V2's.
The proved compiler executes **3.583×** clang-on-V2's instructions, despite
higher aggregate IPC. That supports counted work as the large compiler
residual. These counters do not allocate causal cycle shares to caches,
branches, memory or individual source changes.

## Splitting the 2.82× and setting the parity bar

[observed] Let **C** be arm (c), **F** the frozen route control, **V**
clang-on-V2 and **D** proved V2. The explicit accounting is:

```text
D/C = (D/V) × (V/F) × (F/C)
       compiler  shape   route/control
```

[observed] The measured factors multiply exactly before rounding:

| Measurement | Compiler D/V | Shape V/F | Route F/C | Total D/C |
|---|---:|---:|---:|---:|
| Elapsed, session 1 | 2.776× | 0.976× | 1.030× | 2.792× |
| Elapsed, session 2 | 2.876× | 0.939× | 0.944× | 2.550× |
| Process cycles, session 1 | 2.910× | 0.906× | 1.069× | 2.820× |
| Process cycles, session 2 | 2.874× | 0.948× | 1.036× | 2.823× |

[inferred] **This accounting is an identity, not a causal split.**
`D/C = (D/V) × (V/F) × (F/C)` holds for any four positive numbers. The
labels name what each ratio compares, not a measured cause:

- **D/V** bundles everything that differs between the proved recipe image
  and clang on the same program. That includes clang inlining `scan_line`
  and `ident_end` (which stay calls in the proved image), check policy
  (clang keeps 329 `lsr_trap` and 161 `lsr_index` sites that the proved
  lowering erases, so this ratio is if anything a lower bound on backend
  quality), and backend quality proper.
- **V/F** is the shape change measured within this translation.
- **F/C** is the translation's own residual against Laser's emitter. Its
  causes include whole-Token construction versus field stores, entry
  assertions and the padded view.

Elapsed session 2 has no stable route term, because its arm (c) median moved
under load. The defensible local claims are these:

- Clang-on-V2 is about arm (c) on instructions and cycles.
- The proved image executes 3.583× clang-on-V2's instructions and 2.87–2.91×
  its cycles.

There is no exact causal split of Studio A's elapsed 2.82× (orchestrator
correction after review; the earlier text presented
2.82 ≈ 2.91 × 0.906 × 1.069 as the split).

[inferred] **Arm (c) remains a useful approximate performance bar for the
existing V2**, given the absence of a large clang-on-V2 gain. It is not an
exact comparison of equal shapes. The exact like-for-like target for the
existing proved V2 is this checked **clang-on-V2** core, followed by a
cleaner control or an explicitly retained route factor. On the steadier
control sessions it is **0.979–0.989× arm (c)** in elapsed time; process
cycles give **0.969–0.982×**. That suggests a target close to arm (c), not
a radically faster missing denominator. Those percent-level estimates
remain conditional on the calibration limitation and a Studio A rerun.

[inferred] If a future proved image adopts the **inlined** V2 shape, its
like-for-like bar becomes clang-on-inlined-V2. Here its cycle target is
**0.922–0.947× arm (c)**, and its full-list elapsed ratios are the noisier
**0.832–0.909×**. Shape changes should therefore continue to carry their
own clang comparator; the present experiment does not make arm (c) a
universal denominator for every future reshaping.

## Reproduction, handoff and verification

[observed] New maintained files are this report,
[v2clang.py](v2clang.py), [v2clang_ir.py](v2clang_ir.py), and
[v2clang_count.py](v2clang_count.py). All generated sources, IR snapshots,
assemblies, objects, binaries, logs, environment metadata, checked bindings
and results are in ignored `raw/v2clang/`. That directory has eight ordinary
binaries in `binaries.json` / `SHA256SUMS`, with one timing command per row:
the six main rows, the native frozen-source diagnostic, and the exact-word
V2 GAP wrapper. The six instrumented binaries are also retained.

[observed] After transferring the bundle and the pinned dev inputs to
quiet Studio A, run from the repository root:

```sh
sh showcase/lexer/arm-d/experiments/raw/v2clang/rerun-interleaved.sh
```

[observed] This checks the eight hashes and runs two full-list sessions,
reversing the list for session two, without `--unofficial`. `rerun.sh` runs
the individual row commands. Local sessions always use `--unofficial`.
No remote run has been made by this lane. `run.mjs` truncates its `--out`
file, so both generated scripts check that each output does not exist and
refuse to run otherwise (orchestrator fix after review). The official
Studio A run used the orchestrator's own script instead
([record](../../bench/recorded/2026-10-27-studio-a-v2clang.md)).

[observed] Construction commands, from the repository root, are below.
`init` takes read-only warm paths; their exact values and input hashes are
in `inputs.json`. Copy the existing `lite/v2-recipe.json` frame metadata
into `raw/v2clang/v2-frames.json` before `build v2-core` (it supplies labels,
not instruction words). The original start stamp preceded all work.

```sh
export PYTHONDONTWRITEBYTECODE=1
export RUSTFLAGS='-C target-cpu=native'
cargo build --release --manifest-path showcase/lexer/arm-c/Cargo.toml
E=showcase/lexer/arm-d/experiments
python3 $E/v2clang.py init --archive ARCHIVE --corpus CORPUS --controls S4_GATE_BINS
python3 $E/v2clang.py build arm-c control v2 v2-inline v2-core
python3 $E/v2clang.py native-frozen
python3 $E/v2clang.py verify arm-c-original arm-c arm-c-count control control-count v2 v2-count v2-inline v2-inline-count proved-v2 v2-core v2-core-count frozen-laser frozen-laser-count
python3 $E/v2clang.py count arm-c control v2 v2-inline v2-core frozen-laser
python3 $E/v2clang.py bench --label final --session 1
python3 $E/v2clang.py bench --label final --session 2
python3 $E/v2clang.py cycles arm-c control v2 v2-inline v2-core --session 1
python3 $E/v2clang.py cycles arm-c control v2 v2-inline v2-core --session 2
python3 $E/v2clang.py bench arm-c control frozen-laser v2 --label source-control --session 1
python3 $E/v2clang.py bench arm-c control frozen-laser v2 --label source-control --session 2
python3 $E/v2clang.py summary
python3 $E/v2clang.py manifest arm-c control v2 v2-inline proved-v2 arm-b frozen-laser v2-core
shasum -a 256 -c $E/raw/v2clang/SHA256SUMS
sh -n $E/raw/v2clang/rerun.sh
sh -n $E/raw/v2clang/rerun-interleaved.sh
npm run check
```

[observed] Actual initial validation failures were retained: the first
bridge exposed `n` rather than the required `n+64` and failed the entry
assertion; the next version passed dev but failed two number goldens because
C parsed the signed minimum bound as an unsigned literal. Explicit signed
bound construction fixes the latter. The first correct full-program counter
construction then rejected a halfword jump table unsupported by GAP's byte
matcher; the local counter extension fixed it. No failing binary was timed.
The corrected versions passed before any benchmark. Failed source/logs
remain in `failed-initial/`, `failed-padding/`, and the debug products.

[inferred] Choices beyond the brief were the direct serialization parser,
preserving record ABI while translating scalar locals, conservative indexed
rechecks, typed overflow helpers after calibration, the halfword-table probe
extension, separate cycle sessions, an exact-word V2 GAP wrapper, and the
native frozen-source diagnostic. No proof work or compiler change was
started. Open items are **Studio A timing**, **the unmet calibration
tolerance**, and therefore **a precise official two-way split**. All requested
local binaries, comparisons, timings, counts, IPC estimates, optional inline
measurement and handoff commands are present.

| Command / family actually run | Result |
|---|---|
| `cargo build --release --manifest-path showcase/lexer/arm-c/Cargo.toml` with native CPU Rust flags | Pass; unchanged native emitter produces ordinary O0/O3 objects. |
| `v2clang.py init`; `build arm-c control v2 v2-inline v2-core`; `native-frozen` | Six final ordinary/counter pairs build. GAP accounting shim passes `-Wall -Wextra -Werror`. Initial failed constructions are described above. |
| `v2clang.py verify ...`, grouped after every build | **15 final executable versions × 343 inputs = 5,145** binary/input cases; zero span differences or execution failures. All **13 applicable wrappers × 32 expected golden projections** pass. No version is measured before passing. |
| `v2clang.py count arm-c control v2 v2-inline v2-core frozen-laser` | Six counts reconcile to per-function sums; no executed external core calls. Arm (c) and proved V2 reproduce the existing exact counts. |
| `v2clang.py bench ... --label final --session 1/2` | **108/108** final six-row timing invocations pass bindings, batch and output-count checks. Earlier control/initial/typed sessions also completed; their results are kept separately. |
| `v2clang.py bench arm-c control frozen-laser v2 --label source-control --session 1/2` | **72/72** diagnostic timing invocations pass; control discrepancy remains 4.4–4.6%. |
| `v2clang.py cycles arm-c control v2 v2-inline v2-core --session 1/2` | **90/90** accounting invocations pass executable bindings and output counts. |
| `v2clang.py summary` | Final timings, six software counts, both cycle sessions and all multiplicative factors reconcile. |
| Ordinary arm-(c) object comparison; V2 assembly round trip and complete linked-extent comparison | Pass: C object's `__text` equals the ordinary arm-(c) object; full V2 core equals all 33,296 deployed bytes. |
| `v2clang.py manifest ...`; `shasum -a 256 -c .../SHA256SUMS`; `sh -n` on both rerun scripts | **8/8** ordinary binary hashes match; both shell scripts parse. |
| `python3 showcase/lexer/arm-d/experiments/raw/v2clang/source-checks.py` | Three Python sources parse; all four maintained files pass line caps, whitespace, final-newline, local-link and LLP-anchor checks. All **15** checked executable hashes still match. All **3/3** generated C sources reproduce byte-for-byte from the pinned IR inputs and final producer. |
| `git diff --check`; `git diff --exit-code --` protected paths | Pass; all tracked files unchanged, including frozen IR, validator packages, default builds and deployed images. `git status --short` shows only this lane's four new untracked files. |
| `uname -a`; `sw_vers`; tool `--version` probes | Pass. The additional `sysctl -n machdep.cpu.brand_string` read is denied, as noted above. |
| `npm run check` | Pass in **6.64 s**: **22/22** caps regressions, seven budget categories, issue formatting, **129 LLP documents / 4,777 references / 7,211 files**, zero errors or unchecked references. |

[observed] The repository gate sees tracked files only. The lane's
no-staging rule keeps these four new files untracked; the separate source
checks cover them now. The orchestrator must rerun the gate after adding
them. No commit or index operation was performed.

[observed] UTC milestones were recorded with `date -u`, retained in
`raw/v2clang/milestones.txt`:

| Event | UTC, 2026-10-27 |
|---|---|
| Start; hard stop is 18:13:19Z | **15:13:19** |
| M1: route chosen; first valid control built, checked and timed; calibration failure recorded | **15:20:49** |
| M2: clang-on-V2 checked and timed in both initial sessions | **15:21:52** |
| Typed-overflow final route rechecked | **15:22:41** |
| Optional inline ordinary/counter pair checked | **15:23:14** |
| Final full-list sessions complete | **15:25:12** |
| Separate cycle sessions complete | **15:25:34** |
| Native frozen-source diagnostic checked | **15:29:31** |
| M3: report written and `npm run check` passed | **15:37:22** |
| End, after final source/hash/reconciliation checks | **15:37:46** |

[observed] Elapsed wall time is **24 minutes 27 seconds**, before the
three-hour hard stop. The final source/hash/reconciliation checks pass;
the remaining calibration and Studio A limitations above are unchanged.
