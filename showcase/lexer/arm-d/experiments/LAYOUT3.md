# Block layout on dscan: historical experiment, v2 now proved

**Status:** [observed] v2 proof and integration supersede the original unproved status; v1 remains unproved
**Author:** Codex, lane sc-layout-dscan
**Date:** 2026-11-01 UTC

<!-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — the proved measured v2 layout supersedes the unproved handoff. -->

[observed] **Superseded status (2026-11-01).**
[`Layout/Dscan/Proved.lean`](../../../../validator-layout/Layout/Dscan/Proved.lean)
now proves both the universal checker headline and the closed v2 refinement,
with standard axioms only. S6 and `laser audit layout` bind the proved
constant to the [`image/layout/`](../image/layout/README.md) export. A separate,
recorded comparison (`validator-layout/Layout/Dscan/Integration/NOTES.md`)
shows the export equals the words in the measured v2 binary `dscan-layout2`;
neither audit re-checks that executable.
The [Studio A v2 record](../../bench/recorded/2026-11-01-studio-a-layout3.md#v2-the-checker-compatible-re-plan)
measures 0.809–0.835× arm (c). The text below retains the original experiment's
status at measurement time; `image/dscan-layout-unproved/` is kept as history.

[observed] The original report below records **v1**, now preserved under
[`image/dscan-layout-unproved/v1/`](../image/dscan-layout-unproved/v1/README.md).
The current handoff and CLI defaults are **v2**, described in the final section.
Use `--v1` for archived data; the historical commands below predate this selector.

[observed] Layout reduces dscan's elapsed time by **16.91–19.62% on dev**
and **17.94–18.65% on held-out**, across two interleaved sessions. The new
image takes **0.802–0.819× arm (c)**. These are session medians on shared
Studio B, not confidence intervals or official Studio A results. Sources:
[`raw/layout3/results.json`](raw/layout3/results.json) and
`raw/layout3/session-{1,2}.jsonl`.

[inferred] This is sufficient measurement evidence to hand the words and
map to the funded proof lane and orchestrator for proof work and Studio A
timing. It does not establish a layout refinement theorem or a hardware
explanation for the elapsed reduction.

## Boundary and construction

[observed] Read [LAYOUT2.md](LAYOUT2.md), [PMU.md](PMU.md), [DSCAN.md](DSCAN.md),
the supplied planner/checking tools, and `validator-layout/PILOT.md`.
The `llp-orient` scope is Compiler/measurement. Foundation is empty; the
root and governing program remain Draft in current. Applicable boundaries
are [LLP 0002.003 §3.3](../../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary),
[§3.6](../../../../llp/0002.003-validated-native-backend.rfc.md#36-benchmark-discipline)
and [§11.8](../../../../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route).
The input image and its integration are recorded in
[LLP 0002.003.001 §§7.14–7.15](../../../../llp/0002.003.001-s4-search-record.research.md#714-the-direct-scan-image-proved).
No governing design change or skill handoff is needed.

[observed] Input: the tracked `image/dscan/lexer-image.words`, cross-checked
against its JSON, **6,105 words / 24,420 bytes**, with a contiguous
**4,423-word code prefix**. The output has **5,948 words / 23,792 bytes**,
with **4,266 code words**. SHA-256s below hash all little-endian words,
including the full pool and padding, rather than the textual export:

| Image | Word-payload SHA-256 |
|---|---|
| dscan input | `15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806` |
| dscan-layout output, UNPROVED | `2b1b38e8147741a42ee72152fb109e4d3f5b09f032a14fe66e081fd00b5a816c` |

[observed] [layout3.py](layout3.py) disassembles the exact words, labels every
original instruction, and first reassembles a **byte-identical full image**.
The 940-block partition splits at direct branch/call targets and after
control instructions. Instrumentation counts every block on
**dev-accepted.cat only**, with the contract's 64 LF padding bytes, saving
scratch registers and NZCV around probes. The instrumented image is never
timed. Its spans match arm (c) on that dev input.

[observed] The unchanged `layout_function` from
`raw/pmu/experiments.py` performs LAYOUT2's greedy frequency-ordered chain
joins: entry chain first, then chains ordered by summed visits. Its source
is pinned and copied to `raw/layout3/planner.source.txt`. Every edge weight
resolves by flow conservation: **zero estimates**. Calls have an edge to
their return continuation; their separately relocated call targets remain
unchanged logically.

[inferred] Unlike LAYOUT2's per-function invocation, this invokes that same
planner once over the **whole image CFG**. Dscan's late LF and quote blocks
branch back into the original function intervals; using one CFG handles
them without assuming physical intervals are complete functions. Function
blocks can intermix. Only the permitted layout transformations are made;
no function-order or alignment restriction is added.

[observed] **179 unconditional jumps are deleted, 22 inserted, and 121
conditions complemented**. The other 618 blocks use `unchanged` terminator
edits, which still relocate control targets. No alignment, register
allocation, cloning, scheduling, scalar/vector substitution or instruction
form is added. Ordinary instructions are emitted as their original words.
Call targets and return continuations are checked at their mapped addresses.
Frame size/alignment remain **25,904 / 16 bytes**.

[observed] The non-branch instruction multiset is identical: **3,571
instructions**, with the sole ADR compared by register and named data target,
as in LAYOUT2's labeled assembly comparison. All other non-branch words
remain bit-identical. Branch displacements and the ADR's PC-relative
immediate are re-encoded for their mapped targets. The ADR moves from word
2,337 to 3,270 and still addresses the same threshold bytes.

[observed] The **complete 6,728-byte suffix** is byte-identical: 6,416 gap
bytes, the 309-byte threshold, and its three trailing padding bytes. It
starts at byte **17,692 → 17,064**; the threshold starts at
**24,108 → 23,480**. Thus pool/padding contents and internal offsets are
unchanged, while their absolute offsets move with the 628-byte shorter code,
as in LAYOUT2. The 17 zero/UDF words inside the old code prefix are also
retained, with zero dev visits.

## Checks

[observed] [layout3_check.py](layout3_check.py) checks the actual old/new
words independently of assembly strings or profile weights. It verifies
both partitions, the permutation/inverse, every retained body's sequence,
conditional operands and both successors, complemented predicates, inserted
and deleted jumps, calls/return continuations, returns, ADR targets and
suffix/pool metadata. **All 940 blocks pass.** It also checks each complete
image occurs exactly once in its executable. The ordinary arm-d adapter
checks the symbol/section extent, file bytes and actual loaded image before
each invocation. Source: `raw/layout3/artifact-checks.json`.

[observed] Final binaries are span-equal to arm (c) on **310 dev + 310
held-out files**, and on **all four concatenations** (`dev.cat`,
`dev-accepted.cat`, `heldout.cat`, `heldout-accepted.cat`): **624 inputs,
zero differing files or execution failures**, for both dscan images.
Both images also pass **32/32 expected projected goldens**; all three arms
have identical spans on those 32 fixtures. Sources: `equal-{dev,heldout}.log`,
`equal-{dev,heldout}-cats.log`, `equal-goldens.log`, and `goldens-*.log` under
`raw/layout3/`. `binaries.json` binds all checks and timings to their hashes.

[observed] **The existing structural `Layout.check` REJECTS.** A single
guarded Lean evaluation of this checkout's `Certificate.lean` and
`Checker.lean` reports `(partitions, check) = (true, false)`. Failing blocks
are **927 and 932**, containing the input's **17 zero words / UDF #0** at
old word **4,359** and **4,376–4,391**. The pinned ISA decoder returns `none`
for those words; the structural checker demands decoding even in these
unvisited filler blocks. Both failing blocks are `insertJump` edits: each
keeps its `udf` words and adds a `b` to the old fallthrough (blocks 928 and
933), reachable only by falling through `udf`. An identity map fails the same
way, since the words are already in the proved input. All other **938 blocks** pass; **NEON and the
relocated ADR are accepted**. Nothing was changed to turn this into an
acceptance. Sources: `structural-output.log`, `structural-guard.log`, and
`Check.source.txt` under raw/layout3.

[observed] That checker run took **4.3 seconds, peak RSS 0.79 GB**, inside
`validator-layout/`, with one Lean process, `LAKE_JOBS=1`,
`LEAN_NUM_THREADS=1`, a 30-GB guard and Lean `-M 28000 -j 1`. It used matching
warm Arm64 dependencies read-only from the main checkout; every Arm64 source
was compared first. This was **evaluation, not kernel acceptance or a
semantic proof**. No validator source, audit, receipt or proved selection
was changed.

## Studio B timings

[observed] Unchanged `bench/run.mjs`: **nine rotating rounds, 50 timed calls
per process, five warmups, batch one, `--unofficial`**. Each session has
three arms and both accepted concatenations. Session 2 reverses session 1's
initial arm order. All **108/108 final rows** pass, have matching output
counts, and use the pinned binaries. No build, verification, instrumentation
or Lean work from this lane overlaps either final session.

| Session | Input | arm (c), ms | dscan, ms | Layout, ms | dscan / c | Layout / c | Layout / dscan | Reduction |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | dev | 2.8830 | 2.8768 | 2.3123 | 0.998 | 0.802 | 0.804 | 19.62% |
| 1 | held-out | 2.0374 | 2.0518 | 1.6691 | 1.007 | 0.819 | 0.813 | 18.65% |
| 2, reversed | dev | 2.8786 | 2.8203 | 2.3435 | 0.980 | 0.814 | 0.831 | 16.91% |
| 2, reversed | held-out | 2.0183 | 1.9783 | 1.6234 | 0.980 | 0.804 | 0.821 | 17.94% |

[observed] Cells are medians of nine process medians. Median same-round
layout/dscan ratios are **0.796 / 0.822** for session 1 dev/held-out and
**0.818 / 0.810** for session 2. All min–max process medians remain in
`results.json`; for example session 2 dev layout spans **2.236–3.128 ms**.
The two sessions' one-minute loads range **3.95–4.22** and **3.80–6.77**.
These shared-machine ranges do not establish confidence bounds.

[observed] The timed inputs consume all **1,451,061 / 1,094,188 bytes**,
with **259,741 / 177,951 tokens**, zero refusals, for dev/held-out.
Accepted-concatenation SHA-256s:
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b` /
`52e1f1ad3e671f3bc1e50a6eab5882ab43dde7f56d48943dc5537c2d826d24b2`.
All four concatenations and both 310-file inventories are pinned in
`corpus-pins.json`. No held-out input contributed to the profile or a layout
choice; the image and map were frozen before held-out validation or timing.

[observed] Software-flow reconstruction on the dev profile gives
**63,064,181 → 60,965,524** instructions (3.33% fewer), and
**8,008,641 → 1,884,372** taken direct branches (76.47% fewer),
excluding unchanged calls/returns from the branch totals. The instruction
delta consists entirely of unconditional jumps. Source:
`layout-accounting.json` and `dev-counts.json`.

[inferred] This is consistent with PMU/LAYOUT2's layout result. It is not a
measured change in mispredictions, fetch redirections or pipeline stalls;
no hardware counters were collected here. Studio A must establish the
official endpoint.

[observed] Machine: `macstudio-charlie-apt101-b`, Darwin 27.0.0 Arm64.
Tools: rustc 1.99.1, Apple clang 21.0.0, Node 26.11.1, Python 3.9.6.
Session 1 starts **15:02:29.817–15:02:37.469 UTC**; session 2 starts
**15:02:40.232–15:02:47.891 UTC**. Each last call completes within a second
of the last recorded process start. The initial `date -u` was
**14:52:31 UTC**, before work, against a **17:55 UTC** cutoff.

## Block-map format and tracked handoff

[observed] Final artifacts are copied to
[`image/dscan-layout-unproved/`](../image/dscan-layout-unproved/README.md):
`lexer-image.words`, `block-map.json`, and `SHA256SUMS`. The map is the proof
checker input, not an assembly listing. Every address/count below uses
**32-bit word indices relative to image byte zero**; multiply by four for
byte offsets. The payload hashes above bind the old/new images including
their suffixes.

| Field | Meaning |
|---|---|
| `format`, `status`, `addressUnit` | `laser-layout-map-v1`, `UNPROVED`, `word32` |
| `oldSha256`, `newSha256` | SHA-256s of complete little-endian word payloads |
| `oldCodeWords`, `newCodeWords` | Prefix lengths, 4,423 / 4,266 |
| `oldEntry`, `newEntry` | Entry word indices, both zero |
| `blocks` | Old-address-order array, IDs 0 through 939 |
| `id`, `oldStart`, `words`, `newStart`, `edit` | Stable old block ID; old start/count; new start; terminator edit |
| `order` | Permutation of IDs in new physical order |
| `positions` | Inverse permutation: `order[positions[id]] = id` |
| `terminatorBefore`, `terminatorAfter`, `visits` | Diagnostic original/emitted terminator text and dev visits; excluded from correctness premises |

[observed] The four normative block fields map directly to
`Layout.Block ⟨oldStart, words, newStart, edit⟩`. `edit` is one of
`unchanged`, `complement`, `deleteJump`, `insertJump`. The new length is
respectively `words`, `words`, `words-1`, `words+1`. Deleting a lone jump
can produce a zero-length new block, whose address equals its continuation;
41 blocks do. `newStart` is therefore not a unique key: look blocks up by
`oldStart` or by walking `order`, never through a `newStart` dictionary.
An inserted jump follows the retained original terminator and carries the
old fallthrough; a complement swaps the condition and fallthrough successors.
New partitions cover the new prefix without gaps. The suffix maps by
preserving byte offset from the end of the code prefix. Instruction-body
order within each block is retained.

[observed] File SHA-256s, distinct from word-payload hashes:

```text
dc58d813641573c81a9e00e8c791d5e7f1437c14e9e6aef54d3861204c8a19c3  lexer-image.words
3fffd9186ca4b94b2c79ae5f44013a4498768c5acf57d3efb87770280a04b508  block-map.json
```

## Reproduction and repository checks

[observed] Run offline from the repository root, with a fresh `raw/layout3/`
output directory; existing evidence/log paths are not overwritten. The
local main checkout supplies corpus files, warm ISA dependencies and its
emitted arm-(c) source. `layout3.py build` compiles the two regular arm-d
harnesses using the **existing explicit unproved experiment path**, with
`RUSTFLAGS='-C target-cpu=native'`. The C control is compiled with the recorded
`-O3 -mcpu=native -ffp-contract=off -fno-strict-aliasing -DLSR_COUNT_ALLOC`
flags and the current common harness. Its Laser sources match this checkout;
generated C/source hashes are in `c-control.json`. Full subprocess commands,
working directories, environments and timestamps are in `commands.jsonl`.
`final-source-pins.json` records the final experiment/checker sources;
`input-pins.json` also preserves the earlier construction-source snapshot.

```sh
export PYTHONDONTWRITEBYTECODE=1
E=showcase/lexer/arm-d/experiments
python3 "$E/layout3.py" prepare
python3 "$E/layout3.py" profile
python3 "$E/layout3.py" layout
python3 "$E/layout3.py" build
python3 "$E/layout3_check.py" artifact
python3 "$E/layout3_check.py" structural
python3 "$E/layout3.py" dev
python3 "$E/layout3.py" heldout
python3 "$E/layout3.py" time --session 1
python3 "$E/layout3.py" time --session 2
python3 "$E/layout3.py" summary
```

[observed] The structural action generates a temporary source by combining
this checkout's checker definitions and the map-bound arrays; it renames it
to `Check.source.txt` afterward to avoid unrelated receipt inventories.
Its exact guarded invocation, from `validator-layout/`, is:

```sh
R=/Users/ccheever/projects/laser-lanes/sc-layout-dscan/showcase/lexer/arm-d/experiments/raw/layout3
LEAN_PATH=/Users/ccheever/projects/laser/validator/.lake/build/lib/lean \
LAKE_JOBS=1 LEAN_NUM_THREADS=1 LEAN_GUARD_GB=30 \
python3 ~/projects/laser-lanes/_orch/lean-guard.py "$R/structural-output.log" \
  lean -M 28000 -j 1 "$R/Check.lean"
```

[observed] Initial failures are retained: compact semicolon assembly failed
the full-image byte comparison before profiling (fixed with bounded include
files); arm (c)'s unsupported `--goldens` call was replaced by a span check;
the old cached C harness lacked `batch`, yielding **18 rejected C rows and
36 successful image rows** in the first timing attempt. That complete attempt
is under `incompatible-c-harness/`. Recompiling the same emitted C with the
current harness fixed the schema, and **all dev/held-out checks were repeated**
before the two final sessions. The actual one-time repair command was
`python3 "$E/layout3.py" control`; fresh builds already include it. No candidate
word or map changed after freezing, including after held-out access.

[observed] All new maintained files and generated text files are at or below
1,500 lines; assembly includes and long disassembly logs are split without
discarding output. The original planner, all validator/proved-image paths,
`build.rs`, audit selections and existing evidence remain unchanged. No
network, remote command, clone, stash, agent or commit was used.

[observed] The repository gate uses the isolated-index/object method from
`validator-dscan/RESPLIT.md`: new files are added to that index, while the
real index remains unchanged. Exact gate commands/results are retained in
`raw/layout3/npm-check.log` and `raw/layout3/gate-command.sh`.

```sh
sh showcase/lexer/arm-d/experiments/raw/layout3/gate-command.sh \
  > showcase/lexer/arm-d/experiments/raw/layout3/npm-check.log 2>&1
```

[observed] **PASS:** seven budget categories; **22/22** caps regressions;
issue formatting; **132 LLP documents / 10,570 references / 14,723 files**,
zero errors and zero unchecked references. The first complete gate took
**11.35 seconds**, 15:08:47–15:08:58 UTC. `git diff --check`, isolated
`git diff --cached --check`, protected-path preservation, Python AST parsing,
frozen/final-source hashes and both delivered file hashes pass. The real
index is byte-identical before/after; the isolated index contains exactly
the seven intended additions. `source-checks.json` records a largest new
text file of **1,200 lines**, with zero cap violations.

## Review fixes

[observed] Two blind reviews
([input](../../../../llp/reviews/0002.003.001-s4-search-record.layout3.review-input.md),
[Sol](../../../../llp/reviews/0002.003.001-s4-search-record.layout3.sol.md),
[Grok](../../../../llp/reviews/0002.003.001-s4-search-record.layout3.grok.md))
each independently re-derived the image as layout-only and the Studio B
ratios as stated. Both found the same checker gap (Medium):
`layout3_check.py` asserted the declared entries but not that the old entry
block sits at the new entry, so a map placing another block first could
pass. Both also found that the tracked hand-off files were outside the check
(Low). The orchestrator fixed both in one round:
- `entry_maps` now requires the old entry block's `newStart` to equal
  `newEntry`, and a built-in regression shows that a shifted entry block is
  rejected;
- `artifact()` now requires the tracked `block-map.json` and
  `lexer-image.words` to equal the checked, timed payload byte for byte.

A deliberately tampered hand-off now fails (exit 1), and the real one
passes (exit 0). Grok's two wording findings, on the `insertJump` filler
blocks and on `newStart` keys, are folded into the text above.

## v2: checker-compatible re-plan

[observed] **Status superseded:** v2 is now the proved `layout` image in
[`Layout/Dscan/Proved.lean`](../../../../validator-layout/Layout/Dscan/Proved.lean),
with S6 and `laser audit layout` receipts. The evaluation-only account below
records the original pre-proof checks; no measurement has been rerun.

[observed] Lane sc-layout-dscan2, 2026-11-01: the frozen
`validator-layout/Layout/Dscan/Checker.lean` permits opaque blocks only with
`edit = unchanged`. Its decoder identifies exactly old words 4,359 and
4,376–4,391. `layout3.py layout --v2` reuses the pinned **dev-only** profile
and flow weights, joins blocks **927→928** and **932→933** before the same
greedy chain joins, then emits the same permitted layout edits. Without
opaque constraints, its complete assembly and accounting equal the original
planner (`raw/layout3/v2/planner-regression.log`). Words and map were frozen
at **15:45:55 UTC**, before held-out checking; neither changed afterward.

[observed] The result differs more than two filler moves. There are **770
changed order positions, 798 changed map rows and 3,644 changed word
positions**. Exactly four edit tags change: blocks **927/932** change
`insertJump→unchanged`; blocks **7/710** change `deleteJump→unchanged`, retaining
jumps that must skip the filler. Counts become **177 deletions, 20 insertions,
121 complements, 622 unchanged**. The dev-weighted instruction reduction is
2,044,317 instead of 2,098,657: 54,340 additional executed jumps. Profile
weights and every original block's extent remain identical. The full
differences are retained in [`differences.json`](raw/layout3/v2/differences.json),
[`map-differences.json`](raw/layout3/v2/map-differences.json) (every changed
field and both permutations/inverses), and
[`word-differences.json`](raw/layout3/v2/word-differences.json) (every word).

[observed] Size remains **5,948 words / 4,266 code words**. The full suffix,
pool offset **23,480**, frame metadata and 3,571 non-branch instructions are
preserved; the relocated ADR moves **3,270→3,289** and retains its data target.
V2's word-payload SHA-256 is
`90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b`.
The handoff root now contains v2 words/map/`SHA256SUMS`; `v1/` preserves the
original words/map/hash files byte for byte. The executable is
`raw/layout3/bin/dscan-layout2`, SHA-256
`6ec55c74d0f9c6bacefd40eb0e111a1354f8956a04053ad8fbe97190d4c62bf8`.

[observed] `layout3_check.py artifact --v2` passes **940/940 blocks**.
Span equality passes **310 dev + 310 held-out files and four concatenations**,
comparing arm (c), original dscan, v1 and v2. Both layouts and original dscan
pass **32/32 projected goldens**, with four-arm span equality on those fixtures.
Sources: `raw/layout3/v2/artifact-checks.json`, `equal-*.log`, `goldens-*.log`.

[observed] Following the design lane's `Layoutpf2Identity.lean` method,
`CheckV1.lean` and `CheckV2.lean` import the **unchanged frozen checker**, supply
literal words/maps, and each contain one `#eval check candidate`. Results:
**v1 `false`, failing blocks `[927, 932]`; v2 `true`, failing blocks `[]`**.
Guard results are **16.9 s / 3.13 GB** and **8.5 s / 3.13 GB**, respectively.
The cached checker's source matches the frozen local source byte for byte.
This is **evaluation evidence only**, with no kernel instance theorem or
refinement claim. No proved package, audit selection or `build.rs` was edited.
The invocations run serially inside `validator-layout/`, with
`LAKE_JOBS=1 LEAN_NUM_THREADS=1 LEAN_GUARD_GB=30`, using:

```sh
python3 ~/projects/laser-lanes/_orch/lean-guard.py "$R/check-v1-output.log" \
  lake env lean -M 28000 -j 1 "$R/CheckV1.lean"
python3 ~/projects/laser-lanes/_orch/lean-guard.py "$R/check-v2-output.log" \
  lake env lean -M 28000 -j 1 "$R/CheckV2.lean"
```

[observed] Here `R` is the absolute `experiments/raw/layout3/v2` path.
`evaluate.py` enforces the v2 invocation's **1,800-second timeout** by terminating
the guard, which kills its recorded child tree. The v1 invocation finished
in 16.9 seconds. Logs, literal probes and exact v2 invocation are under `R`.

[observed] One unofficial **Studio B** session, **15:47:47–15:47:54 UTC**,
rotates arm (c), v1 and v2 for **nine rounds × two inputs**, 50 iterations
and five warmups per row: **54 valid rows, zero failures**, load **2.02–2.11**.
The table reports medians in milliseconds and elapsed-time ratios.

| Input | arm (c) | v1 | v2 | v2/v1 | v2/(c) |
|---|---:|---:|---:|---:|---:|
| dev accepted, 1,451,061 bytes | 2.71613 | 2.23327 | 2.22323 | 0.99550 | 0.81853 |
| held-out accepted, 1,094,188 bytes | 1.92325 | 1.59969 | 1.60325 | 1.00223 | 0.83362 |

[inferred] The layouts tie within this session's variation. Paired-round
median v2/v1 ratios are **0.99870 / 1.00892**; no confidence interval or
hardware explanation is established. Sources: `raw/layout3/v2/results.json`,
`session-1.jsonl`, `environment.json`, `binaries.json`.

[observed] Exact post-freeze check/timing commands from the repository root:

```sh
E=showcase/lexer/arm-d/experiments
export PYTHONDONTWRITEBYTECODE=1
python3 "$E/layout3.py" build --v2
python3 "$E/layout3_check.py" artifact --v2
python3 "$E/layout3.py" dev --v2
python3 "$E/layout3.py" heldout --v2
python3 "$E/layout3.py" time --session 1 --v2
python3 "$E/layout3.py" summary --v2
```

[observed] The repository gate uses a root-scoped isolated index containing
exactly the **11 own changed/new files** (no `validator-layout/` additions).
The exact command and Git shim are saved with its output:

```sh
sh showcase/lexer/arm-d/experiments/raw/layout3/v2/gate-command.sh \
  > showcase/lexer/arm-d/experiments/raw/layout3/v2/npm-check.log 2>&1
```

[observed] **PASS:** seven budget categories, **22/22** caps regressions,
issue formatting, **132 LLP documents / 10,581 references / 14,746 files**,
zero reference errors/unchecked; **11.93 seconds**. Both Git whitespace checks
pass. The real index is unchanged; all protected sources and frozen candidate
hashes match, v1's words/map/hash files equal `HEAD` byte for byte, and every
own text file stays within 1,500 lines. Exact final counts are in
`raw/layout3/v2/npm-check.log`; source/hash checks in `source-checks.json`.
