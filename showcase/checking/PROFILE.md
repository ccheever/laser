# Where checking a proved image spends time and memory

[observed] Stage-0 measurement, lane sc-cc0, Studio B, 2026-11-02. Commit
`ffa5805dec04e4eea9a90924349e0cf7badf2799`. Start 08:28:36 UTC; hard stop
13:28:36 UTC. Partial report; lexer project replay is unmeasured. No proofs
or existing Lean sources are changed. Raw logs/data are git-ignored under
`raw/cc0/`. No agents, network, remote commands, stash or commits are used.

[observed] Final coverage: LZ4's full fresh replay, library/project/image splits,
import memory and top-30 declarations are measured. Layout has partial cold-build
data, source-boundary analysis and a completed standalone toolchain replay.
Its project/image replays, import plateau, top-30 list and marginal estimate
are **missing**: cold setup did not produce its target within this five-hour
run. No earlier LLP runtime is substituted for a current measurement.

[observed] The LZ4 headline's full fresh replay passed in **413.606 s /
64.620 GB**. Importing its closure without replay peaked at
**1.259 GB**. The 65 GB event occurs while replaying the
frozen lexer's `LaserFragment.program_contract._proof_1_1`, not while loading
proofs. That auxiliary takes 182.338 s. It is imported through shared helper
modules but is not in the LZ4 headline's transitive term dependencies.

[inferred] With fixed project proofs cached, an analogous new 250-word LZ4
image costs **176 kernel seconds / 186.6 s end to end / 3.38 GB** at the
measured conservative module boundary. Finer declaration-level reuse gives
an original **157 kernel-second** estimate, validated by a direct run at
**159.53 kernel s / 170.00 command s / 2.47 GB**. This remains above 60 s.
Repeated decoding of instruction-list prefixes is the main measured lever.

## Conditions, provenance and limits

[observed] Mac Studio Mac17,15, Apple M5 Ultra, 36 cores (12 performance,
24 efficiency), 256 GB RAM, macOS 27.0.1 (26A434), from filtered
`system_profiler SPHardwareDataType -json` and `sw_vers`. All thirteen packages
pin Lean 4.34.1. Every measurement records UTC, commit, exact argv, thread
variables and start/end `uptime` in its JSON metadata. GB means 10⁹ bytes.

[observed] `LAKE_JOBS=1 LEAN_NUM_THREADS=1` are set for every Lean/Lake/checker
command. The required external `lean-guard.py` polls each process at 0.1 s;
`measure.py` additionally samples libproc RSS at 0.5 s. Commands use
`/usr/bin/time -l`. This sandbox denies its resource-statistics sysctl, so it
prints real/user/sys but exits 1 even after a successful command. An inner
`wait4` runner records the actual command exit status and lifetime maximum
RSS; tables use the larger of wait4 and sampled peaks when both exist.

[observed] One smoke invocation accidentally overlapped the running base
build for about 0.9 s at 09:39:38 UTC after a direct signal was denied. It
failed at parsing and is excluded. The recorded exec-session interrupt then
stopped the base build. All subsequent Lean measurements are serial. The
base's uncontaminated cold duration exceeds 3,754 s; its final interrupted
wrapper duration was 3,779.44 s. Its 63.922 GB peak occurred much earlier.

[observed] Two corrected smoke checks passed on `Init.Prelude`: fresh replay
and unchecked cached insertion with constructor/recursor validation. The
profiler then reduced its own imports to `Lean.Replay`. Each target run has
1 s pauses before and after target import for RSS sampling; these are outside
kernel timers and inside command wall time. Short declarations may have no
individual RSS sample. Python and Lean absolute monotonic epochs are not
compared: samples follow the latest flushed declaration event.

[observed] Governing context read: rules/RULES.md, rules/NOT-DOING.md, LLP 0000,
LLP 0010.001 Outcome and §§5/10, LLP 0002.003.001 §7.18 and LLP 0002.003.003 §4.
The `llp-orient` and `style` skills were read; foundation is empty. Scope is
measurement and pricing, with no production checker, proof or gate changed.

## Q1. Cold default builds

[observed] Cold means deleting that package's `.lake/build`; dependencies
already built earlier in the serial chain remain available. It does not mean
flushing the OS filesystem cache. The first cold base attempt hit the 32 GB
guard at 230.85 s / 32.05 GB in `ZContract`. The restart at a 90 GB limit was
censored after over an hour so both targets could receive profiling time.
Censored runs use the last durable RSS sample as a time lower bound and
retain the largest sampled RSS when no completed wait4 record exists.

| Package / run | Command wall s | Peak GB | Result |
|---|---:|---:|---|
| validator, cold 32 GB | >230.3 | 32.05 | Guard kill, 137 |
| validator, cold 90 GB | >3,754 | 63.922 | Time-censored; no completed cold default |
| validator, warm continuation after local cache fill | 2249.999 | 22.803 | Passed; excluded from cold totals |
| validator-s4homes, cold defaults | 4167.194 | 25.440 | Passed |
| validator-s4shape, cold defaults | 3789.271 | 25.029 | Passed |
| validator-s4v2r, cold defaults | >721.675 | 24.584 | Time-censored for final replay window |
| validator-inline, cold defaults | — | — | Not reached |
| validator-promote, cold defaults | — | — | Not reached |
| validator-clean, cold defaults | — | — | Not reached |
| validator-tune, cold defaults | — | — | Not reached |
| validator-shape, cold defaults | — | — | Not reached |
| validator-dscan, cold defaults | — | — | Not reached |
| validator-layout, cold defaults | — | — | Not reached |
| validator-lz4, cold defaults | 10.503 | 4.066 | Passed |
| validator-lz4w, cold defaults | 409.970 | 3.631 | Passed |

