# Checker experiment A: lexer, equal S3 input

**Status:** Unproved probe; shared Studio B, unofficial
**Author:** Codex, lane sc-ckA-lex, working alone
**Date:** 2026-11-02 UTC (2026-11-01 Pacific)

<!-- @ref LLP 0010.001#4-stages — equal-input stage A probe, before checker proofs. -->

[observed] The best measured variant is **(iii), promotion + forwarding/dead
cleanup + layout**: **19.610 / 19.673 ms**, **7.053 / 7.258× arm (c)**.
The proved laid-out dscan words take **2.251 / 2.232 ms**. Thus the best
augmented fixed-pass row takes **8.712 / 8.814×** their time. The two-pass
pair alone, (iv), takes **9.840 / 9.812×** their time. These are two
session results on dev-accepted.cat, with no official Studio A claim.
Sources: [results.json](raw/cka/results.json), session-1.jsonl and session-2.jsonl.

## Input and fixed passes

[observed] **No input substitution.** All four variants start from the exact
`Validator.S3` / `FragmentV1Alloc.lexerImage` export in
[image/lexer-image.json](../image/lexer-image.json). The complete starting
payload is 17,785 words, SHA-256
`af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9`.
The original and reassembled bytes match exactly. The inline image is not
used as a starting input.

[observed] [cka.py](cka.py) uses the existing allocator and methods from
[promote.py](promote.py), [optimize.py](optimize.py), and
[layout3.py](layout3.py). Its only promotion eligibility adaptation excludes
narrow homes. Stock `promote.allocate` selects **881** slots on S3, including
**108 narrow homes**: it treats their 8-byte initialization stores as virtual
slot definitions, while its rewrite recognizes only 8-byte accesses and leaves
byte/halfword/word accesses in memory. The stock CLI also runs `widehomes`
and `nozero`, which would add two passes beyond this ablation. The experiment
calls `allocate` directly and excludes all narrow homes, retaining the existing
address-taken and indirect-home exclusions. All accesses to selected homes are
asserted to be 8 bytes. Sources: `eligibility.json`, `allocation.json`, and the
allocator's `candidate_slots` / `allocate` implementations. This is a
conservative application of its method, not a claim that the unmodified stock
CLI implements promotion alone on S3.

[observed] One fixed allocation promotes **773** slots, replaces **3,326**
static accesses, and inserts **8** call-save/reload words. Its outputs feed:

1. **(i), `promotion`:** that allocation only; no zeroing-deletion pass.
2. **(ii), `cleanup`:** (i), then at most 12 iterations of existing `forward`
   followed by `dead`; it reaches a fixed point on iteration 5 (six calls).
3. **(iii), `cleanup-layout`:** (ii), then the layout3 planner method.
4. **(iv), `promotion-layout`:** the identical (i), then the same layout method;
   no cleanup.

[observed] Cleanup uses the existing forward/dead implementation verbatim.
`forward` includes copy/constant forwarding, local private-memory forwarding,
constant-branch folding, and its existing immediate/shift simplifications.
No `branch_layout`, call filtering, inlining, widening, zero removal, new
instruction recipe search, alignment search, or NEON substitution is added.
`cleanup-passes.json` records all iterations.

[observed] Layout uses layout3's exact disassembly/round-trip, whole-image
block partition, dev-only block instrumentation, and the unchanged
`layout_function` in tracked `raw/pmu/experiments.py`. It joins chains by
frequency, keeps the entry chain first, orders remaining chains by visits,
removes jumps to the following block, complements conditions when the taken
block becomes fallthrough, and inserts a jump to preserve displaced
fallthrough. Calls retain relocated targets and continuations. Every edge
weight resolves by flow conservation: **zero estimates** in both variants.
Each layout deletes **173** jumps, inserts **24**, complements **134**
conditions, and removes **9,636,301** dynamically executed instructions.
The complete non-control instruction multiset (ADR compared by named target)
and pool/padding suffix are preserved; the entry block stays at offset zero.
Sources: `*-accounting.json`, `*-map.json`, `*-roundtrip*`.

[inferred] These adaptations do not make a proved checker. Differential
agreement and the structural assertions below are experiment evidence;
none establishes equivalence for every contractual input. No new theorem or
receipt is issued, and no proof module or existing receipt is edited.

## Correctness and measurement

