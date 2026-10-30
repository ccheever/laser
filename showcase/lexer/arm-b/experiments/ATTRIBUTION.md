# Where arm (b)'s speed comes from

**Status:** Measurement only; no proofs or production changes

**Author:** Codex, lane sc-armb-attr, working alone

**Date:** 2026-10-30 UTC

[observed] **About half the 1.90–1.94× gap is direct NEON scanning;
about a quarter is scalar scan/control shape and fusion; about a quarter
is source/compiler effects.** Epochs/deferred indentation contribute only
2–3% of the gap in the symmetric attribution. The output record layout is
already identical. A signed −5% unassigned remainder closes the accounting:
the port with all additions is slightly faster than ordinary b.

[observed] The frozen algorithm in scalar Rust takes **2.387 / 2.397 ms**,
versus c's **2.687 / 2.743 ms** and b's **1.411 / 1.412 ms**. Direct scalar
scans lower the port to **2.149 / 2.153 ms**; substituting NEON lowers it
to **1.451 / 1.472 ms** without changing its frozen indentation algorithm.
The port with all additions reaches **1.345 / 1.349 ms**. All variants
passed dev span equality before timing, and all passed the single final
held-out check after choices were frozen.

[inferred] **Direct block scans are a promising direction; a vector mask
prepass is not interchangeable with them.** No isolated measured feature
yet demonstrates that the current proved image can reach 1.5× b. The
plausible program is direct-scan vector lowering plus enough scalar S4
work to keep its remaining lowering overhead below about 14% of the C
direct-scan control; price **40–100 additional lane-hours**, uncertain.


## Boundary and construction