[observed] To continue the lexer chain, 11,030 missing base build artifacts
(938,164,645 bytes) were copied locally from `/Users/ccheever/projects/laser`.
All 1,540 tracked base/frozen-IR files were byte-identical at the same commit.
Existing local artifacts were preserved; `ZContract.olean`'s SHA-256 stayed
`f4dee7ab3a67ae73eaf37a194e9e141a758f8342fc4d75c4bc08c2671d0d9cf9`.
All copied `SourceAudit.*` artifacts, including every trace, were removed
before the warm build. This is warm continuation, not a completed cold result.
Its source comparison, copy counts and removals are in `base-cache-fill.json`.
The warm continuation passed at 10:50 UTC: 2,249.999 s, peak 22.803 GB.
No `--old` mode was used. Sampled oleans matched the local donor byte for byte,
but native-library paths/hashes in their traces referenced the old `sc-s3a`
worktree, forcing substantial rebuilding. `cache-comparison-detail.json`
records the sampled artifact comparison. These cache effects are setup data,
not a second cold default measurement.

[observed] The actual lexer dependency chain also contains inline, promote,
clean, tune and shape. For inline through shape, missing ignored JSON/bin
proposals are produced by
`showcase/lexer/regenerate-route-b.sh`. `regenerate.py` guards each nested Lake
call; its temporary Lean exporter lives outside the repository. Regeneration, when needed,
is separate from cold-package timing, and inline outputs are removed afterward.
No regeneration was executed: the build stopped in S4V2R before inline,
dscan or layout elaboration. No missing-input/admission failure was encountered.

[observed] Module estimates below use successive `.olean` mtimes, as requested,
and cross-check Lake's module timers. Gaps may include adjacent C compilation
or linking. Process RSS uses the sampled Lean PID with the largest overlap with the
preceding olean interval (falling back to its nearest write);
missing samples are marked —. A fallback interval RSS is retained in raw data.
The default base also builds unrelated showcases; these are not all imports of
either headline. The per-target tables filter the collected cold-build intervals to the
source-import closure. All 193 LZ4 project modules have completed intervals;
the layout table is partial. The common base and S4Homes tables also expose
default-package work outside an individual headline closure.

### LZ4: top 20 module build intervals

| Module | Mtime gap s | Lake s | Sampled process GB | Classification |
|---|---:|---:|---:|---|
| `ZContract` | 177.165 | 177.0 | 63.920 | [inferred] fixed source or predecessor image; cached for another layout |
| `Lz4W.Paths.EWords` | 37.006 | 37.0 | 3.297 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Paths.PPattern` | 36.614 | 37.0 | 3.630 | [inferred] once: generic abstract/math theorem |
| `Lz4W.Paths.SInstructions` | 21.382 | 21.0 | 3.110 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Paths.RWords` | 19.070 | 19.0 | 3.249 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Paths.LReady` | 13.328 | 13.0 | 1.294 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Paths.PSafeSeed` | 13.113 | 13.0 | 0.799 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Paths.LWords` | 11.334 | 11.0 | 1.518 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Paths.LWildTransfer` | 10.140 | 10.0 | 1.703 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Paths.EAbstract` | 10.016 | 10.0 | 0.908 | [inferred] once: generic abstract/math theorem |
| `Lz4W.Machine.Dependence` | 9.625 | 9.7 | 1.579 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Paths.LWildLoop` | 9.615 | 9.6 | 1.522 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Paths.OWords` | 9.474 | 9.5 | 1.973 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Paths.RFinal` | 8.870 | 8.9 | 1.566 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Machine.Refusal` | 8.594 | 8.6 | 1.525 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Paths.SMatch` | 8.345 | 8.4 | 1.216 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Image` | 8.223 | 8.2 | 1.349 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Paths.SShortcut` | 7.994 | 8.0 | 1.200 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Paths.LExact` | 7.340 | 7.3 | 1.251 | [inferred] image facts / mixed simulation helpers |
| `Lz4W.Paths.TLoops` | 7.200 | 7.2 | 1.550 | [inferred] image facts / mixed simulation helpers |

### Common base: top 20 completed intervals of the censored cold run

| Module | Mtime gap s | Lake s | Sampled process GB | Classification |
|---|---:|---:|---:|---|
| `Validator.Showcase.LexerCore.RootIndentScan.Allocation.Part05` | 185.946 | 185.0 | 12.776 | [inferred] fixed lexer IR / per-source evidence |
| `ZContract` | 177.165 | 177.0 | 63.920 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Showcase.LexerCore.RootIndentScan.Allocation.Part04` | 124.315 | 124.0 | 9.242 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Showcase.LexerCore.ScanDecimal.Exponent` | 78.256 | 81.0 | 5.306 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Lower.FragmentV1Alloc.Labelled.F17` | 75.213 | 75.0 | 25.393 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Lower.FragmentV1Alloc.Lowered.F17` | 74.746 | 75.0 | 24.156 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Showcase.LexerCore.RootIndentScan.Allocation.Part03` | 74.219 | 73.0 | 6.280 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Lower.FragmentV1.CertificateLexerParts.F17` | 73.048 | 73.0 | 23.858 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Showcase.LexerCore.RootInit.Entry` | 63.431 | 63.0 | 8.200 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Lower.FragmentV1Alloc.LayoutProof` | 58.174 | 58.0 | 16.669 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Lower.FragmentV1Alloc.Frames.F16` | 52.129 | 52.0 | 20.031 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Lower.FragmentV1Alloc.Resolved.F12` | 48.499 | 48.0 | 17.365 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Showcase.LexerCore.ScanIdentPunct.Code` | 48.086 | 48.0 | 0.978 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Lower.FragmentV1Alloc.Lowered.F00` | 46.182 | 46.0 | 15.634 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Lower.FragmentV1Alloc.FastPlacement` | 44.835 | 44.0 | 16.031 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Lower.FragmentV1.CertificateLexerParts.F00` | 43.921 | 44.0 | 15.462 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Showcase.LexerCore.RootIndentScan.Allocation.Part02` | 42.022 | 42.0 | 4.020 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Showcase.LexerCore.RootSnapshot.DeclarationMetadata` | 39.900 | 39.0 | 8.178 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Showcase.LexerCore.EndpointMetadata` | 38.916 | 38.0 | 5.912 | [inferred] fixed lexer IR / per-source evidence |
| `Validator.Lower.FragmentV1.CertificateLexerParts.F06` | 38.625 | 38.0 | 13.831 | [inferred] fixed lexer IR / per-source evidence |