[observed] All **16 binaries** (nine ordinary comparison arms plus seven
instrumented image builds) are span-equal on **310 dev files + the accepted
concatenation + 32 goldens = 343 inputs per binary**, with **zero differing
files and zero execution failures**. All seven ordinary and seven counter
image builds also pass **32/32 expected golden projections**. Arm (b) and
arm (c) participate in all span comparisons. Logs:
[equal-dev.log](raw/cka/equal-dev.log), [equal-cat.log](raw/cka/equal-cat.log),
[equal-golden-spans.log](raw/cka/equal-golden-spans.log), `goldens-*.log` and
[checked.json](raw/cka/checked.json). No held-out corpus was used in this lane.

[observed] Host: `macstudio-charlie-apt101-b`, Darwin 27.0.0 arm64.
The unchanged [bench/run.mjs](../../bench/run.mjs) ran **two sequential
interleaved sessions**, nine rotating rounds per session, **50 iterations,
five warmups, batch one, --unofficial**. The second session reverses the
initial arm order. Session 1: **02:12:54.983–02:14:00.752 UTC**, one-minute
load **2.899–4.333**. Session 2: **02:14:52.353–02:15:56.410 UTC**, load
**1.771–2.036**. All **162/162 rows** pass the harness and summary checks;
each consumes **1,451,061 bytes**, emits **259,741 tokens**, and reports
**zero refusals**. Input SHA-256:
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.

[observed] Each cell is the median of nine round medians, then the range of
those nine medians, in ms. Ratios divide by the same session's arm (c).
These ranges are observed variation, not confidence intervals. Neither
session nor any row is excluded.

| Image | Session 1 ms [min–max] | × c | Session 2 ms [min–max] | × c |
|---|---:|---:|---:|---:|
| Starting S3 lowered | 30.230 [29.867–32.311] | 10.872 | 30.090 [29.751–30.552] | 11.102 |
| (i) Promotion | 22.639 [22.301–23.964] | 8.142 | 22.584 [22.261–22.644] | 8.332 |
| (ii) Promotion + cleanup | 20.102 [19.896–20.365] | 7.229 | 20.202 [19.962–20.995] | 7.453 |
| (iii) Promotion + cleanup + layout | 19.610 [19.490–19.908] | 7.053 | 19.673 [19.525–19.962] | 7.258 |
| (iv) Promotion + layout | 22.149 [21.845–23.364] | 7.966 | 21.902 [21.820–22.222] | 8.081 |
| Proved shape words | 3.874 [3.793–4.136] | 1.393 | 3.845 [3.797–3.943] | 1.418 |
| Proved laid-out dscan words | 2.251 [2.207–2.374] | 0.810 | 2.232 [2.203–2.348] | 0.824 |
| Arm (b) | 1.449 [1.436–1.563] | 0.521 | 1.450 [1.412–1.475] | 0.535 |
| Arm (c), clang -O3 | 2.781 [2.740–2.927] | 1.000 | 2.710 [2.676–2.742] | 1.000 |

[observed] Static image sizes and original-image instruction counts on the
same dev accepted concatenation follow. Counts sum exact block visits times
original block lengths; probe instructions and adapter/harness work are
excluded. Counters preserve scratch registers/NZCV and use LF padding; they
are checked for equality but never timed. Arm (b)/(c) executed-instruction
counts were not collected.

| Image | Total / code words | Executed instructions |
|---|---:|---:|
| s3 | 17,785 / 17,707 | 650,328,387 |
| promotion | 17,793 / 17,715 | 650,361,627 |
| cleanup | 14,005 / 13,927 | 537,326,495 |
| cleanup-layout | 13,856 / 13,778 | 527,690,194 |
| promotion-layout | 17,644 / 17,566 | 640,725,326 |
| shape | 6,105 / 4,359 | 86,028,506 |
| layout | 5,948 / 4,266 | 61,019,864 |

[observed] Per-pass elapsed reductions use the immediately preceding equal
input row. Instruction deltas compare the independently instrumented images.

| Comparison | Session 1 reduction | Session 2 reduction | Executed instructions removed |
|---|---:|---:|---:|
| S3 → (i), promotion | 25.11% | 24.94% | −33,240 (extra spills) |
| (i) → (ii), forwarding/dead | 11.21% | 10.55% | 113,035,132 |
| (ii) → (iii), layout | 2.45% | 2.62% | 9,636,301 |
| (i) → (iv), layout without cleanup | 2.16% | 3.02% | 9,636,301 |
| S3 → (iii), cumulative | 35.13% | 34.62% | 122,638,193 |

[inferred] Promotion's ~25% elapsed gain with essentially unchanged executed
instruction count is consistent with replacing private memory traffic by
register moves. These measurements do not isolate a hardware cause. Cleanup
and layout remain separate, smaller gains on this lowered input.

