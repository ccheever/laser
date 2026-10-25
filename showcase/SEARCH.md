# S4: remove the scalar lowering tax, then splice S1

**Status:** Draft plan and measured prototypes; no S4 variant proved
**Author:** Codex, lane sc-s4design
**Date:** 2026-10-25
**Scope:** `SEARCH.md` and `lexer/arm-d/experiments/`

[observed] The best prototype takes **6.321 ms, unofficial Studio B**, against
**30.015 ms for S3** and **1.440 ms for arm (b), both unofficial Studio B**:
**4.75× faster than S3, still 4.39× arm (b)'s time**. It combines reusable
register allocation, scalar recipe cleanup and the existing S1 primitive.
Every prototype passes span equality on all 310 dev files. This is a measured
search direction, not a new correctness or parity claim.

[inferred] The first work is a scalar lowering/allocator layer. Neither new
handwritten kernels nor removal of proof guards explains the initial 20×.
The measurements do not yet demonstrate a way to erase the remaining 4.39×;
the plan below has a measured incumbent, bounded next experiments and explicit
failure conditions rather than an assumed final speedup.

## Governing context and boundary

[observed] Foundation is empty. The governing current/Draft document is
[LLP 0002.003](../llp/0002.003-validated-native-backend.rfc.md), especially
[§3.5](../llp/0002.003-validated-native-backend.rfc.md#35-where-the-speed-comes-from-and-the-bars),
[§4](../llp/0002.003-validated-native-backend.rfc.md#4-sequence-gates-and-cost),
[§11.5](../llp/0002.003-validated-native-backend.rfc.md#115-for-ccheever) and
[§11.7](../llp/0002.003-validated-native-backend.rfc.md#117-s3-the-generic-verified-lowering-proved).
The implemented lowering is described in [LOWERING.md](LOWERING.md) and
the [arm (d) README](lexer/arm-d/README.md). The experimental harness and
reproduction commands are in [experiments/README.md](lexer/arm-d/experiments/README.md).
No policy/document hand-off is needed for this measurement lane.

[inferred] The orchestrator's §11.5 decisions govern this plan: the merged S2
IR is frozen; benchmark and differential-test before proof; reassess a proof
attempt at one lane-hour and stop at two unless it produces a recorded
reusable layer; search scalar composition/lowering first; splice S1 before
considering another hand kernel. These are orchestrator decisions, not new
statements attributed to ccheever.

[observed] No compiler option, proof, frozen IR file, literal, image manifest
or audit source was changed. The experimental crate requires an explicit
`EXPERIMENT_ASM`, uses the common harness and arm (d)'s x0–x6 ABI/private
storage, and prints **UNVERIFIED / NO THEOREM / NO RECEIPT** plus executable
and loaded-image digests. It has no path into the default build. Its unused
x7 argument supplies software counters only in instrumented runs. The
unmodified experimental image is a control for this boundary.

[observed] The current export pins the frozen IR files plus the `LexerS3.lean`
adaptation under the exporter's length-delimited convention with
`frozenProgramHash=e571fb60f5c09c7fc292ba03197a2075456b7008b04d5a7cffbc46c0c0dbf824`.
Source: `lexer/arm-d/image/lexer-image.json`, independently rechecked by
`check_literal.py`. S4 acceptance must retain this pinned source, rather than
replace it with a candidate's hash.

## Measurement protocol

[observed] All lane timings in this document are **unofficial Studio B**,
shared Apple M5 Ultra, macOS Arm64. No Studio A timing was taken by this lane.
Input is only `dev-accepted.cat`: 1,451,061 consumed bytes, 259,741 tokens,
zero refusals; SHA-256
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
The 310 individual dev files were used for correctness, never their refused
concatenation. Held-out inputs were neither read nor executed.

[observed] Rust 1.99.1, Apple clang 21.0.0, Lean 4.34.1, Node 26.11.1;
Rust release builds use `-C target-cpu=native`; arm (c) uses its ordinary
`clang -O3` build. The repository's `bench/run.mjs` rotates all 20 binaries
over nine rounds, 50 timed samples/process, five warmups, common calibration
(batch 1), explicit `--unofficial`. Reported time is the median of the nine
per-process medians. All 180 rows have identical counts and `official:false`.
Source: ignored `lexer/arm-d/experiments/raw/final-timing.jsonl` and
`timing-final.log`. Load averages and each image audit are retained per row.

[observed] The original copied real-image binary has image SHA-256
`af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9`,
identical to the current S3 literal. Its executable is the recorded session-3
binary `1e9f22b99af918f865dbc6fff6d9d44f82b6aea638e115db97b0d84ae0a3b3dc`.
Its embedded provenance hashes predate the final S3 audit revision; the full
word extent is identical. The current default build is checked separately
below. This distinction is retained rather than treating an older provenance
report as a fresh receipt.

## Profile: functions and causes

[observed] `sample PID 8 1` refused access without sudo. Headless `xctrace`
could not create its Instruments cache under the sandbox. `kperf` reported
counting disabled (`kpc_get_counting=0`) and refused thread counters (`-1`);
no counter state or system setting was changed. Therefore hardware retired
instruction counts for arms (b)/(c) are unavailable in this lane.

[observed] The fallback [in-process sampler](lexer/arm-d/experiments/profiler.c)
uses Mach rights to its own task, suspends/reads/resumes the main thread at
nominal 100 µs intervals, and maps PC minus image base into compiled function
intervals. Over 1,000 baseline calls it collected **199,119 image samples**,
one outside-image sample, zero API failures. This is PC occupancy under an
intrusive sampler, not an additive causal cycle model or a timing result.
Counter-instrumented basic blocks separately count executed original words;
neither instrumented nor sampled runs enter the timing table.

[observed] Function entries are recovered from the image's saved-link stores
and the compiler's distinct frame manifests, then independently checked against
all 18 entries in the compiler's `lexerLabels17` map by
[Offsets.lean](lexer/arm-d/experiments/Offsets.lean); the entry's ingress starts
at offset zero. All 17,707 code words are decoded. Sources:
`image.py`, `analysis.py`, ignored `raw/functions.json`, `pc-samples.txt`,
`block-counts.txt`, `profile-summary.json`. Offsets below are image-relative
bytes; final row ends at the code/pool boundary `0x114ac`.

[observed] Profile and dynamic counts on the accepted concatenation; PC shares are sampled occupancy.

| IR function | Entry offset | Original code words | Calls | Dynamic instructions (millions) | PC sample share |
|---|---:|---:|---:|---:|---:|
| lex_spans | `0x0` | 3,378 | 1 | 175.207 | 24.42% |
| trimmed_end | `0x34c8` | 757 | 27,914 | 12.978 | 3.04% |
| space | `0x409c` | 47 | 0 | 0.000 | 0.00% |
| at | `0x4158` | 39 | 13,509 | 0.500 | 0.15% |
| letter | `0x41f4` | 89 | 0 | 0.000 | 0.00% |
| digit | `0x4358` | 43 | 0 | 0.000 | 0.00% |
| declaration | `0x4404` | 2,578 | 0 | 0.000 | 0.00% |
| emit | `0x6c4c` | 235 | 259,741 | 59.481 | 8.06% |
| word | `0x6ff8` | 228 | 0 | 0.000 | 0.00% |
| ident_end | `0x7388` | 643 | 94,629 | 147.756 | 21.41% |
| vendor_end | `0x7d94` | 2,325 | 377 | 0.411 | 0.09% |
| threshold_digit | `0xa1e8` | 33 | 0 | 0.000 | 0.00% |
| number_overflows | `0xa26c` | 1,071 | 0 | 0.000 | 0.00% |
| frame | `0xb328` | 73 | 3,361 | 0.245 | 0.07% |
| template_end | `0xb44c` | 986 | 1,430 | 7.601 | 1.14% |
| hex | `0xc3b4` | 174 | 0 | 0.000 | 0.00% |
| punct | `0xc66c` | 605 | 81,756 | 20.331 | 4.65% |
| scan_line | `0xcfe0` | 4,403 | 24,331 | 225.819 | 36.95% |

[observed] The top three functions account for 84.4% of original dynamic
instructions and 82.8% of sampled PCs. Cold functions remain in the image and
the proof; zero means zero calls on this accepted concatenation, not exclusion
from other dev files, stress cases or the contractual domain.

[observed] Mutually exclusive instruction categories. Address-materialized private accesses are identified before classification.

| Cause/category | Static words | Dynamic instructions (millions) | Dynamic share | PC sample share |
|---|---:|---:|---:|---:|
| Private loads/stores, excluding zeroing and register protocol | 5,521 | 205.764 | 31.64% | 69.46% |
| Private-address materialization | 4,280 | 179.625 | 27.62% | 3.41% |
| Home-zeroing prefix | 1,963 | 31.090 | 4.78% | 8.59% |
| Call/link/host-register protocol and parameter-register loads | 1,117 | 20.626 | 3.17% | 4.67% |
| Other scalar constants | 1,032 | 37.244 | 5.73% | 2.08% |
| Register moves | 1,472 | 76.181 | 11.71% | 5.72% |
| Branch structure | 915 | 40.194 | 6.18% | 3.84% |
| Other computation | 1,248 | 50.766 | 7.81% | 0.88% |
| Other memory (source/output/inout) | 159 | 8.839 | 1.36% | 1.35% |

[observed] The allocator already gives 17 distinct permanent registers to
preferred locals. It retains eight-byte memory homes for all 1,994 scalar
names, zeroes nonparameter homes on entry, spills **all assigned registers**
at calls and reloads them afterwards. Other temporaries and expression-stack
slots remain in memory. Source: `FragmentV1Alloc/Allocation.lean`,
`Symbolic.lean`, `Statements.lean`; the timed prototypes identify the effects
of changing these choices.

[observed] Many byte/bool homes are beyond the byte instruction's 4,095-byte
unsigned-offset reach. The compiler emits `mov x17,offset; add x17,x6,x17;
ldrb/strb` instead of one access. Materializing private addresses alone costs
179.6 million original instructions. An eight-byte private-home access reaches
the complete frame with scaled immediates. Public source bytes and output
fields keep their original widths in this experiment.

[observed] Proof-only `guard`, `fact`, `invariant`, `checkAccess` and access
checks already emit zero words (`Statements.statement`). There is no runtime
bounds-check removal windfall. The eight executable `inRange` Booleans in
`emit`/`scan_line` are different: they implement conversion/Option behavior.
The `ranges` prototype makes them true and passes the finite comparisons, but
does not improve timing beyond noise. Blanket guard or bounds-check removal
is consequently not a priority.

[inferred] Dependent private loads/stores are the leading bottleneck. Sampling
69.5% of PCs on private accesses is evidence about where execution stalls,
not proof that 69.5% of wall time can be removed. The causal evidence is the
prototype timing: wider homes and no-zero each help about 12%; copy forwarding
and register reuse help much more. Call filtering and branch threading alone
do not justify proof work. General constant materialization is a much smaller
share after separating address constants; immediate operands and dead constant
definitions are included in `cache`/`postopt` rather than credited separately.
The register-protocol category excludes argument/descriptor preparation,
which remains among private accesses: the failed call-filtering prototype
does not establish that every possible calling-convention change is useless.

## Instruction counts

[observed] SDK disassembly counts the timed core, excluding the harness,
projection, allocator, Rust runtime and shared-library implementations. Arm
(b) includes `lex` (1,505 words), `template` (80) and common `number_overflows`
(153). Arm (c) includes its bridge and emitted `_f_*` functions, including
772 cold diagnostic words. Static normalization below is **code footprint
divided by this input's size/output**, not executed instructions per token.

| Arm | Static core words | Static words/input byte | Static words/output token | Dynamic instructions/byte | Dynamic instructions/token |
|---|---:|---:|---:|---:|---:|
| b | 1,738 | 0.001198 | 0.006691 | unavailable | unavailable |
| c, O3 | 3,474 | 0.002394 | 0.013375 | unavailable | unavailable |
| d, S3 | 17,707 | 0.012203 | 0.068172 | 448.17 | 2,503.76 |

[observed] Arm (d) executes **650,328,387 original instructions** per accepted
concatenation. Software probes preserve the original scalar state/flags and
are excluded from that count; the counter image also passed all 310 dev
comparisons. This measures the trace with instrumentation, not hardware
speculation or cache misses. Sources: `raw/bc-static.json`, `dynamic.json`,
`profile-summary.json`. Dynamic (b)/(c) counts would need a permitted counter
setup or a separate instrumented compiler build; no sampled-PC share is
presented as an instruction count for those arms.

[observed] Additional software counts on the final scalar prototypes:

| Candidate | Executed original instructions | Instructions/byte | Instructions/token |
|---|---:|---:|---:|
| `combined` | 327,755,776 | 225.87 | 1,261.86 |
| `promote-cache` | 330,919,528 | 228.05 | 1,274.04 |
| `postopt` | 238,535,255 | 164.39 | 918.36 |

[inferred] Register promotion improves time despite nearly equal instruction
counts (`promote-cache` versus `combined`); replacing memory traffic with
register moves matters independently of word count. Cleanup then removes a
further 28% of executed instructions. These counter images passed the dev
comparisons separately. Sources: `instrument.py`, `raw/*-dynamic.json`,
`equality-counts-final.txt`. No dynamic count for the appended S1 image is
claimed; its x6 scratch convention needs different probes.

## Prototype measurements

[observed] Every row is **unofficial Studio B**. Speedup divides S3's
30.015 ms by candidate time. “b ratio” divides candidate time by arm (b)'s
1.440 ms. These are whole-lexer results, including serial state/output.
Ratios across separate combinations are not multiplied.

| Candidate | Median ms, unofficial | Across-round min–max ms, unofficial | Speedup over S3 | b ratio |
|---|---:|---:|---:|---:|
| arm-b | 1.440 | 1.408–1.466 | 20.840× | 1.000× |
| arm-c | 2.763 | 2.697–2.880 | 10.865× | 1.918× |
| arm-d-proved | 30.015 | 29.777–30.635 | 1.000× | 20.840× |
| baseline | 30.404 | 29.802–32.037 | 0.987× | 21.110× |
| nozero | 26.655 | 26.029–27.607 | 1.126× | 18.507× |
| widehomes | 26.748 | 26.367–27.945 | 1.122× | 18.571× |
| nozero-wide | 23.443 | 22.967–24.944 | 1.280× | 16.276× |
| leaf-calls | 30.159 | 29.679–31.534 | 0.995× | 20.940× |
| calls | 30.020 | 29.533–30.436 | 1.000× | 20.843× |
| cache | 18.634 | 18.573–19.013 | 1.611× | 12.938× |
| branches | 29.924 | 29.736–30.631 | 1.003× | 20.776× |
| combined | 15.807 | 15.779–16.142 | 1.899× | 10.975× |
| fragment | 28.404 | 28.306–29.040 | 1.057× | 19.721× |
| ranges | 30.268 | 29.709–32.133 | 0.992× | 21.015× |
| promote | 12.573 | 12.372–13.265 | 2.387× | 8.729× |
| promote-cache | 9.119 | 8.950–9.584 | 3.292× | 6.331× |
| postopt | 7.480 | 7.411–8.057 | 4.013× | 5.194× |
| s1 | 24.710 | 24.179–26.142 | 1.215× | 17.156× |
| combined-s1 | 14.139 | 13.883–14.200 | 2.123× | 9.817× |
| postopt-s1 | 6.321 | 6.227–6.652 | 4.749× | 4.389× |

[observed] Independent confirmation with the **fresh current default arm (d)**,
regenerated prototypes and 100 samples/process, nine rotated rounds:
**6.397 ms best prototype, 7.617 ms scalar prototype,
30.666 ms proved arm (d), 1.435 ms arm (b),
2.750 ms arm (c), all unofficial Studio B**. All 54 rows passed;
the best ratio to (b) is 4.457× in this session.
Source: `raw/confirmation-timing.jsonl`. The unmodified experimental control
was 30.582 ms, also unofficial. Regenerating all 17 images after
strengthening the Rust extern-array extent check reproduced every measured
image digest exactly; their dev/golden checks were repeated.

[observed] Measured winning image SHA-256:
`ba9169cfc9d36f6c5e09eb0587e5299b9a9a3ea7fd8316fbd1afa9d3244dfe25`.
Scalar winner image SHA-256:
`36780932e54fae2bc3a7eb53cdd218978c700a06594f4891a1d66f9f31c95450`.
These identify the measured words; neither is a proved S4 artifact.

[observed] `cache` includes wider homes, within-block store/load forwarding,
constant operands, dead expression recipes and branch threading, retaining
entry zeroing. `combined` adds no-zero and call filtering. `promote` starts
from no-zero/wide homes and reuses registers across private-slot lifetimes;
`promote-cache` first cleans scalar recipes, then promotes slots. It promotes
1,748 of 1,752 virtual slots considered, retaining address-taken/indirect
homes and fixed-register caller preservation. `postopt` removes register
copies/dead recipes afterwards. Final `postopt` has 6,013 core words versus
17,707, a 66% static reduction; its good timing is separately measured above.

[observed] The fragment-level attempt changes **only `scan_line`**, replacing
101 literal-only temporary definitions and their uses in a separately
constructed IR. It passes `Program.validate`, compiles with the existing
compiler, and produces 17,227 image words versus 17,785. It is 5.7% faster
on this run. No source-level or machine-level refinement theorem is claimed
for the changed IR. Its unchanged compiler would carry the word proof once
the candidate's IR contract and refinement of the frozen root are established.

[observed] The S1 attempt splices the existing **84 proved words**, unchanged,
behind `ident_end`. Non-letter/non-underscore starts use the original scalar
body. The bridge clamps the cursor to the original limit, saves v8–v15,
x6/x30 in private frame storage and leaves SP constant. The primitive writes
a dummy token; ordinary `emit` still runs. It helps even with that duplicated
work: 24.710 ms on the baseline, 14.139 ms with `combined`, 6.321 ms after
allocation/cleanup, all **unofficial Studio B**. The bridge and whole spliced
image have no theorem. Original S1 assembly/literal equality passes 84/84
words with no relocations (`validator/lower/check_image.py`).

[inferred] The S1 splice's remaining overhead is a useful next target: fuse
its real output with state updates, and compare a scalar prefix before its
NEON loop against per-call vector setup. Those are experiments to price,
not assumed additional gains. Before a second hand-proved primitive, pin the
existing 128-bit fragment surface and lower it, as §11.5 requires.

## Price the proof, not just the speed

[observed] S3's measured base rate is about **56 lane-hours**: generic
simulation 23, lexer IR composition 18.5, helper summaries 6, compiler /
allocation / image / coverage 5, remainder integration/design/gates.
Individual split proof rows took 13–125 minutes. The remaining generic work
was once estimated at six hours and actually cost 23; a 4× underestimate is
part of the evidence, not a reason to quote optimistic one-hour whole changes.
Source: [§11.7 cost](../llp/0002.003-validated-native-backend.rfc.md#117-s3-the-generic-verified-lowering-proved).

[inferred] The following are **lane-hour estimates**, not proofs performed.
They include shared prerequisites for that row; overlapping rows must not be
added. Marginal cost after a proved layer is expected to be about 0.25–2 h
per accepted instance, including contract/refinement and word/certificate
regeneration. Integration/review and official timing reserve another 2–4 h.
For scale: 10–20% of S3's 23-hour simulation is 2.3–4.6 h for a home
representation change. Half to all of that simulation plus part of the
five-hour compiler/checker cost gives the 14–30 h allocation estimate.
S3's six hours across 16 helper summaries gives a 0.375-hour mean; the local
constant-substitution estimate allows roughly two to five such units, while
retaining extra risk for the hot function's composition. These are scoping
analogies, not measured S4 proof rates. Uncertainty is approximately a factor
of two; a hard generic row may repeat
S3's 4× miss. Record layer, marginal, maintenance, checking latency and runtime
separately, per [LLP 0009 §6.1](../llp/0009-verified-core-rebuild.rfc.md#61-what-each-step-measures).

| Candidate that helps | Observed speedup over S3, unofficial | Estimated proof lane-hours | Main obligations |
|---|---:|---:|---|
| `postopt-s1`, strongest measured | 4.75× | 26–52 total, most reusable | All allocator/recipe changes plus S1 bridge; marginal frozen-root instance 1–2 h after the layers |
| `postopt`, scalar winner | 4.01× | 22–42 total | Live placement, allocation checker, expression/statement/frame simulation, copy cleanup |
| `promote-cache` | 3.29× | 20–38 total | Shared-register interference and call-live certificate; dataflow/recipe soundness |
| `promote` | 2.39× | 14–30 total | Shared-register placement plus wide/no-zero prerequisites |
| `combined-s1` | 2.12× | 14–30 total | Scalar recipe layer and S1 boundary bridge |
| `combined` | 1.90× | 10–20 total | Wide homes, undefined-home relation, forwarding/constant/dead recipe cases |
| `cache` | 1.61× | 8–16 total | Wider-home invariant and expression recipe/continuation simulation |
| `nozero-wide` | 1.28× | 5–10 total | Initialized/undefined home relation plus full-width loads/stores |
| `s1` | 1.21× | 4–10, mostly local bridge | Existing primitive theorem reused; source/limit/output/ABI connection newly proved |
| `nozero` | 1.13× | 2–5 reusable | Undefined homes unconstrained; entry/call initialization and frame preservation |
| `widehomes` | 1.12× | 3–6 reusable | Eight-byte private cells, zero extension, indirect alias interactions |
| `fragment` | 1.06× | 0.75–2 local + 0.25–0.75 instantiation | Literal substitution refines frozen `scan_line`; use existing generic lowering |

[inferred] Precise proof touch points:

- **Home width / zeroing.** `Homes.typedLoad_value`, `HomeStores.typedStore_*`,
  `SlotValues.*_initialized`, `ZeroInit`, compact slot safety and the
  entry/call `StateRel` initialization rows. Keep eight-byte home separation
  and public-memory framing. A live value must be initialized and zero
  extended; an undefined/dead local must not require eagerly initialized
  backing bytes. Narrow indirect inout writes must preserve the wide-home
  representation. Placement/encoder infrastructure can be reused.
- **Recipe cleanup.** The syntactic `LoweringCertificate` must recognize the
  changed recipes, with corresponding expression, statement and continuation
  simulation cases. `CertificateStatements` currently mirrors `Statements`;
  change both deliberately. Frame-temporary stores cannot simply disappear
  while old boundary predicates still require their values. Address and
  branch-label recomputation needs fresh placement, fetch/coverage and exact
  literal equalities, even when encoder lemmas are reused.
- **Register reuse.** Existing `AllocationValid`/`FrameCheck` forbids any two
  homes sharing a register across the whole function. The winning prototype
  violates that format. Extend the certificate to locations/live intervals
  at boundaries, or use a checked allocation transformation with an explicit
  live-value relation. Prove interference, loop fixed points, joins, inout
  exclusion and caller-live saves/restores. This affects `StateRel`,
  `statement_steps`, `frame_steps`, call-entry/return rows and terminal/ABI
  composition. It is a reusable layer, a material fraction of S3's 23-hour
  generic simulation, rather than only a new planner heuristic. Reserve x18;
  either retain the old 17-register surface or prove the extra x3–x5/x7–x8
  call convention the prototype uses.
- **Changed fragment IR.** State a function-local simulation/observational
  refinement of the pinned S2 function and transport its contract, including
  termination, safe accesses and inout effects. Literal substitution also
  rewrites guards/invariants/ranks; its proof must account for those ghost
  uses. Then regenerate the candidate's generic compilation certificate and
  exact words, and compose the theorem back to the **frozen** S2 program.
  Never make the candidate itself the new specification.
- **S1.** Reuse its word theorem. Prove the first-byte fallback, limit clamp,
  hyphen lookahead and tail/padding bridge to frozen `ident_end`; account for
  the dummy record's private write footprint, vector saves, x6/x30 and SP.
  Add an explicit primitive call/certificate case and frame/statement
  simulation. The current S3 scalar contract does not acquire this bridge
  just because S1 and S3 are each separately proved.

[inferred] `calls`, `leaf-calls`, `branches` and `ranges` have no credible
standalone improvement in this matrix, so allocate **zero proof hours** to
accepting them alone. A future conversion-elision proof would be local IR
refinement (roughly 0.5–2 h), but its present runtime evidence does not buy it.

## Proposed order and lane split

[inferred] Start from the best measured scalar candidate plus S1, retaining
S3 as the sole proved incumbent until exact-word theorems close. Do not prove
all intermediate prototypes. Use intermediate proved checkpoints only when
they reduce integration risk and themselves beat the incumbent beyond noise.

1. **Reproduce and freeze the winning candidate.** Re-run top scalar/S1
   combinations in two independent interleaved sessions; save input, source,
   image and executable digests. Inspect dynamic work after the cleanup.
   Re-price a smaller register surface if it avoids a convention extension.
   The full matrix already prices the obvious weaker forks.
2. **Scalar recipe lane:** prove eight-byte homes, defined-only initialization
   and the minimum forwarding/immediate/copy recipes required by the winner.
   Keep the fixed physical allocator until these interfaces settle. Initial
   reusable slices are 1–2 h proof attempts, each with an explicit lemma goal.
3. **Allocation lane:** in parallel, design/check boundary liveness and
   interference using the existing frame/IR structure; implement the live
   relation once the recipe lane's interface is fixed. Own the shared
   `StateRel`/allocation interface here to avoid competing definitions. Try
   leaf `emit`/`punct` first, then `ident_end`, then `scan_line`/`lex_spans`.
   Benchmark each expanded surface before investing in its proof cases.
   The cleaned scalar trace still spends 71.1 million instructions in
   `scan_line`, 63.2 million in `lex_spans`, 52.1 million in `ident_end` and
   37.1 million in `emit` (source: `raw/postopt-dynamic.json`). Re-price
   cross-block value propagation, start-byte classification simplification
   and direct argument/result passing on those paths; these follow-up
   experiments have no speedup assigned in this plan.
4. **Fragment/S1 lane:** benchmark composing the 101-constant rewrite with
   the scalar winner; discard it if cleanup already captures the gain.
   Prove only the winning local refinement. In parallel with allocation,
   price the S1 bridge with real output/state fusion and prefix variants;
   prove the best demonstrated bridge against the frozen function. No second
   handwritten kernel without first pinning/lowering the lane surface.
5. **Integration / Studio A owner:** serialize merges of shared interfaces,
   build downstream statement/frame/headline packages and the admission gate,
   regenerate literal equalities/receipt only for a proved image, then check
   linked/loaded equality and repeat dev comparisons. Official quiet-machine
   timing is this owner's later Studio A task, not part of this lane's claims.

[inferred] Use three implementation lanes plus the orchestrator's integration
work; integration can time-share a lane slot. Budget 26–52 lane-hours for the
measured full winner, with the first decisions informed after 4–8 total
lane-hours. This is a planning range calibrated from S3, not an exemption from
per-attempt stop rules or an instruction to occupy the shared machine with
many Lean builds. Reuse warm trees and run one elaborating Lean task per lane.

## Concrete stop rules and S4 completion

[inferred] Apply §11.5 as follows:

- Before a proof attempt: all 310 dev comparisons and goldens pass; no held-out
  access; compare against the current **proved** artifact. Require a median
  gain greater than `max(3%, twice the observed paired-ratio dispersion)` in
  two interleaved sessions. This makes the acceptance threshold measurable;
  the 3% floor is this lane's proposed noise policy, not a new human decision.
- At one lane-hour: record exact goals closed/open, reusable lemmas produced,
  time spent and revised remaining cost. At two: stop that attempt and keep
  the incumbent unless concrete reusable-layer progress is named and its
  further budget is explicitly recorded. Split large rows, as S3's measured
  13–125-minute rows suggest; do not rename repeated program-specific failure
  as reusable work. Record sunk effort as well as accepted work.
- A faster image replaces the incumbent only once its theorem covers the
  **same measured words**, original frozen S2 semantics, contractual inputs,
  observation, safety and ABI. Re-run `#print axioms`, the zero-admission
  audit, default build, exact exports, file and loaded-image equality. A fast
  unproved prototype never gets a receipt or incumbent status.
- After two weeks without an accepted, proved improvement: end S4 and report
  the best proved ratio and unclosed experimental gaps. Two failed layer
  redesigns also trigger the marginal/maintenance reassessment in LLP 0009
  §6.1. This lane's own hard deadline is three wall-clock hours from
  20:22:14 UTC, i.e. 23:22:14 UTC on 2026-10-25.

[inferred] **S4 done** means: the best accepted whole-lexer variant is proved
against the pinned S2 root, its exact artifact passes the deployment checks,
its ratio against the strongest arm (b) is recorded on quiet Studio A with
consumed bytes, and all proof/search costs and unsuccessful attempts are
reported. There is no invented mandatory 1.0× cutoff: §4 says record the ratio
at its best and stop after the no-improvement window. If the winning algorithm
changes (including an accepted S1 composition change), add its Rust port to
arm (b), retune/time that arm under the same contract and report that strongest
denominator. Pure lowering changes require no algorithm port. Held-out inputs
remain sealed for S5. This document finishes the planning lane, not S4 itself.

## Verification, limitations and milestones

[observed] Verification commands, final default-build results and wall-clock
milestones are recorded here at handoff. Raw data is retained locally under
`experiments/raw/`; generated bulk is not proposed for tracking. The scripts
and tables make the measurements reviewable without promoting prototypes.

[observed] In this table, `E` abbreviates
`showcase/lexer/arm-d/experiments`; executable arguments are the named files
under `E/raw/bins/`. Builds use `RUSTFLAGS='-C target-cpu=native'` and Lean
commands use `LEAN_NUM_THREADS=1`. Actual complete driver invocations and
stderr are retained in `E/raw/`. Repeated exploratory runs are superseded by
the final results below.

| Verification command | Result |
|---|---|
| `cargo build --release --manifest-path showcase/lexer/arm-b/Cargo.toml` | Pass; ordinary default features |
| `LASER_CLI=/Users/ccheever/projects/laser/target/debug/laser cargo build --release --manifest-path showcase/lexer/arm-c/Cargo.toml` | Pass; local CLI emits this worktree's arm (c), O3 benchmark selected |
| `python3 E/run.py build` | Pass; 17 independent images; two changed fragment programs validate and compile |
| `python3 E/run.py verify` | Pass, repeated after extern-array binding change: 310 dev files and accepted cat, 18 arms, zero differences/failures; 32 projected goldens for each of 17 prototypes |
| `python3 E/adversarial.py` and `same-spans.mjs ... --corpus E/raw/adversarial` | 425 deterministic UTF-8 cases, six arms, zero differences/failures; repeated with fresh default d and final bindings |
| `python3 E/image.py count`; counter image `--counts dev-accepted.cat` | 650,328,387 original dynamic instructions; counter image also passes all 310 dev comparisons |
| Baseline image `--profile dev-accepted.cat`; `python3 E/analysis.py` | 199,119 image samples, one outside, zero sampling API failures; function/cause tables generated |
| `python3 E/analysis.py --static` | b 1,738 and c 3,474 core words |
| `python3 E/instrument.py MODE`, counted execution, `--summarize` for combined/promote-cache/postopt | Counts above; all three instrumented images compare equal to b on 310 dev files |
| `lake env lean --run ../showcase/lexer/arm-d/experiments/Offsets.lean` | 18/18 compiler label offsets equal the independently recovered image entries; peak sampled RSS 1.48 GB |
| `python3 validator/lower/check_image.py` | 84/84 S1 words equal clang assembly; no relocations |
| `python3 E/check_splice.py E/raw/bins/s1 E/raw/bins/combined-s1 E/raw/bins/postopt-s1` | All three linked primitive extents equal all 84 original Lean words |
| `python3 E/run.py bench --rounds 9 --iters 50` | 180 successful runs, zero failures, all unofficial |
| `bench/run.mjs b c current-d baseline postopt postopt-s1 --input dev-accepted.cat --rounds 9 --iters 100 --warmup 5 --unofficial` | Confirmation: 54 successful runs, zero failures, all unofficial |
| `lake build Validator.S3.Axioms` | Pass, 4,382 jobs; exact zero-admission audit, 1,501 Lean sources; headline axiom sets contain only the allowed three; peak sampled RSS 3.01 GB |
| Default `lake build` | Pass, 4,394 jobs; warm cache, no elaborating Lean process needed |
| `lake exe literal-receipt` | Pass; 1,501 sources/configuration, four bounded exact-module kernel replays; replay peaks 1.36–1.48 GB; receipt current |
| `python3 -I showcase/lexer/arm-d/check_literal.py` | Pass: 17,785 words / 71,140 bytes, expected image SHA-256 |
| `python3 -I showcase/lexer/arm-d/test_check_literal.py` | 15/15 tests pass |
| `cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml` | Pass; ordinary hook repeats the receipt/replay and independent literal check |
| `arm-d-image check MANIFEST WORDS CURRENT_ARM_D`; `arm-d-image loaded`; `arm-d --image-info` | Complete 71,140-byte file and loaded extents match; current executable SHA-256 `ad89938e6eeb134a71a14aa687a611abacb1a7cec44a6b5e43f61d618c53b995` |
| `same-spans.mjs b current-d`; current d `--goldens ladder/02-lexer/fixtures` | 310 dev files, zero differences/failures; 32 goldens pass |
| Experimental `cargo test --release` with explicit postopt-s1 assembly | Pass, zero Rust unit tests; behavioral evidence is the differential/golden execution above |
| Experimental `cargo clippy --release -- -D warnings` | Pass |
| `rustfmt --edition 2021 --config skip_children=true --check E/build.rs E/src/main.rs` | Pass; shared sources excluded from formatting |
| `PYTHONPYCACHEPREFIX=E/raw/pycache python3 -m py_compile E/*.py` | Pass for all ten Python sources |
| Experimental `cargo tree` | Only `lexer_common`, a local path dependency; zero external crates |
| `npm run check` | Pass: 22/22 caps regressions, issue format, 127 LLP docs / 2,122 references / 4,114 tracked files; zero errors |
| `git diff --check`, additional new-file whitespace/line/link checks | Pass; source files below 1,500 lines; only the owned new paths are untracked |

[observed] The read-only `lake --no-build build` preflight initially found a
stale `SourceAudit` artifact capturing another worktree root; the targeted
gate rebuilt it without changing any source. Two monitoring runs were stopped
when short-lived, identical-argv `fork` children for `shasum` were mistaken
for concurrent elaborations; final monitoring distinguishes these and records
one active elaboration. No 40-GB limit was approached. `ps` and `/usr/bin/time
-l` were restricted by the sandbox, so own-child RSS was read through
`libproc`. Initial Python bytecode compilation tried an unwritable system
cache; the explicit `raw/pycache` prefix resolved it. These are tooling
failures/retries, not failed proofs or relaxed checks.

[observed] New files remain untracked because this lane may not stage or
commit. `caps` inspects tracked files; the orchestrator must rerun it after
adding these files. New files were separately checked for trailing whitespace,
line limits and local link targets. The literal receipt is unchanged in git;
there is no default compiler/proof/IR/literal/audit diff.

[observed] Recorded `date -u` milestone timestamps, 2026-10-25:

| Milestone | UTC |
|---|---|
| Start | 20:22:14 |
| Profile recorded | 20:28:12 |
| First prototype timed | 20:29:49 |
| All prototypes timed (full matrix complete) | 20:55:56 |
| SEARCH.md written with measurement tables | 21:00:40 |
| End / handoff record | 21:16:19 |

[observed] Lane duration: 54.08 minutes, below the three-hour cap.
Completed: profiling, 17 timed prototypes including a hot-function fragment
rewrite and S1 splice, dev/golden validation, proof-cost estimates, lane order,
stop rules and S4 exit definition. Remaining program work: implement/prove an
accepted S4 winner, port a changed algorithm to b, official Studio A timing
and later S5 held-out validation. Dynamic instruction counts for b/c remain
unavailable under this sandbox; no estimate is labelled as a measurement.

[inferred] Choices made by this lane beyond the brief: an independent
experimental crate instead of weakening arm (d)'s receipt hook; Mach self-task
sampling after external tools failed; software basic-block counts when
hardware counters were unavailable; the specific candidate composition and
register-coloring heuristic; a dummy-output S1 bridge with a scalar fallback
and cursor clamp; 425 additional public stress cases; nine rounds/50 samples;
the proposed 3% noise floor, proof-cost ranges and three-lane split. All remain
revisable. No commit, index operation, remote command or subagent was used.