[observed] At 11:37 UTC the S4Homes cold default build had exceeded 2,805 s
and sampled 25.439 GB RSS; its ordinary and recipe R1/R3 lowering/resolution
certificates were still being elaborated. No layout target olean was yet
available in this worktree or the registered local worktrees.

[observed] A local source-import scan counts 7,127 project modules for
`Layout.Dscan.Integration.Axioms`, versus 193 for `Lz4W.Headline`. The latter
matches the profiler's actual module inventory exactly. Even the narrower
layout literal-check modules import about 5,600–6,000 local modules through
`SDscan.Image` and predecessor-image producers. These are source-scan counts,
not a substitute for the compiler's layout inventory.

[observed] S4Homes completed at 11:59 UTC in 4,167.194 s / 25.440 GB.
Its audit checked 2,416 Lean sources and reported no direct admissions or
added axioms. S4Shape completed at 13:03 UTC in 3,789.271 s / 25.029 GB.
S4V2R defaults followed. The completed package covers ordinary
and recipe variants; these remain predecessor-image evidence for a new layout.

### S4Homes: top 20 completed cold module intervals

| Module | Mtime gap s | Lake s | Sampled process GB |
|---|---:|---:|---:|
| `S4Homes.R1.Labelled.F17` | 79.714 | 79.0 | 25.398 |
| `S4Homes.Recipe.R1.Labelled.F17` | 79.675 | 80.0 | 25.439 |
| `S4Homes.R1.Lowered.F17` | 77.160 | 77.0 | 23.820 |
| `S4Homes.Recipe.R1.Lowered.F17` | 76.196 | 76.0 | 23.810 |
| `S4Homes.Recipe.R1.Resolved.F12` | 52.439 | 52.0 | 17.502 |
| `S4Homes.R1.Resolved.F12` | 51.500 | 51.0 | 17.385 |
| `S4Homes.Axioms` | 48.698 | 48.0 | 2.908 |
| `S4Homes.R1.Lowered.F00` | 47.351 | 47.0 | 15.495 |
| `S4Homes.Recipe.R1.Lowered.F00` | 47.147 | 47.0 | 15.460 |
| `S4Homes.R1.LayoutProof` | 40.104 | 40.0 | 12.153 |
| `S4Homes.Recipe.R1.Resolved.F14` | 39.960 | 40.0 | 12.439 |
| `S4Homes.R1.Resolved.F01` | 39.691 | 39.0 | 13.228 |
| `S4Homes.Recipe.R1.Resolved.F01` | 39.500 | 39.0 | 13.378 |
| `S4Homes.R1.Lowered.F06` | 39.244 | 39.0 | 13.705 |
| `S4Homes.Recipe.R1.LayoutProof` | 39.025 | 39.0 | 11.943 |
| `S4Homes.Recipe.R1.Labelled.F06` | 38.684 | 38.0 | 13.605 |
| `S4Homes.Recipe.R1.Lowered.F06` | 38.643 | 38.0 | 13.700 |
| `S4Homes.R1.Labelled.F06` | 38.181 | 38.0 | 13.587 |
| `S4Homes.Recipe.R1.Resolved.Blocks.F10C02` | 37.675 | 37.0 | 11.114 |
| `S4Homes.R1.Labelled.F00` | 36.900 | 37.0 | 13.146 |

[observed] The table is default-package elaboration, not a kernel replay;
these literal lowering, resolution and encoding certificates are fixed work
for the predecessor images. The generic model and simulation are provided
by the already-built base package.

[observed] The cold S4V2R defaults build `S4V2R.Lite.Stage.*` and
`S4V2R.V2.Stage.*`; only two S4V2R modules are in the layout target's
source-import closure. Default-package elaboration includes experiments
that a narrower target build would avoid. These remain part of Q1 as requested.

### Layout: top 20 available module build intervals

[observed] Partial source-import closure build intervals; packages not yet reached are excluded.

| Module | Mtime gap s | Lake s | Sampled process GB | Classification |
|---|---:|---:|---:|---|
| `Validator.Showcase.LexerCore.RootIndentScan.Allocation.Part05` | 185.946 | 185.0 | 12.776 | [inferred] fixed source or predecessor image; cached for another layout |
| `ZContract` | 177.165 | 177.0 | 63.920 | [inferred] fixed source or predecessor image; cached for another layout |
| `S4Shape.V2.ScanJoint.ColorAccept8` | 134.165 | 143.0 | 13.801 | [inferred] fixed source or predecessor image; cached for another layout |
| `S4Shape.V2.ScanJoint.ColorAccept6` | 125.879 | 134.0 | 13.636 | [inferred] fixed source or predecessor image; cached for another layout |
| `Validator.Showcase.LexerCore.RootIndentScan.Allocation.Part04` | 124.315 | 124.0 | 9.242 | [inferred] fixed source or predecessor image; cached for another layout |
| `S4Shape.V2.ScanJoint.ColorAccept4` | 118.256 | 126.0 | 13.462 | [inferred] fixed source or predecessor image; cached for another layout |
| `S4Shape.V2.Prep.ScanCall` | 114.914 | 115.0 | 23.935 | [inferred] fixed source or predecessor image; cached for another layout |
| `S4Shape.V2.ScanJoint.ColorAccept3Rest` | 111.813 | 118.0 | 11.571 | [inferred] fixed source or predecessor image; cached for another layout |
| `S4Shape.V2.Image` | 99.746 | 102.0 | 3.707 | [inferred] fixed source or predecessor image; cached for another layout |
| `S4Homes.R1.Labelled.F17` | 79.714 | 79.0 | 25.398 | [inferred] fixed source or predecessor image; cached for another layout |
| `S4Shape.V2.Labelled.F17` | 79.232 | 79.0 | 25.029 | [inferred] fixed source or predecessor image; cached for another layout |
| `Validator.Showcase.LexerCore.ScanDecimal.Exponent` | 78.256 | 81.0 | 5.306 | [inferred] fixed source or predecessor image; cached for another layout |
| `S4Homes.R1.Lowered.F17` | 77.160 | 77.0 | 23.820 | [inferred] fixed source or predecessor image; cached for another layout |
| `Validator.Lower.FragmentV1Alloc.Labelled.F17` | 75.213 | 75.0 | 25.393 | [inferred] fixed source or predecessor image; cached for another layout |
| `Validator.Lower.FragmentV1Alloc.Lowered.F17` | 74.746 | 75.0 | 24.156 | [inferred] fixed source or predecessor image; cached for another layout |
| `Validator.Showcase.LexerCore.RootIndentScan.Allocation.Part03` | 74.219 | 73.0 | 6.280 | [inferred] fixed source or predecessor image; cached for another layout |
| `Validator.Lower.FragmentV1.CertificateLexerParts.F17` | 73.048 | 73.0 | 23.858 | [inferred] fixed source or predecessor image; cached for another layout |
| `Validator.Showcase.LexerCore.RootInit.Entry` | 63.431 | 63.0 | 8.200 | [inferred] fixed source or predecessor image; cached for another layout |
| `Validator.Lower.FragmentV1Alloc.LayoutProof` | 58.174 | 58.0 | 16.669 | [inferred] fixed source or predecessor image; cached for another layout |
| `Validator.Lower.FragmentV1Alloc.Frames.F16` | 52.129 | 52.0 | 20.031 | [inferred] fixed source or predecessor image; cached for another layout |