[observed] Prior evidence: [S0 profile](../../PROFILE.md),
[arm (b)'s ablations](../NOTES.md), the earlier
[vector experiment](../../arm-d/experiments/VECTOR.md), and
[current proved results](../../RESULT.md). Governing context is
[LLP 0002.003 §3.6](../../../../llp/0002.003-validated-native-backend.rfc.md#36-benchmark-discipline)
and [§11.8 decision 8](../../../../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route).
The foundation directory is empty; these RFCs are Draft. The
[span contract](../../CONTRACT.md) and running shared harness supply the
experimental boundary. No frozen source, compiler, validator, proof, or
ordinary arm (b) file was edited. No network, remote command, agent,
repository clone, stash, commit, or `lake` was used.

[observed] [frozen.rs](frozen.rs) is a scalar Rust transcription of
`arm-c/laser/{lexer,scan}.lsr`: per-line indentation snapshots, eager
updates, per-level attribute clearing, bounded scalar scans, full-record
template frames, first/second token bookkeeping, identical recovery and
stores. It shares the contract's integer `number_overflows` helper,
which Laser's `number.lsr` also ports. Raw pointer reads avoid introducing
additional Rust slice checks beyond the algorithm's explicit limits.
There are two 5,794-entry local state arrays, matching the C bridge's
storage scheme. This is an unproved transcription, not a port of proved
machine code or a new source binding.

[observed] [attribution.py](attribution.py) builds separate crates under
ignored `raw/`, copying arm (b)'s source and applying occurrence-checked
transformations. All builds are offline. The normal manifest, feature
defaults and entry are unchanged. Port variants enable their own generated
crate features. `port-vector` calls arm (b)'s identifier, quote and LF
scanners; combining it with `scalar` gives the **same direct scanners
without NEON**. Ordinary identifier scans in that experiment start at the
first byte; fusion skips the already-classified first byte. Digits, spaces,
trimming, vendor handling and template parsing otherwise retain the port's
scalar paths.

[observed] Feature/variant meanings:

- `b-scalar`: default b with its existing `scalar` feature; all three
  relevant scans are scalar, including LF.
- `b-no-fused`, `b-no-prefix`, `b-no-paired`: remove one default choice.
  Removing the prefix preserves scalar space/digit scans; simply disabling
  `prefix-1` would also vectorize those scans and confound the comparison.
- `b-no-shape`: no identifier/punctuation fusion, zero scalar identifier
  prefix, one LF load per vector iteration. Scalar variants have no active
  prefix/pair distinction.
- `*-snapshot`: retain b's scanner and 8-byte levels, but snapshot the
  initialized stack each content line, eagerly commit indentation, restore
  it on refusal, and clear every active attribute flag. Both epochs and
  deferred commits are removed; this is not `no-state`.
- `b-wide-store`: existing explicit NEON record store. `b-fields` forces
  four volatile u32 stores. `b-memory-last` reads the preceding record for
  bracket-reset newline construction instead of using the cached record.
  All retain the same 16-byte output and every token/refusal store.
- `rust-frozen`: the scalar frozen-algorithm port. `rust-direct-scalar`
  changes only to the direct padded scalar scanners. `rust-vector` uses
  their NEON counterparts. `fused` adds the hot identifier branch and
  following `= : , (` fusion; `state` adds deferred commits/epochs.
  `rust-all` additionally enables b's one-byte prefix and paired LF scan.

[observed] [c_variants.py](c_variants.py) and
[direct_scan.h](direct_scan.h) patch **raw copies** of the emitted C.
`c-vector` changes only `ident_end`, ordinary quoted-string scanning and
the root LF loop, retaining the rest of arm (c), its state snapshots,
template scratch and stores. Three rows change one scan apiece.
`c-direct-scalar` uses corresponding padded scalar scans. The clang flags
are unchanged. These are direct scans at the current cursor: no whole-input
classification, mask array, cache, allocation, or untimed preparation.

## Timing and equality

[observed] The final pair is `raw/session-{4,5}.jsonl` (A and B below).
Both use the unchanged `bench/run.mjs`, 11 rotating rounds, 101 timed
calls/process, 15 warmups, batch 1, and `--unofficial`. B reverses A's
initial arm list. Every round includes ordinary b and freshly built c.
Each table cell is the median of 11 process medians, with their min–max;
ratios divide by the **same session's** anchor median. Earlier sessions
1–3 are exploratory and excluded from the final attribution.

[observed] Only `dev-accepted.cat` was timed: 1,451,061 bytes,
259,741 tokens, zero refusals, complete consumption in all 748 final rows;
SHA-256 `eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
All 34 arms first passed `same-spans.mjs` on the 310 dev files and the
accepted concatenation: **0 differing files, 0 execution failures** in
both invocations. Binary hashes in `raw/equality.json` are rechecked before
timing. Source/build hashes, generated crates, C translation units,
binaries, logs and analysis remain under ignored `raw/`.

[observed] Studio B, Apple M5 Ultra as identified by the lane brief;
macOS Arm64 (`Darwin 27.0.0`). rustc 1.99.1, Apple clang 21.0.0,
Node 26.11.1, Python 3.9.6. Session A ran
**15:58:04–15:59:31 UTC**, one-minute load **1.65–1.97**; B ran
**15:59:31–16:00:59 UTC**, load **1.69–2.19**. These are shared-machine,
unofficial measurements, not replacements for Studio A's recorded results.
No builds or tests ran concurrently with the final timings.


| Variant | A ms [min–max] | /b | /c | B ms [min–max] | /b | /c |
|---|---:|---:|---:|---:|---:|---:|
| `b` | 1.411 [1.395–1.439] | 1.000 | 0.525 | 1.412 [1.394–1.480] | 1.000 | 0.515 |
| `c` | 2.687 [2.671–2.809] | 1.904 | 1.000 | 2.743 [2.683–2.807] | 1.943 | 1.000 |
| `b-scalar` | 2.060 [2.036–2.078] | 1.460 | 0.767 | 2.074 [2.042–2.107] | 1.469 | 0.756 |
| `b-no-fused` | 1.440 [1.430–1.467] | 1.021 | 0.536 | 1.447 [1.434–1.476] | 1.025 | 0.528 |
| `b-no-prefix` | 1.411 [1.404–1.448] | 1.000 | 0.525 | 1.425 [1.396–1.442] | 1.009 | 0.520 |
| `b-no-paired` | 1.423 [1.407–1.445] | 1.008 | 0.529 | 1.438 [1.417–1.481] | 1.018 | 0.524 |
| `b-no-shape` | 1.427 [1.409–1.458] | 1.012 | 0.531 | 1.445 [1.427–1.459] | 1.024 | 0.527 |
| `b-no-shape-snapshot` | 1.451 [1.426–1.520] | 1.029 | 0.540 | 1.448 [1.426–1.506] | 1.026 | 0.528 |
| `b-scalar-no-fused` | 2.200 [2.182–2.273] | 1.559 | 0.819 | 2.219 [2.178–2.246] | 1.572 | 0.809 |
| `b-snapshot` | 1.425 [1.399–1.489] | 1.010 | 0.530 | 1.408 [1.401–1.443] | 0.998 | 0.513 |
| `b-scalar-snapshot` | 2.162 [2.144–2.224] | 1.533 | 0.805 | 2.171 [2.149–2.205] | 1.538 | 0.792 |
| `b-no-fused-snapshot` | 1.436 [1.431–1.526] | 1.018 | 0.534 | 1.454 [1.429–1.535] | 1.030 | 0.530 |
| `b-scalar-no-fused-snapshot` | 2.234 [2.226–2.292] | 1.584 | 0.832 | 2.238 [2.219–2.291] | 1.585 | 0.816 |
| `b-wide-store` | 1.412 [1.398–1.441] | 1.001 | 0.526 | 1.430 [1.393–1.447] | 1.013 | 0.521 |
| `b-fields` | 1.414 [1.389–1.428] | 1.002 | 0.526 | 1.391 [1.382–1.482] | 0.986 | 0.507 |
| `b-memory-last` | 1.400 [1.378–1.429] | 0.992 | 0.521 | 1.392 [1.380–1.486] | 0.986 | 0.507 |
| `rust-frozen` | 2.387 [2.355–2.469] | 1.692 | 0.888 | 2.397 [2.349–2.499] | 1.698 | 0.874 |
| `rust-direct-scalar` | 2.149 [2.129–2.242] | 1.523 | 0.800 | 2.153 [2.131–2.209] | 1.525 | 0.785 |
| `rust-direct-scalar-fused` | 2.070 [2.050–2.097] | 1.467 | 0.770 | 2.068 [2.052–2.139] | 1.465 | 0.754 |
| `rust-direct-scalar-state` | 2.090 [2.082–2.119] | 1.481 | 0.778 | 2.103 [2.084–2.150] | 1.490 | 0.767 |
| `rust-direct-scalar-state-fused` | 1.980 [1.959–2.001] | 1.403 | 0.737 | 1.988 [1.968–2.028] | 1.408 | 0.725 |
| `rust-vector` | 1.451 [1.436–1.483] | 1.029 | 0.540 | 1.472 [1.439–1.518] | 1.043 | 0.537 |
| `rust-fused` | 2.242 [2.217–2.271] | 1.589 | 0.834 | 2.252 [2.219–2.315] | 1.595 | 0.821 |
| `rust-vector-fused` | 1.367 [1.348–1.408] | 0.969 | 0.509 | 1.372 [1.342–1.450] | 0.972 | 0.500 |
| `rust-state` | 2.249 [2.230–2.290] | 1.594 | 0.837 | 2.262 [2.241–2.394] | 1.602 | 0.825 |
| `rust-state-vector` | 1.449 [1.439–1.501] | 1.027 | 0.539 | 1.470 [1.435–1.558] | 1.041 | 0.536 |
| `rust-state-fused` | 2.176 [2.161–2.207] | 1.542 | 0.810 | 2.204 [2.155–2.275] | 1.561 | 0.804 |
| `rust-state-vector-fused` | 1.362 [1.335–1.427] | 0.965 | 0.507 | 1.376 [1.328–1.393] | 0.975 | 0.502 |
| `rust-all` | 1.345 [1.327–1.401] | 0.953 | 0.501 | 1.349 [1.323–1.417] | 0.955 | 0.492 |
| `c-direct-scalar` | 2.596 [2.565–2.644] | 1.840 | 0.966 | 2.600 [2.569–2.741] | 1.841 | 0.948 |
| `c-vector` | 1.859 [1.827–1.892] | 1.317 | 0.692 | 1.858 [1.845–1.905] | 1.316 | 0.677 |
| `c-vector-ident` | 2.458 [2.429–2.558] | 1.742 | 0.915 | 2.490 [2.439–2.581] | 1.764 | 0.908 |
| `c-vector-line` | 2.362 [2.322–2.391] | 1.674 | 0.879 | 2.366 [2.321–2.434] | 1.676 | 0.863 |
| `c-vector-quote` | 2.562 [2.547–2.645] | 1.816 | 0.953 | 2.601 [2.554–2.752] | 1.842 | 0.948 |

## Attribution, interactions and uncertainty

[inferred] These are elapsed-time counterfactuals, not instruction samples
or physical cost shares. Use milliseconds for additive attribution: an
overall time ratio cannot be split into percentages by multiplying
independently measured speedups. The additive gap is `c − b`.

[observed] The direct-scanner Rust ladder forms a complete 2×2×2 factorial
of NEON versus scalar direct scans (V), fusion (F), and epochs/deferred
commits (S). [analyze.py](analyze.py) averages each factor's marginal saving
over all six addition orders (Shapley allocation). Separate steps account
for `rust-frozen → rust-direct-scalar`, final prefix/pair choices, and the
remaining `rust-all → b` endpoint difference. The components sum exactly
to `c − b`. A second complete factorial walks **back from b** with
scalar scans, no shape choices, and snapshots, checking that conclusions
are not peculiar to the port.

[observed] Components and paired-round bootstrap intervals (ms):

| Source/step | A ms [95% interval] | A gap share | B ms [95% interval] | B gap share |
|---|---:|---:|---:|---:|
| 1. NEON, same direct scans | 0.662 [0.642, 0.668] | 51.9% | 0.652 [0.643, 0.674] | 49.0% |
| 2. Fusion | 0.088 [0.075, 0.105] | 6.9% | 0.096 [0.081, 0.109] | 7.2% |
| 2. Padded scalar scan/control | 0.238 [0.210, 0.252] | 18.7% | 0.244 [0.214, 0.257] | 18.4% |
| 2. Prefix + paired LF, final step | 0.017 [-0.037, 0.046] | 1.3% | 0.027 [-0.011, 0.035] | 2.0% |
| 3. Epochs + deferred commits | 0.037 [0.020, 0.050] | 2.9% | 0.029 [0.020, 0.043] | 2.2% |
| 4. Output representation (fixed) | 0.000 [0.000, 0.000] | 0.0% | 0.000 [0.000, 0.000] | 0.0% |
| 5. Source/compiler | 0.300 [0.289, 0.327] | 23.5% | 0.345 [0.296, 0.394] | 25.9% |
| Unassigned endpoint difference | -0.066 [-0.085, -0.025] | -5.2% | -0.063 [-0.079, -0.044] | -4.7% |

[inferred] The 95% intervals resample 11 paired rounds 4,000 times with a
fixed seed separately per session. They describe observed timing variation,
not uncertainty about transcription, LLVM code layout, cross-machine
transfer, or the choice of attribution order. Zero in the representation
row is a fixed common layout, not a zero physical cost for token stores.

[observed] **Order dependence is material.** Across the direct-scanner
factorial, V saves **0.612–0.702 ms**, F **0.080–0.115 ms**, and S
**−0.004–0.090 ms**, depending on the other features. Epochs even cross
zero after vector/fusion changes. Adding padded scalar scan/control first
saves **0.238 / 0.244 ms**; its marginal across the four state/fusion
contexts spans **0.159–0.244 ms**. If bounded scalar scans are compared
directly with NEON instead, the apparent symmetric “vector” attribution
is **0.862 / 0.863 ms**. About **0.20–0.21 ms** of that label moves into
scan/control shape once the direct scalar control is inserted.

[observed] The independent b-side factorial allocates **0.729 / 0.740 ms**
to V, **0.057 / 0.064 ms** to shape, and **0.037 / 0.021 ms** to state.
Its V estimate is 0.067–0.088 ms above the direct-port estimate; that
context sensitivity is larger than the bootstrap intervals. A reasonable
summary is **roughly 0.65–0.75 ms of SIMD-specific saving**, not a unique
universal percentage. Removing only b's fusion costs **0.029 / 0.036 ms**;
removing it after scalarization costs **0.139 / 0.145 ms**. Prefix and
paired-LF effects are small and their intervals include zero.

[observed] **C corroborates the scan result.** Corresponding padded scalar
scans take **2.596 / 2.600 ms**, direct NEON **1.859 / 1.858 ms**: a
**0.737 / 0.742 ms**, 28.4–28.5% saving over that scalar control. Against
unmodified c the full scan change saves **0.828 / 0.885 ms** (30.8–32.3%).
Changing LF alone saves **0.325 / 0.376 ms**, identifier scans
**0.229 / 0.252 ms**, quotes **0.125 / 0.142 ms**. Their independent
savings do not add exactly: combined scanning also changes optimizer
layout and dependencies.

[observed] This differs from VECTOR.md's 1–2% mask gain on its walker.
That program classified into masks and walked them; this one scans the
current token/line directly with no classification buffer. Its measured
C result is **0.677–0.692× c**, versus the earlier 0.91–0.94× ceiling.
[inferred] The earlier result constrains that two-stage design, not all
NEON implementations. There is still no measured result for these direct
scans through the proved compiler.

[observed] The port's source/compiler step saves **0.300 / 0.345 ms**
(11.2–12.6% of c). With corresponding direct scalar scans, C minus Rust
is **0.447 / 0.447 ms**; with vectors it is **0.408 / 0.386 ms**.
[inferred] Source/compiler effects therefore interact with scan shape;
there is no defensible single rustc-versus-clang multiplier.


[inferred] Source 5 includes source spelling, Rust's optimizer and ThinLTO,
Laser's emitted C shape, clang's optimizer, and their interaction. It is
**not** an intrinsic Rust-versus-C language advantage or a measured tax
of proof. The port uses the same algorithm, not identical syntax/IR; its
range predicates, helper boundaries and checked arithmetic differ from
the emitter's spelling. The direct C controls are therefore important.

[observed] Source 4's output representation is identical in b, c and the
port: 16 bytes per token with the same fields and count. None of these
variants suppresses output. [inferred] It supplies no representation
explanation of the gap. Store-form perturbations test sensitivity, not
the time cost of all stores. Small negative deltas are optimizer/layout
effects or noise, not negative store costs. This agrees with S0's
scan ≫ state ≫ output evidence without reusing its nonconforming stubs.

[inferred] The unassigned endpoint difference includes b's START/PUNCT
tables versus the port's predicates/match, its Result-returning generic
scanner versus the port's stateful scanner, counter/local layout,
8-byte versus 16-byte state levels, template-frame width, and whole-function
code layout. The port reaches b's performance without copying all these
choices. Assigning the signed remainder to any one of sources 1–5 would
claim more isolation than the experiment provides.

## What the proved pipeline could buy

[inferred] All prices below are **additional lane-hours**, not human-hours,
with at least factor-two uncertainty. Rows overlap and must not be added
mechanically. There was no proof attempt. The existing canonical headline,
buffer contract and source binding are retained as requirements.

| Source | Route to a proved image | Rough additional price [inferred] |
|---|---|---|
| 1. Direct NEON scans | Vector lowering or a checked primitive substitution plus scan-loop refinement; existing scalar S4 layers alone cannot emit these scans. Keep bounded on-demand work, not a mask prepass. | VECTOR.md's **22–56 h from homes** is the historical calibration, not a quote for this new program. Roughly **20–50 h** for direct scans/composition from today's infrastructure; ISA/ABI and lane transport remain the risk. |
| 2. Scalar scan/control and fusion | More S4 program refinements on the existing frozen specification: padding-derived bounds, ordinary-run skipping and fused dispatch. Prefix and paired loads also need the vector row. No new language semantics or output contract. | **6–18 h** for scalar shape; **8–20 h** for the fused loop/refinement. Changes group source steps, so the simulation must account for different intermediate states. |
| 3. Deferred commits and epochs | A change to the frozen algorithm if adopted in Laser: re-prove from **S2**, refresh the source binding/S6 and compose the image theorem. Alternatively keep S2 as specification and prove a new state relation in S4; it is still substantially more than a lowering recipe. | **20–60 h** including state/recovery/attribute invariants and integration. The small measured gain does not justify this as the next speed project. |
| 4. Representation/stores | Keep the current ABI. Store grouping, redundant construction and last-record forwarding are existing-pipeline S4 recipe/shape work. A smaller public token layout would change the contract and is outside this measurement. | **2–6 h** for a specific measured store/forwarding recipe; no evidence to buy a representation rewrite. |
| 5. Source/compiler effects | More scalar S4 lowering and program-shape work: approach the optimized scalar port/C code without trusting rustc or clang. The Rust port itself cannot be accepted as a proved artifact. | **12–30 h** for a bounded next recipe/shape set; a generic register-reuse route remains a larger project (the RFC's historical **28–60 h** estimate). No measured promise that one layer closes it. |

[inferred] **No single isolated source is enough on the evidence so far.**
Driving scalar lowering all the way to c still leaves about 1.9× b;
state and output gains are too small. The direct-scan C control does
reach **1.316–1.317× b**, leaving about **14%** lowering overhead before
missing 1.5×. Applying today's recorded shape/c multiplier (1.38–1.41)
to that control predicts **1.82–1.86× b**, still short. That multiplication
is a sensitivity calculation, not a benchmark of a proved vector image.

[inferred] The **one plausible program direction** is cursor-local NEON
identifier/quote/LF primitives composed with a low-overhead scalar walker,
then the S4 work needed to approach the C control. Do not buy an epoch
algorithm rewrite or repeat the mask-prepass design as the next step.
A measurement-only prototype through the current pipeline should cost
**2–6 lane-hours**; require an observed end-to-end result near or below
**2.12 ms on this machine** before committing proof work. Accepting the
whole route could cost **40–100 lane-hours** including direct-vector
transport, scan/walker refinement, remaining scalar lowering and
integration, with at least factor-two uncertainty and overlap with
VECTOR.md's 22–56-hour calibration. A 22–56-hour vector project alone
is not evidence of a 1.5× result.


## Reproduction and validation

[observed] The C anchor was built from the current `arm-c/laser` package
using the existing local CLI at `/Users/ccheever/projects/laser/target/debug/laser`;
the CLI, emitted C and executable hashes are in `raw/environment.json` and
`raw/c-builds.json`. Generated C never went back into arm (c). All Rust
timing builds use `-C target-cpu=native`; b and the port use the unchanged
b release profile (ThinLTO, one codegen unit, debug 1). The C driver uses
its existing release profile; C uses clang `-O3 -ffp-contract=off
-mcpu=native -fno-strict-aliasing -DLSR_COUNT_ALLOC`.

[observed] Reproduction from this worktree, with an already-built local
CLI (no network or proof build required):

```sh
mkdir -p showcase/lexer/arm-b/experiments/raw/bin
LASER_CLI=/Users/ccheever/projects/laser/target/debug/laser \
  CARGO_TARGET_DIR="$PWD/showcase/lexer/arm-b/experiments/raw/c-target" \
  RUSTFLAGS='-C target-cpu=native' \
  cargo build --offline --release --manifest-path showcase/lexer/arm-c/Cargo.toml
cp showcase/lexer/arm-b/experiments/raw/c-target/release/arm-c-O3 \
  showcase/lexer/arm-b/experiments/raw/bin/c
python3 showcase/lexer/arm-b/experiments/attribution.py build
python3 showcase/lexer/arm-b/experiments/c_variants.py
python3 showcase/lexer/arm-b/experiments/attribution.py check
python3 showcase/lexer/arm-b/experiments/attribution.py time --session 4
python3 showcase/lexer/arm-b/experiments/attribution.py time --session 5
python3 showcase/lexer/arm-b/experiments/analyze.py
# Run once, after all choices and measurements are frozen:
python3 showcase/lexer/arm-b/experiments/attribution.py heldout
```

[observed] Final validation:

- `python3 showcase/lexer/arm-b/experiments/attribution.py test`: five
  conforming variants each pass all **7 existing tests**, including the
  87,615 differential cases, 310 dev files, 32 goldens, allocation/canary
  checks, fresh-thread entry and 2,570 guard-page inputs. Exact per-variant
  Cargo commands/results are in `raw/variant-tests.json` and logs.
- The single final `attribution.py heldout` invocation checks all **310
  held-out files plus their accepted concatenation**, all 34 arms: **311
  files, 0 differing files, 0 execution failures**. No held-out input was
  timed or used to choose a variant.
- Required default-build test:

  ```sh
  CARGO_TARGET_DIR="$PWD/showcase/lexer/arm-b/experiments/raw/default-test-target" \
    RUSTFLAGS='-C target-cpu=native' \
    cargo test --release --manifest-path showcase/lexer/arm-b/Cargo.toml
  ```

  **7 passed, 0 failed**; main/doc-test targets have zero tests. Output is
  `raw/default-tests.log`. The ordinary source and default features remain
  unchanged.

[observed] Repository gate command:

```sh
GIT_INDEX_FILE="$PWD/showcase/lexer/arm-b/experiments/raw/check-index" npm run check
```

[observed] **All checks passed**: budgets, **22/22** caps regression tests,
issue format, and LLP validation (130 documents, 7,982 references,
0 errors, 0 unchecked). The sandbox denied writes to the shared worktree
index and object database. A copy of the existing index plus a temporary
object directory under `raw/` was used to stage these six files for the
gate; the gate reads their working-tree content. The real index is
unchanged and the files remain untracked for the orchestrator to add.
No raw files were included in the temporary index.