## Existing route-(b) records: what the fixed passes can express

[observed] This table is computed **only from existing Studio A records**,
not from this lane's timings. Incremental reductions use source and target
medians within each original dev session; rows from different dates are not
divided to invent a causal per-pass gain. The shape record's previously
excluded `a-dev-1` remains excluded. Exact source filenames, SHA-256s,
session medians, and calculations are in
[historical-gains.json](raw/cka/historical-gains.json).

| Recorded transition | Result × c, dev | Incremental elapsed reduction | Expressed by this fixed set? | Record |
|---|---:|---:|---|---|
| Starting S3 | 11.0 | — | Starting words | [LLP 0002.003 §11.7](../../../../llp/0002.003-validated-native-backend.rfc.md#117-s3-the-generic-verified-lowering-proved) |
| S3 → V2, earlier homes/recipe/V2 aggregate | 2.786 | 74.53% | No: not an isolated promotion/layout layer | [2026-10-26](../../bench/recorded/2026-10-26-studio-a-cat-s4.md) |
| V2 → inline | 2.497–2.509 | 10.70–10.79% | No inlining | [2026-10-27](../../bench/recorded/2026-10-27-studio-a-inline.md) |
| Inline → promote | 2.193–2.198 | 11.67–11.78% | Yes, private-home placement; different input from this probe | [2026-10-28](../../bench/recorded/2026-10-28-studio-a-promote.md) |
| Promote → clean | 1.830–1.841 | 16.22–16.57% | Only augmented rows (ii)/(iii), not the pair | Same record; proof status updated in [§7.10](../../../../llp/0002.003.001-s4-search-record.research.md#710-route-b-stage-2b-cleanup-proved) |
| Clean → tune: routing, indexed addressing, NZCV branches | 1.529–1.593 | 13.63–17.20% | Not the full recipe layer; `forward` has limited copy/constant/immediate simplifications | [2026-10-29 tune](../../bench/recorded/2026-10-29-studio-a-tune.md) |
| Tune → shape: dispatch predicates + newline fusion | 1.383–1.411 | 9.86–11.70% | No shape fusion | [2026-10-29 shape](../../bench/recorded/2026-10-29-studio-a-shape.md) |
| Shape control → dscan: three NEON scans | 0.990–1.001 | 28.29–29.03% | No NEON scan substitution | [2026-10-30](../../bench/recorded/2026-10-30-studio-a-dscan.md) |
| Dscan → layout v2 | 0.809–0.823 | 17.64–19.63% | Yes, the layout method; different input from this probe | [2026-11-01 v2](../../bench/recorded/2026-11-01-studio-a-layout3.md#v2-the-checker-compatible-re-plan) |

[observed] The historical inline/promotion/clean sequence is an equal-input
ablation within its original records, but it starts after the earlier V2
transformations. [DESIGN.md](../../../../validator-promote/DESIGN.md#screen-and-choice)
records its 191.34M → 191.39M → 133.07M instructions and ~11–12% promotion /
~17–18% cleanup gains on shared Studio B. It cannot stand in for promotion
on the 650.33M-instruction S3 input. Likewise, dscan's historical 18–20%
layout gain cannot stand in for the 2–3% observed here.

[inferred] **Expressiveness gap:** the pair on S3 leaves about **9.8×** the
laid-out dscan time; adding cleanup reduces that to **8.7–8.8×**. Even the
best row executes **527,690,194 / 61,019,864 = 8.648×** as many core
instructions. It has **13,778 code words versus 4,266**. Missing earlier
normalization/V2 work, inlining, the full recipe layer, shape fusions and
NEON scans explain capabilities the pair does not provide; this experiment
does not price their individual contributions on S3 or predict checker cost.
The two passes' gains are strongly input-dependent.

## Build and Studio A handoff

[observed] All generated data and binaries are under ignored
`showcase/lexer/arm-d/experiments/raw/cka/` (absolute prefix:
`/Users/ccheever/projects/laser-lanes/sc-ckA-lex/`). The orchestrator should
copy that bundle as a unit; binaries are not committed. Binary paths below
are relative to the bundle, and hashes cover the complete executable files.

| Binary path | SHA-256 |
|---|---|
| `bin/s3` | `d7812ce18f30f1bbc861cd95b92ff1a026042d851e4c550af0d2d03bc222252d` |
| `bin/promotion` | `fba171e52cc7953d74589652dc4f50a779208de9180f671f09879c1072a04d0b` |
| `bin/cleanup` | `01b0c824076d7bd88950382d6370cff13aa9a0c7b90a80c41b30b02dee44127c` |
| `bin/cleanup-layout` | `e58e8c9eff693a97db5e22eec3bc9a3fac962dd7fe3c923e7300f8b7b79ac757` |
| `bin/promotion-layout` | `3ae518cdbbcfc10535934e2ba47bfd53f7cf6bedbb54668137edd8309c325a94` |
| `bin/shape` | `ba896d837a65c83dc350acff45e27592ea517384b39c40c3510e3ce33f107109` |
| `bin/layout` | `b4a4af940c99ced89e2c8662f95e77b9b48d8c867caadbe2d89231714eeb38f2` |
| `bin/b` | `30afbcb36baadf8f4f0b79b5986a1b0e382fc91ffcf37fdb0f91b0f7609c9eb4` |
| `bin/c` | `ea971f874d31c3896141c0b9e4cb5f1db9dfdb6f0feef82c1577fd806e6125e4` |

[observed] Complete little-endian image payloads, including pools/padding:

| Payload path | SHA-256 |
|---|---|
| `s3.bin` | `af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9` |
| `promotion.bin` | `ac38ffa6e4791f8a4d2f9286721fa358949812523f7ca6de51a7640d860dfd31` |
| `cleanup.bin` | `9659e7ea44001362f62096c4f077b371d33387115ec9edbc9664a5f5c67f53b6` |
| `cleanup-layout.bin` | `a59232e271e1aa8c16d9fea444aa3169b33ebb48cc78fcc29eacc90698785ce0` |
| `promotion-layout.bin` | `da0f63523f1b6f1feb6fe895816e5a2d44c4f9019599fa32e0b6ab408a210172` |
| `shape.bin` | `19a107f43d90f4a698555f82efd6f69f8974b2da8c0362fb749d348ef76a3480` |
| `layout.bin` | `90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b` |

[observed] `shape` and `layout` reproduce the tracked proved exports exactly
(`19a107f4…` and `90dbcda6…`). All seven image binaries are linked through
the regular arm-d adapter's explicit **unproved experimental build path**,
with the same frame extent, ABI and common harness. This avoids replaying
existing proofs or refreshing receipts. Each build and timed row checks
manifest/literal/file/loaded-image equality; the summary checks the full
image and executable hashes in every row. The four new images remain unproved.

[observed] Arm (b) is rebuilt offline with its existing default features
(`prefix-1`, `paired-lines`, `fused`) and `-C target-cpu=native`. Arm (c)
recompiles the local warm emitted `bridge-O3.c` after checking all Laser
sources equal this checkout. Flags: `-std=c11 -O3 -ffp-contract=off
-mcpu=native -g -w -fno-strict-aliasing -DLSR_COUNT_ALLOC`, linked to the
current common harness. `c-control.json` pins the emitted source and inputs;
`commands.jsonl` contains every subprocess argv/environment. No network or
remote command is used.

[observed] Reproduction on Studio B, from the repository root and a fresh
`raw/cka` directory (the existing local warm corpus/emitted C are required):

```sh
export PYTHONDONTWRITEBYTECODE=1
E=showcase/lexer/arm-d/experiments
python3 "$E/cka.py" prepare
python3 "$E/cka.py" support
python3 "$E/cka.py" profiles
python3 "$E/cka.py" layouts
python3 "$E/cka.py" build
python3 "$E/cka.py" controls
python3 "$E/cka.py" verify
python3 "$E/cka.py" bench --session 1
python3 "$E/cka.py" bench --session 2
python3 "$E/cka.py" summary
```

[observed] Exact Studio B harness invocations (the helper runs these absolute
paths; variables below abbreviate those paths only):

```sh
R=/Users/ccheever/projects/laser-lanes/sc-ckA-lex/showcase/lexer/arm-d/experiments/raw/cka
C=/Users/ccheever/projects/laser/showcase/lexer/bench/raw
node showcase/lexer/bench/run.mjs "$R/bin/s3" "$R/bin/promotion" "$R/bin/cleanup" "$R/bin/cleanup-layout" "$R/bin/promotion-layout" "$R/bin/shape" "$R/bin/layout" "$R/bin/b" "$R/bin/c" --input "$C/dev-accepted.cat" --rounds 9 --iters 50 --warmup 5 --unofficial --out "$R/session-1.jsonl"
node showcase/lexer/bench/run.mjs "$R/bin/c" "$R/bin/b" "$R/bin/layout" "$R/bin/shape" "$R/bin/promotion-layout" "$R/bin/cleanup-layout" "$R/bin/cleanup" "$R/bin/promotion" "$R/bin/s3" --input "$C/dev-accepted.cat" --rounds 9 --iters 50 --warmup 5 --unofficial --out "$R/session-2.jsonl"
```

[observed] The delivered `rerun-studio-a.sh` verifies all nine executable
SHA-256s and the accepted-corpus hash, then runs the same two arm orders and harness parameters
against the supplied repository/corpus, omitting `--unofficial` for the
orchestrator's Studio A run. It refuses to overwrite existing outputs:

```sh
sh showcase/lexer/arm-d/experiments/raw/cka/rerun-studio-a.sh /path/to/laser-repo /path/to/corpus
```

## Validation and time

[observed] Start: **2026-11-02 02:07:34 UTC** (`date -u`). Hard deadline:
**05:07:34 UTC**. Final validation and elapsed time are recorded below.

[observed] **Workspace tests pass: 923 passed, zero failed, three ignored.**
The final run takes **222.1 s**, with a **7.72 GB** peak per the guard:

```sh
CARGO_NET_OFFLINE=true LAKE_JOBS=1 LEAN_NUM_THREADS=1 RUST_TEST_THREADS=1 \
  python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/ckA-1.log \
  cargo test --workspace -- --test-threads=1 \
  > showcase/lexer/arm-d/experiments/raw/cka/cargo-guard.log 2>&1
```

[observed] The first `CARGO_NET_OFFLINE=true LAKE_JOBS=1 LEAN_NUM_THREADS=1
cargo test --workspace` also passed, but existing CLI tests invoke Lean
internally. That first run was not guarded or serialized; this was a lane
process error. The full serial rerun above places the whole subprocess tree
under the required guard. Existing test fixtures generate Lean internally;
no new Lean proof or tracked proof module was authored by this lane.

[observed] The ordinary `git add` command failed because the sandbox cannot
create `/Users/ccheever/projects/laser/.git/worktrees/sc-ckA-lex/index.lock`.
The shared index is unchanged. The lane therefore uses the existing
[RESPLIT isolated-index method](../../../../validator-dscan/RESPLIT.md): a
root-scoped Git shim lets fixture repositories use their own indexes, while
new task files are added to `raw/cka/check-index`, with objects in
`raw/cka/check-objects`. A binary patch is saved as `raw/cka/staged.patch`.
The exact setup, `git add`, and gate command are in
[gate-command.sh](raw/cka/gate-command.sh):

```sh
sh showcase/lexer/arm-d/experiments/raw/cka/gate-command.sh \
  > showcase/lexer/arm-d/experiments/raw/cka/npm-check.log 2>&1
```

[observed] The orchestrator must stage the two delivered files in its writable
shared index before committing:

```sh
git add showcase/lexer/arm-d/experiments/cka.py showcase/lexer/arm-d/experiments/CKA.md
```

[observed] **Initial full gate PASS:** 22/22 caps regression tests, issue formatting,
**133 LLP documents / 10,895 references / 15,334 files**, zero errors and
zero unchecked references; **11.02 s**. Git whitespace checks pass. The final
producer reproduces all seven timed image payloads and the allocation
exactly (`reproduction.json`); `final-source-pins.json` identifies the final
producer, while `input-pins.json` preserves its construction-time snapshot.
The packaged shell script parses, and all nine executable hashes inside the
archive match the table. All newly generated text and both maintained files
are at or below 1,500 lines. No agent, network, remote command, clone,
stash, or worktree commit was used.

[observed] Transferable artifact:
[studio-a-bundle.tar.gz](raw/cka/studio-a-bundle.tar.gz), SHA-256
`d98827bcde8eafa2c8f285fdd27e6f0ea25b4660d5cc6c2ff1e2dbd982a08c4e`.
It contains the nine timed binaries, their checksum list, all seven complete
image payloads/manifests/literals, timing summary, source pins and the Studio A
runner. Extract it as a unit and pass the Studio A repository/corpus paths to
`rerun-studio-a.sh`. No rebuild or Lean invocation is needed for that run.

[observed] Report finalized at **2026-11-02 02:27:03 UTC**, **19 min 29 s** after the recorded start. The final staged gate is repeated after this report edit; its exact result is in `raw/cka/npm-check.log`. This is under the three-hour box. Stage A lexer deliverables are closed; official Studio A timing and shared-index staging remain with the orchestrator.