## Q2. Three-way kernel replay split

[observed] Source: installed `src/lean/LeanChecker.lean` and `Lean/Replay.lean`
(4.34.1; SHA-256s retained in raw data). Default checker mode matches the named
module **and descendant module-name prefixes**, reads all exported/server/
private olean parts, loads its imports, and checks only that module's own
constants. It schedules one task per matched module. `--fresh` accepts one
module, imports its entire closure and replays the constant map into
`mkEmptyEnvironment`. Both skip unsafe and partial constants. Constructors
and recursors are compared with those regenerated from their inductives.
Neither mode is an external verifier.

[inferred] One instrumented replay walk is preferable here to thousands of
module checker invocations: it separates kernel time without repeatedly
paying import/startup costs. The stock fresh run remains the independent
end-to-end comparison; unchecked insertions model the proposed cache only.

[observed] `leanchecker --help` has no help branch in this version: the flag
is ignored and it tries the manifest-derived default `«Lz4-words»`, which has
no matching olean. The exact failed invocation and source explain this result.
All actual target checks name a module explicitly.

[observed] The profiler preserves the stock dependency walk, mutual-inductive
handling, skip policy and constructor/recursor checks. It times only
`Kernel.Environment.addDeclCore`. Unselected declarations are inserted with
`addDeclWithoutChecking` to model already-cached content; they are never
reported as verified by that run. Library-only replay imports exactly the
installed-toolchain modules found in the target's inventory, without loading
project modules. This also covers toolchain modules beyond Init/Std/Lean if
present. The dependency classifier seeds literal image/instruction-path data
and follows actual constant references; it is an analysis model, not a cache.

[observed] LZ4 totals (b/c partition the **same** project profile; their times
are declaration wall-clock sums, not separate end-to-end subprocess runs):

| Class | Kernel s | Command wall s | Peak RSS GB | Scope |
|---|---:|---:|---:|---|
| (a) toolchain libraries alone | 37.107 | 45.690 | 1.471 | 113,971 additions |
| (b) fixed project/source/mathematics | 210.319 | — | See split run below | 8,735 additions |
| (c) image-dependent project declarations | 156.829 | — | See split run below | 1,982 additions |
| (b+c) independent project run | 367.148 | 377.271 | 65.112 | 10,717 additions |
| Conservative image-module run | 176.118 | 186.598 | 3.378 | Includes reusable helpers colocated with word proofs |
| Stock `leanchecker --fresh Lz4W.Headline` | — | 413.606 | 64.620 | Passed, exit 0 |

[observed] (a)+(b)+(c) = **404.254 kernel seconds**, 9.351 s
(2.26%) below stock fresh wall time. Independent library
plus project command times sum to 422.961 s,
2.26% above stock fresh.
The two instrumented runs include duplicate startup/import, four seconds of
sampling pauses, event output, dependency traversal and constructor comparisons.

[inferred] Fixed predecessor-image and per-source work is cached for another
layout of the same source; it is not universally generic. The module and
constant classifications retain this distinction. LZ4's conservative module
boundary includes about 19 s of reusable helper checking that the dependency
model excludes from its ideal marginal estimate.

[observed] Layout project replay and its stock fresh comparison are unmeasured:
the target olean is unavailable. The library-only source-import union below
passed and cannot supply project or image timings.

### Independent split replays

[observed] Each row below is a separate process, with its own imports and
unchecked insertion of cached declarations. Selection membership is the
inferred reuse boundary; time and RSS are directly measured.

| Selection | Kernel s | Command wall s | Peak GB | Additions |
|---|---:|---:|---:|---:|
| Layout (a), source-import toolchain union | 44.036 | 57.860 | 2.078 | 196,643 |
| LZ4 (c), dependency-selected image declarations | 159.527 | 170.003 | 2.466 | 1,982 |
| LZ4 (b), fixed selection before name correction | 212.456 | 222.547 | 65.117 | 8,725 |

[observed] Coverage correction: the initial fixed-selection run checked
8,725 additions; ten generated hygienic names did not round-trip through
`String.toName`. Exact declaration selection now compares printed strings.
A supplemental run checked all ten in **0.015145 kernel s / 9.493
command s / 1.751 GB**, exit 0. The original full-project baseline
already included all 8,735 fixed additions; its Q2 partition and top-30 table
are unaffected. `fixed-selection-coverage.json` lists the ten names.
The marginal selection matched all 1,982 expected additions.

[observed] The layout library row imports the eleven external toolchain
roots found by the source scan, then replays their full installed closure
alone. It loads no project module. A compiler inventory of the complete
layout target remains unavailable, so the source scan is the boundary
provenance for this row.

## Q3. Per-declaration profile

[observed] LZ4's top 30 below merge the project and standalone library profiles,
so they cover its whole imported closure's checked additions. No library entry
exceeds the cutoff. Times/kinds/modules are observed; explanations are inferred
from source and stored terms. Mutual inductives are one kernel addition.

| Module | Declaration | Kind | Kernel s | Classification |
|---|---|---|---:|---|
| `ZContract` | `LaserFragment.program_contract._proof_1_1` | theorem | 182.337633 | [inferred] decide/reflexivity: full frozen IR validation plus entry/layout checks |
| `Lz4W.Paths.PPattern` | `Lz4W.Paths.P.insert_halves` | theorem | 13.960569 | [inferred] large simp proof: 128 symbolic bit positions split through Fin 128 |
| `Lz4W.Paths.EAbstract` | `Lz4W.Paths.E.resume_step_non_token` | theorem | 2.730663 | [inferred] simp/case proof: unfold abstract step and six-step continuation |
| `Lz4W.Image` | `Lz4W.Image.decodes` | theorem | 2.520497 | [inferred] decide: decode all 250 literal words |
| `Lz4W.Footprint` | `Lz4W.image_static` | theorem | 2.425659 | [inferred] decide: whole-image instruction/ABI metadata reduction |
| `Lz4W.Paths.PWords` | `_private.Lz4W.Paths.PWords.0.Lz4W.Paths.P.pwords_checked` | theorem | 2.392577 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.EWords` | `Lz4W.Paths.E.word249` | theorem | 2.374944 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Image` | `Lz4W.Image.size_instructions` | theorem | 2.369836 | [inferred] decide: filterMap decode to count the instruction list |
| `Lz4W.Machine.Dependence` | `Lz4W.Machine.image_footprint_form` | theorem | 2.364206 | [inferred] decide: whole-image instruction/ABI metadata reduction |
| `Lz4W.Paths.EWords` | `Lz4W.Paths.E.word247` | theorem | 2.360697 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Machine.ABI` | `Lz4W.Machine.image_formABI` | theorem | 2.345282 | [inferred] decide: whole-image instruction/ABI metadata reduction |
| `Lz4W.Paths.EWords` | `Lz4W.Paths.E.word246` | theorem | 2.337620 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.TMachine` | `Lz4W.Paths.T.ops_word` | theorem | 2.335014 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.EWords` | `Lz4W.Paths.E.word248` | theorem | 2.287089 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.RWords` | `Lz4W.Paths.R.dist_cmp_word` | theorem | 2.217770 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.RFinal` | `Lz4W.Paths.R.success_word` | theorem | 2.200288 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.RWords` | `Lz4W.Paths.R.dist_branch_word` | theorem | 2.189877 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.EWords` | `Lz4W.Paths.E.word245` | theorem | 2.144753 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.RFinal` | `Lz4W.Paths.R.success_ret_word` | theorem | 2.131948 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.WMachine` | `Lz4W.Paths.W.code_word` | theorem | 2.124161 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.RWords` | `Lz4W.Paths.R.lit_cmp_word` | theorem | 2.102834 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.EWords` | `Lz4W.Paths.E.word235` | theorem | 2.088524 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.EWords` | `Lz4W.Paths.E.word234` | theorem | 2.071415 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.RWords` | `Lz4W.Paths.R.dist_sub_word` | theorem | 2.066295 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Machine.Refusal` | `Lz4W.Machine.fail_ret_word` | theorem | 2.056501 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Machine.Refusal` | `Lz4W.Machine.fail_word` | theorem | 2.033884 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.RWords` | `Lz4W.Paths.R.end_cmp_word` | theorem | 1.992951 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.RWords` | `Lz4W.Paths.R.lit_branch_word` | theorem | 1.989886 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.RWords` | `Lz4W.Paths.R.end_branch_word` | theorem | 1.977142 | [inferred] decide/concrete fact: filtered instruction-list prefix and repeated decoding |
| `Lz4W.Paths.TLoops` | `Lz4W.Paths.T.chunk_loop._unary` | theorem | 1.912297 | [inferred] recursive simulation loop; proof-term and arithmetic checking |

[observed] The top three were inspected with `InspectTerms.lean`; raw sketches
and all referenced constant names are in `lz4-inspect.log`:

- [observed] `program_contract._proof_1_1` is an `of_decide_eq_true` application
  ending in `Eq.refl Bool true`. Its type is `ProgramContract program`.
  `ProgramContract` includes `p.validate = .ok ()`, entry shape, input/padding
  constants and four layout checks (`FragmentV1Relation.lean:158`).
  [inferred] Conversion checking must evaluate that complete frozen-program
  decider; proof storage is tiny, but the reduction working state is large.
  [observed] `Program.validate` (`FragmentV1Check.lean:179`) traverses every
  function, runs `checkStmt` through every branch with expression/type/frame
  lookups, and recursively traverses the call graph for each function.
  `checkDAG` keeps a cycle-detection path rather than a memoized visited set.
  [inferred] List/record construction, name lookup and repeated static checks
  are forced by conversion. Their individual time/heap shares were not measured.
- [observed] `insert_halves` applies bit-vector extensionality. Its source
  creates `∀ j : Fin 128` and uses `simp [Fin.forall_fin_succ, insertLane]`.
  [inferred] The kernel checks a large finite-case simp-generated term and
  symbolic shift/mask equalities, rather than an image literal calculation.
- [observed] `resume_step_non_token` introduces a stability lemma, cases on the
  abstract phase and unfolds `Abstract.walk` / `Abstract.step` through `simp`.
  [inferred] Its cost is repeated reduction and checking of those case terms;
  it is source-specification work, reusable across word images.

[observed] The actionable image-side term is `Image.instructions`, defined as
`words.filterMap Arm64.decode` (`Image.lean:265`). `E.word249` is proved by
`decide` over `instructions[249]?`. It takes 2.375 s, versus 2.520 s for the
whole-image `decodes` theorem. E's 39 individual lookup facts total 31.884 s;
median costs rise from 0.411 s at indices 0–49 to 2.287 s at 200–249, a
5.57× rise (`lz4-index-cost.json`).

[inferred] A late `filterMap` lookup must decode the preceding words to know
which survive. Separate lookup proofs repeat that prefix computation. This
is a concrete source of superlinear aggregate work, not just large proof size.

[observed] No layout top-30 declaration table is available because its
project environment has not been compiled. The LZ4 table is complete for
its measured closure; it is not substituted for the lexer.

## Q4. Memory

[observed] The sampled driver baseline before target import is 0.587 GB,
and the post-import plateau is 1.258 GB in the import-only run. Thus about
0.672 GB is additional target-closure/import state in that driver.
The import-only peak is 1.259 GB; library-only replay is 1.471 GB;
project replay is 65.112 GB; stock fresh replay is 64.620 GB. The direct
image-module replay is 3.378 GB. The project event trace attributes the large
jump to `ZContract`'s `program_contract._proof_1_1` (sampled at 65.046 GB).
Its olean is approximately 6 KB. The cold elaboration of this same module
peaked at 63.922 GB and took 177 s.

[observed] Later project declarations continue to show about 65 GB RSS, while
replaying those image modules without the contract stays at 3.378 GB.
[inferred] Later high RSS is retained process memory; it does not establish
that each later declaration independently requires 65 GB. Live heap objects
and allocator internals were not measured. Import/storage alone does not
explain the peak; reduction of the frozen-program contract does.

[observed] The cold LZ4-word build peaks at 3.631 GB, while fresh replay peaks
at 64.620 GB. [inferred] Elaboration loads already-built imported evidence;
fresh replay reduces the imported frozen-program contract again. A small
build peak therefore does not predict a small full-closure replay peak.

[observed] Layout project import-only RSS and replay peak are unmeasured.
The standalone library baseline covers only toolchain state.

## Q5. The marginal image

[inferred] The layout cache boundary concerns another layout of the **same**
dscan source. Source completion, generic lowering, fixed predecessor proofs
and the universal `Layout.Dscan.headline` can be cached. The new words/map,
hints, literal reductions, applied theorem and integration pins remain per
image. This is not a claim about a new source program or arbitrary optimization.

[inferred] For an analogous 250-word LZ4 image of the same specification:
**176.12 kernel s / 186.60 command s / 3.38 GB** at the measured conservative
module boundary. With finer declaration-level reuse (or lifting unchanged
generic helpers out of mixed modules), the estimate is **156.83 kernel s**,
approximately **160–187 s end to end**, using the conservative measured RSS estimate **3.38 GB** (import floor 1.26 GB). The ideal
declaration-level kernel estimate is **37.9%** of today's 413.61 s fresh wall clock; the broader
measured command is **45.1%**. Measured memory is **5.2%** of fresh peak under
this conservative boundary, a roughly **19×** reduction. The measured broader
slice includes reusable mathematical helpers; no proof-production cost is
included and an arbitrary next image may have a different proof shape.

[observed] The finer image-dependency selection was also replayed directly:
**159.527 kernel s / 170.003 command s /
2.466 GB**, 1,982 kernel additions. [inferred] For an analogous
next image with these unchanged cached dependencies, that is
**41.1%** of the measured full-fresh wall clock and
**3.8%** of its peak RSS. The broader module-boundary
measurement above remains useful when declaration-level caching is unavailable.

[observed] `dependence.py` follows the target's stored constant references.
The LZ4 headline reaches 4,020 constants in this project-side graph and does
not reach the frozen lexer contract auxiliary. This graph is evidence of
import pollution; it is not a new verification algorithm or trust policy.

[observed] Layout marginal seconds, RSS and share of full fresh cost are
unmeasured. [inferred] The LZ4 estimate does not justify a numerical lexer
estimate: its literal checks, image size and imported closure differ.

## Q6. Levers, priced only

[inferred] These are experiment prices, not measured speedups. Alternatives
that remove the same repeated work must not have their factors multiplied.
Lexer-specific factors are unpriced because its image replay is unavailable.

| Lever | Expected marginal effect, LZ4 | Measurement basis |
|---|---|---|
| Materialize a decoded literal table and prove its correspondence once per image; reuse lookup facts | 1.4–2× faster | Word modules account for 65.1 s; E alone repeats 31.9 s of lookups |
| One traversal/reflection result for instruction lookup/static metadata, then project the facts | 1.5–3× faster, alternative to the preceding lever | A full decode theorem takes 2.52 s; sharing must also cover non-Word simulation/static facts to exceed 2× |
| Four independent module-replay workers with a checked dependency schedule | 2–3× faster, up to 4× aggregate RSS | Weighted module DAG: 156.8 s serial, ideal four-worker schedule 48.9 s, critical path 45.9 s |
| Load a thinner cached kernel environment / avoid unrelated imports | 1.1–1.5× less memory; about 1.0–1.1× faster | 1.26 GB import floor, 3.38 GB replay peak; import itself is small versus 157 s checking |

[inferred] Packing literal words/decoded fields into kernel-friendly `Nat`
operations or smaller indexed chunks is a candidate implementation of the
first two levers. Packing alone while preserving repeated `filterMap` prefix
traversal does not remove the measured repetition. Smaller proof chunks alone
are not a promising LZ4 time lever: these facts are already separate kernel
additions. Generic pattern-proof tuning would save once-only work, not the
ideal marginal image.

[observed] The `*Words` modules contribute 65.077 s;
`SInstructions` contributes another 17.708 s. [inferred] Removing all work in
just those modules would cap the speedup at about 2.1×, so larger estimates
require eliminating repeated reductions elsewhere as well. `parallel.py`
models the measured image-dependent module weights on the source-import DAG:
1/2/4 workers give 156.83/84.05/48.92 s before overhead, with a 45.88 s
critical path. The 2–3× price discounts that ideal 3.21× four-worker schedule
for repeated imports, cached insertion and scheduling.

## Exact commands, load and reproducibility

[observed] All rows use this literal harness form, from repository root:
`python3 showcase/checking/measure.py TAG PACKAGE [--cold] [--gb GB] -- ARGS`.
The harness changes cwd to PACKAGE, sets both thread variables, and runs
`python3 /Users/ccheever/projects/laser-lanes/_orch/lean-guard.py /Users/ccheever/projects/laser-lanes/sc-cc0/raw/cc0/TAG.log /usr/bin/time -l` around its
inner status/RSS recorder and ARGS. Absolute executed argv are in each JSON.

```sh
python3 showcase/checking/measure.py build-validator validator --cold -- lake --no-cache build
python3 showcase/checking/measure.py build-validator-90 validator --cold --gb 90 -- lake --no-cache build
python3 showcase/checking/build-chain.py validator-lz4 validator-lz4w
python3 showcase/checking/profile-target.py lz4 validator-lz4w Lz4W.Headline --resume --deadline 2026-11-02T13:25:00+00:00
python3 showcase/checking/measure.py lz4-deps validator-lz4w -- lake env lean --run ../showcase/checking/ReplayProfile.lean Lz4W.Headline deps ../raw/cc0/lz4-deps.tsv
python3 showcase/checking/measure.py lz4-inspect validator-lz4w -- lake env lean --run ../showcase/checking/InspectTerms.lean Lz4W.Headline LaserFragment.program_contract._proof_1_1 Lz4W.Paths.P.insert_halves Lz4W.Paths.E.resume_step_non_token
CC0_DEADLINE_UTC=2026-11-02T13:25:00+00:00 python3 showcase/checking/measure.py base-warm-after-cache validator --gb 90 -- lake --no-cache build
CC0_DEADLINE_UTC=2026-11-02T13:25:00+00:00 python3 showcase/checking/build-chain.py validator-s4homes validator-s4shape validator-s4v2r validator-inline validator-promote validator-clean validator-tune validator-shape validator-dscan validator-layout
python3 showcase/checking/profile-toolchain.py layout validator-layout Layout.Dscan.Integration.Axioms --seconds 180
python3 showcase/checking/measure.py lz4-marginal validator-lz4w --gb 32.0 --seconds 475.576694 -- lake env lean --run ../showcase/checking/ReplayProfile.lean Lz4W.Headline select:../raw/cc0/lz4-marginal.selection ../raw/cc0/lz4-marginal.tsv
python3 showcase/checking/measure.py lz4-fixed validator-lz4w --gb 90.0 --seconds 305.254971 -- lake env lean --run ../showcase/checking/ReplayProfile.lean Lz4W.Headline select:../raw/cc0/lz4-fixed.selection ../raw/cc0/lz4-fixed.tsv
python3 showcase/checking/analyze.py
python3 showcase/checking/dependence.py lz4
python3 showcase/checking/parallel.py lz4 Lz4W.Headline
```

[observed] Expanded LZ4 measurement rows (the program is
`lake env lean --run ../showcase/checking/ReplayProfile.lean`; output is
`../raw/cc0/TAG.tsv`; package is validator-lz4w):

| Tag | Program target / mode or exact checker arguments | GB limit | Start uptime |
|---|---|---:|---|
| `lz4-import` | `env lean --run ../showcase/checking/ReplayProfile.lean Lz4W.Headline import ../raw/cc0/lz4-import.tsv` | 32 | 1:49  8 users, load averages: 4.87 5.23 4.45 |
| `lz4-image` | `env lean --run ../showcase/checking/ReplayProfile.lean Lz4W.Headline select:../showcase/checking/lz4-image.selection ../raw/cc0/lz4-image.tsv` | 32.0 | 1:51  8 users, load averages: 2.59 4.28 4.18 |
| `lz4-project` | `env lean --run ../showcase/checking/ReplayProfile.lean Lz4W.Headline project ../raw/cc0/lz4-project.tsv` | 90.0 | 1:54  8 users, load averages: 3.47 3.87 4.02 |
| `lz4-libraries` | `env lean --run ../showcase/checking/ReplayProfile.lean @../raw/cc0/lz4-toolchain.txt fresh ../raw/cc0/lz4-libraries.tsv` | 90.0 | 2:01  8 users, load averages: 3.21 3.43 3.74 |
| `lz4-fresh` | `env leanchecker --fresh Lz4W.Headline` | 90.0 | 2:01  8 users, load averages: 2.79 3.29 3.67 |
| `lz4-deps` | `env lean --run ../showcase/checking/ReplayProfile.lean Lz4W.Headline deps ../raw/cc0/lz4-deps.tsv` | 32 | 2:11  8 users, load averages: 2.93 3.28 3.50 |
| `lz4-inspect` | `env lean --run ../showcase/checking/InspectTerms.lean Lz4W.Headline LaserFragment.program_contract._proof_1_1 Lz4W.Paths.P.insert_halves Lz4W.Paths.E.resume_step_non_token` | 32 | 2:12  8 users, load averages: 2.45 3.15 3.45 |
| `lz4-checker-help` | `env leanchecker --help` | 32.0 | 2:08  8 users, load averages: 2.75 3.22 3.51 |

[observed] Validation: profiler fresh/cached smoke checks passed;
LZ4 cold defaults and stock fresh replay passed. Python scripts are syntax
checked with `compile()` without writing global bytecode caches. Real-index staging is blocked by the sandbox: Git cannot create
`/Users/ccheever/projects/laser/.git/worktrees/sc-cc0/index.lock`.
`npm run check` passed against a temporary index containing the new files:
all checks passed in 5.38 s (caps, 22/22 regression tests, issue format,
133 LLP docs and 9,509 references). `caps-preflight.json` records the exact
command/environment. The real index still needs staging by the orchestrator;
no commit is made. The final gate result is recorded below.

## Measurement load ledger

[observed] Exact start-time `uptime` for every measurement, including failed
and censored runs. Commands are identified by tag above and in `TAG.json`;
end-time uptime and full argv remain in raw metadata. Status 0 is actual
command success, independent of time-l's denied sysctl.

| Tag | UTC start | Command s / status | Peak GB | Start uptime |
|---|---|---:|---:|---|
| `base-warm-after-cache` | 2026-11-02T10:12:55.402899+00:00 | 2249.999 / 0 | 22.803 | 2:12  8 users, load averages: 2.39 3.00 3.37 |
| `build-validator-90` | 2026-11-02T08:36:58.855552+00:00 | censored/running / 143 | 63.922 | 0:36  8 users, load averages: 1.87 2.44 2.47 |
| `build-validator-lz4` | 2026-11-02T09:41:31.570472+00:00 | 10.503 / 0 | 4.066 | 1:41  8 users, load averages: 2.32 4.06 3.73 |
| `build-validator-lz4w` | 2026-11-02T09:41:42.335207+00:00 | 409.970 / 0 | 3.631 | 1:41  8 users, load averages: 2.34 4.01 3.72 |
| `build-validator-s4homes` | 2026-11-02T10:50:26.722078+00:00 | 4167.194 / 0 | 25.440 | 2:50  8 users, load averages: 3.33 3.41 3.31 |
| `build-validator-s4shape` | 2026-11-02T11:59:54.312090+00:00 | 3789.271 / 0 | 25.029 | 3:59  8 users, load averages: 3.47 3.76 4.24 |
| `build-validator-s4v2r` | 2026-11-02T13:03:04.143838+00:00 | >721.675 / censored | 24.584 | 5:03  8 users, load averages: 3.21 5.39 5.14 |
| `build-validator` | 2026-11-02T08:30:55.213561+00:00 | censored/running / 137 | 32.028 | 0:30  8 users, load averages: 3.28 3.46 2.69 |
| `layout-libraries-source` | 2026-11-02T13:16:06.261998+00:00 | 57.860 / 0 | 2.078 | 5:16  8 users, load averages: 2.71 3.34 4.00 |
| `lz4-checker-help` | 2026-11-02T10:08:39.909076+00:00 | 0.838 / 1 | 0.060 | 2:08  8 users, load averages: 2.75 3.22 3.51 |
| `lz4-deps` | 2026-11-02T10:11:39.708110+00:00 | 6.074 / 0 | 1.667 | 2:11  8 users, load averages: 2.93 3.28 3.50 |
| `lz4-fixed` | 2026-11-02T13:19:54.771449+00:00 | 222.547 / 0 | 65.117 | 5:19  8 users, load averages: 3.03 3.08 3.72 |
| `lz4-fresh` | 2026-11-02T10:01:45.987118+00:00 | 413.606 / 0 | 64.620 | 2:01  8 users, load averages: 2.79 3.29 3.67 |
| `lz4-image` | 2026-11-02T09:51:35.145135+00:00 | 186.598 / 0 | 3.378 | 1:51  8 users, load averages: 2.59 4.28 4.18 |
| `lz4-import` | 2026-11-02T09:49:32.747120+00:00 | 3.611 / 0 | 1.259 | 1:49  8 users, load averages: 4.87 5.23 4.45 |
| `lz4-inspect` | 2026-11-02T10:12:01.109555+00:00 | 2.354 / 0 | 1.555 | 2:12  8 users, load averages: 2.45 3.15 3.45 |
| `lz4-libraries` | 2026-11-02T10:01:00.029186+00:00 | 45.690 / 0 | 1.471 | 2:01  8 users, load averages: 3.21 3.43 3.74 |
| `lz4-marginal` | 2026-11-02T13:17:04.448651+00:00 | 170.003 / 0 | 2.466 | 5:17  8 users, load averages: 2.78 3.25 3.92 |
| `lz4-project` | 2026-11-02T09:54:42.287531+00:00 | 377.271 / 0 | 65.112 | 1:54  8 users, load averages: 3.47 3.87 4.02 |
| `profiler-cached-smoke` | 2026-11-02T09:41:18.236194+00:00 | 2.815 / 0 | 1.376 | 1:41  8 users, load averages: 2.43 4.17 3.77 |
| `profiler-smoke-2` | 2026-11-02T09:40:41.819903+00:00 | 2.884 / 0 | 1.374 | 1:40  8 users, load averages: 3.25 4.51 3.87 |
| `profiler-smoke` | 2026-11-02T09:39:38.657948+00:00 | 0.866 / 1 | 1.367 | 1:39  8 users, load averages: 5.09 4.99 3.97 |

[observed] The serial build was stopped at 13:15:05 UTC for the final
replays. S4V2R's durable last sample bounds command time at >721.675 s and
RSS at 24.584 GB; its inner wait4 recorder was interrupted. The sampled
Lean/Lake PIDs were verified gone before starting another measurement.
No Lean process remains from this lane.

[observed] Supplemental exact command:

```sh
python3 showcase/checking/measure.py lz4-fixed-hygienic validator-lz4w --seconds 30 -- lake env lean --run ../showcase/checking/ReplayProfile.lean Lz4W.Headline select:../raw/cc0/lz4-fixed-hygienic.selection ../raw/cc0/lz4-fixed-hygienic.tsv
```

[observed] Supplement start uptime: `5:26  8 users, load averages: 1.90 2.58 3.27`; UTC `2026-11-02T13:26:10.711524+00:00`.

[observed] Final `npm run check` passed (exit 0, 5.405 s)
with every new file included via the temporary index. Real
`git add showcase/checking/` failed with exit 128: the sandbox denies
`/Users/ccheever/projects/laser/.git/worktrees/sc-cc0/index.lock`.
No commit was made. The orchestrator must stage the delivered directory in
its writable Git context. Exact gate environment/command:

```sh
GIT_INDEX_FILE=/Users/ccheever/projects/laser-lanes/sc-cc0/raw/cc0/check.index GIT_OBJECT_DIRECTORY=/Users/ccheever/projects/laser-lanes/sc-cc0/raw/cc0/check-objects GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects npm run check
```
