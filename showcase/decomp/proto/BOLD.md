# B1: faster strict LZ4 words — unproved, 2026-11-01

[observed] The selected candidate is [decode2.s](decode2.s), exposed as
`d-words2` beside the unchanged, proved `d-words`. This is a words-only
experiment. No Lean source, strict specification, original assembly, compiler
or validator implementation was edited. No commit, agent, network, clone,
remote command or stash was used. Work began at **14:52:31 UTC**, checked with
`date -u`; the requested deadline is 18:55 UTC.

[observed] **The frozen candidate is below 1.00× raw safe in both parity
levels in both final sessions.** Combined time is **0.9912× fast / 0.9860× HC9**,
about 1.0% / 1.1% faster than `d-words`. This is an unofficial Studio B parity
result. `decode2.s` remains unproved; the official bold result also needs the
orchestrator's Studio A held-out measurement.

**Outcome, added by the orchestrator after the Studio A run.** [observed] On
held-out, `d-words2` measured **1.008–1.009× fast and 0.998–1.001× HC9**, so
the bold bar is missed
([record](../bench/recorded/2026-11-01-studio-a-bold.md)). [inferred] The
re-proof is **not funded**. See
[the decision](#studio-a-held-out-result-and-decision) at the end.

[observed] The boundary remains [CONTRACT.md](../CONTRACT.md), including
zero input padding, exact advertised capacity, arbitrary alignment and initial
output, increasing-byte matches, every strict refusal, and the same four-argument
ABI. Raw `b-safe` is unmodified. Held-out inputs were **not opened, inspected,
profiled, checked or timed**. The full pattern differential uses `parity.txt`,
which retains every generated pattern and directed malformed test while excluding
the held-out corpus. The orchestrator owns the later Studio A held-out run.

## Profile and orientation

[observed] Orientation read [PROTO.md](PROTO.md) in full, [REPORT.md](../REPORT.md),
[CONTRACT.md](../CONTRACT.md), LLP 0002.003.003 §§1–2 and §6, and
[validator-lz4w/SPLIT.md](../../../validator-lz4w/SPLIT.md). The root LLP,
empty foundation, current overlay, rules, scope fence, `llp-orient` and `style`
were also read. Governing constraints are LLP 0002.003 §§3.4/3.6 and
[LLP 0002.003.003 §5](../../../llp/0002.003.003-decompressor-record.research.md#5-the-registered-bar).
Only the requested prototype, harness integration and evidence change; no LLP
or process gate needs updating.

[observed] A fresh nine-round **parity-only** reference profile used all eight
existing `b-mask0`–`b-mask7` copy ablations, `b-safe`, and `d-words`.
[The raw record](../bench/recorded/2026-11-01-bold-profile-part1.jsonl)
continues in [part 2](../bench/recorded/2026-11-01-bold-profile-part2.jsonl);
concatenating them restores the exact 2,642-line session. Splitting keeps each
retained file below 1,500 lines. All 2,160 measurements and 240 prechecks passed (72 compare complete bytes;
168 check diagnostic return counts).
The binary was unchanged throughout that session. One-minute load was
12.47–18.69; this busy-machine profile is diagnostic, not the final speed claim.

[observed] The [profile summary](../bench/recorded/2026-11-01-bold-profile-summary.json)
uses `T(mask0)/T(mask7)` for parsing/control and Shapley marginal differences
for the three copy categories. Values below are equal-file arithmetic means,
with 64 KiB and whole-file observations equally weighted.

| Level | Parsing/control | Literal copies | Offset <16 copies | Offset ≥16 copies | Full-mask/raw-safe control |
|---|---:|---:|---:|---:|---:|
| [observed] fast | 88.88% | 2.02% | 2.28% | 6.82% | 0.9986× |
| [observed] HC9 | 86.21% | −0.30% | 0.90% | 13.19% | 0.9915× |

[inferred] These are counterfactual costs, not sampled retired-cycle shares.
Code layout and memory traffic change under elision. The negative literal
estimate and percent-scale full-mask control deviation bound the precision.
The broad result agrees with S0: wide copying is already cheap; serial parsing
and control are the place to try scheduling changes.

[observed] [Path counts](../bench/recorded/2026-11-01-bold-path-counts.json)
parse **only parity packs**, verify their hashes, and mirror the original
assembly's guards. Pooled token counts are 15,998,800 fast and 14,180,665 HC9.
The complete short shortcut handles **84.62% / 84.65%** of those tokens;
match extensions occur on **10.69% / 13.14%**. These are pooled events, not the
equal-file weights used for performance. This motivated changes confined to
the shortcut, rather than the uncommon exact tails or small-offset seeds.

## Selected changes and tuning evidence

[observed] Three changes survive in the selected image:

1. **Pair the shortcut's literal transfer.** `ldp x12,x13` / `stp x12,x13`
   replace one Q load/store. The physical source/destination extent remains
   exactly 16 bytes. Both halves are snapshot literals; source and destination
   are disjoint. x12/x13 are scratch and are overwritten before later uses.
2. **Decode the next token before the fixed match stores.** The shortcut
   already guarantees at least 17 input bytes after its token. At most 14
   literal bytes and two offset bytes leave at least one next-token byte.
   Its load, high-nibble extraction and comparison move before the 8+8+2
   transfers. Transfers preserve flags; the back edge enters word 22 with
   that comparison and the next token ready.
3. **Advance x2 directly and store through x5.** x5 already retains the current
   match start. The hot path updates x2 to the logical end before copying,
   writes the same 8+8+2 bytes through x5, and removes the final `mov x2,x10`.
   Offsets below eight leave before the advance; their cold departure computes
   x10 and enters the unchanged small-match path.

[observed] A completed steady shortcut executes new words 22–53: **32
instructions**, versus original words 19–51: **33**. The first token and cold
paths retain their own entry work; this count is not a whole-call cycle claim.

[observed] The 8+8+2 loads and stores remain **sequential**, including offsets
8–17. No match snapshot replaces the recurrence. Early input reading relies
on the existing exact-buffer margin and disjointness. The zero/prehistory
checks precede it. The saturated-length, capacity, final-literal and actual-end
checks remain in the code. No form outside the current model was tried or used: both
scalar pair forms already decode and have hardware conformance coverage.
There is no measured justification here for adding a missing model form.

[observed] Every trial uses parity only, S0's rotating/interleaved recorder,
three batched samples, one warmup and the existing calibration. The complete
[trial inventory](../bench/recorded/2026-11-01-bold-trials.json) retains source
and image hashes, binary hashes, exact patches from the identical-image control,
loads and links to every pilot. Values below are **new time / `d-words` time**;
smaller is faster. Trials 06, 11 and 12 have nine rounds; others have three.

| Trial | Change from the original algorithm | Fast | HC9 |
|---|---|---:|---:|
| [observed] 00 | Identical-image control | 1.0011× | 1.0108× |
| [observed] 01 | 16+2 Q shortcut for offset ≥16 | 1.0329× | 1.0169× |
| [observed] 02 | Offset-minus-one validity check | 1.0177× | 1.0100× |
| [observed] 03 | Early x2 advance / x5 stores alone | 1.0011× | 0.9995× |
| [observed] 04 | One bounded-add comparison per extension | 1.0056× | 0.9949× |
| [observed] 05 | 16+2 scalar-pair match shortcut | 1.0380× | 1.0176× |
| [observed] 06 | Next-token load alone | 1.0031× | 0.9955× |
| [observed] 07 | Next-token load/extract/compare | 0.9829× | 0.9918× |
| [observed] 08 | Combine history and offset ≥8 guards | 1.0090× | 0.9951× |
| [observed] 09 | Combine all shortcut match guards | 1.0616× | 1.0357× |
| [observed] 10 | Scalar-pair literal transfer alone | 0.9964× | 0.9932× |
| [observed] 11 | Changes 07 + 10 | 0.9943× | 0.9876× |
| [observed] 12 | Changes 11 + 03; selected | **0.9828×** | **0.9843×** |

[inferred] The independent cursor trial is unresolved; its useful gain appears
in the combined schedule. Pilot effects are not additive or instruction-cycle
attributions. The identical-image control and round spreads demonstrate why a
sub-percent single-trial result is insufficient. Combining more comparisons
into a condition chain lost substantially; serialized flag dependencies are a
plausible explanation, without PMU evidence establishing that cause.

## Frozen Studio B parity sessions

[observed] Both sessions use the same [frozen binary](../bench/recorded/2026-11-01-bold-freeze.json),
SHA-256 `0164cc2bebd51315f74cc89bd0a8ab3e8e1ae799e6afe91eb9b04e096c36e403`.
The S0 protocol is unchanged: nine rotating interleaved rounds, one warmup,
power-of-two calibration to at least 0.5 ms, and the median of three batched
samples per process. Capacity is the exact decoded size. Every strict check
and copy is inside the word call; allocation, parsing the pack, hashing and
byte checking are outside timing.

[observed] **1,296 timed measurements and 144 complete-output prechecks pass**.
Every input/arm group has exactly nine rounds. Ratios use each file/setting's
median across rounds, then equal-file geometric means; two-session means
combine geometrically. Throughput is decoded decimal GB/s. The host is
`macstudio-charlie-apt101-b`, Apple M5 Ultra, 36 logical CPUs. One-minute load
was **2.12–2.58** in session 1 and **2.00–2.30** in session 2. Times were
15:38:55–15:39:24 UTC and 15:40:06–15:40:34 UTC, respectively.
Median round max/min was **1.057×**, maximum **1.210×**. Aggregate candidate
ratios change by 0.02% fast and 0.26% HC9 between sessions.

| Session / level | Raw safe GB/s | `d-words` time | `d-words2` time (GB/s) |
|---|---:|---:|---:|
| [observed] 1 / fast | 5.973 | 1.0022× | **0.9913× (6.026)** |
| [observed] 1 / hc9 | 7.110 | 0.9958× | **0.9847× (7.221)** |
| [observed] 2 / fast | 5.982 | 1.0008× | **0.9911× (6.035)** |
| [observed] 2 / hc9 | 7.108 | 0.9986× | **0.9872× (7.200)** |

[observed] Combined sessions, including both block settings separately:

| Parity level / blocks | Raw safe GB/s | `d-words` time (GB/s) | `d-words2` time (GB/s) |
|---|---:|---:|---:|
| [observed] fast / all | 5.978 | 1.0015× (5.969) | **0.9912× (6.030)** |
| [observed] fast / 64k | 5.300 | 0.9997× (5.302) | **0.9885× (5.362)** |
| [observed] fast / whole | 6.741 | 1.0033× (6.719) | **0.9940× (6.782)** |
| [observed] hc9 / all | 7.109 | 0.9972× (7.129) | **0.9860× (7.210)** |
| [observed] hc9 / 64k | 7.071 | 1.0008× (7.066) | **0.9884× (7.154)** |
| [observed] hc9 / whole | 7.147 | 0.9936× (7.193) | **0.9835× (7.267)** |

[observed] Complete per-file values, round spans, timestamps, loads and binary
hashes remain in [session 1](../bench/recorded/2026-11-01-bold-parity-1.jsonl),
[session 2](../bench/recorded/2026-11-01-bold-parity-2.jsonl), their `.analysis.json`
siblings, and the [combined summary](../bench/recorded/2026-11-01-bold-summary.json).
All four combined level/block cells are also below 1.00×. The final gains are
smaller than trial 12's pilot; no pilot result is pooled into these tables.

[inferred] This supports attempting re-proof of this frozen candidate. The
percent-scale gains and shared-machine spreads warrant the independent official
run. No conclusion about held-out performance follows from these parity data.

## Exact word and proof impact

[observed] [The word map](../bench/recorded/2026-11-01-bold-word-map.json)
compares independently assembled images and records every changed opcode and
branch relocation. Indices below are **zero-based, inclusive**.

- [observed] Original: **250 words / 1,000 bytes**, SHA-256
  `0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44`.
- [observed] Candidate: **254 words / 1,016 bytes**, SHA-256
  `0ac8a50a51df8f0c01e8c6cd3d6f31232e3e4cd4f910127b24407d8a41e74496`.
- [observed] Semantic replacements are **old 26–27 → new 26–27** and
  **old 41–51 → new 41–55**. Inside the second hunk: new 41–43 selects/advances
  the hot cursor, 44–46 loads/extracts/compares the next token, 47–52 performs
  the sequential match transfers, 53 branches to dispatch at 22, and 54–55
  supplies the cold small-offset departure.
- [observed] Additional changed branch words are **2, 4–6, 22, 25, 34, 39**
  at unchanged indices, plus **old 233 → new 237**. They preserve their source
  labels/conditions while adjusting displacements. Outside the replacement
  hunks, old 0–40 retains its index and old 52–249 moves by **+4**. Every other
  mapped word is byte-identical. The new dispatch label at 22 matters even
  though the original token load/extract/compare at 19–21 remains present.

[observed] Existing proofs bind only the original image. The following is a
re-proof impact inventory, not edits or claims that the new statements hold.

| Change | `Lz4W/Paths` slices and helpers | Frozen statements that need new-image instances or revision |
|---|---|---|
| [observed] Literal pair, 26–27 | S: `SLiteral`, `SData.literal_store`, `SMemory`; M pair-byte/access/frame helpers already exist | `ShortRunShortcut`; new `Image.words/instructions/decodes`, static ABI certificates. `Machine.image_footprint_form` currently excludes pairs, so `exec_access_congr` needs a real pair case, not a weakened footprint claim. |
| [observed] Early token load/extract/compare, new 44–46 and 53 →22 | S: `SExec`, `SCheck`, `SMatch`, `SShortcut`; E: token parsing and loaded-token dispatch | `TokenParse`, `ShortRunShortcut`, `AtCut`, `Cursors`, `PhaseRegs`, `CutFacts`, `LoopInv`, `route`, `HeadInv`, `HeadResult`, and credit/composition. A loaded-token checkpoint must carry the fetched byte, nibble, flags and post-load input cursor. Returning to old token word 19 would consume another byte and is invalid. |
| [observed] Early x2 / x5 stores, new 41–43, 47–52, 54–55 | S: instruction states, access bounds, `match18_prefix`, `match18_take`, small departure | `ShortRunShortcut`; restore logical history/last match and prove stores through x5 while x2 already names the logical end. Small departure must restore the same `matchCopy` live x10/cursor facts. |
| [observed] Relocations and +4 cuts | E entry branches; X extensions; L literal copies; O offsets; W wide matches; P patterns/seeds; T tails/finish; R endings/returns; M refusal exit | All 14 slice fields require re-instantiation: `EntrySlice`, `TokenParse`, `LiteralExtension`, `MatchExtension`, `ShortRunShortcut`, `LiteralWildCopy`, `LiteralTailCopy`, `OffsetCheck`, `MatchWideCopy`, `MatchSmallCopy`, `MatchTailCopy`, `EndChecks`, `FinalReturn`, `RefusalExit`. Copy algorithms outside S are unchanged. |
| [observed] 1,016-byte image and final assembly | M fetch/frame/ABI; I integration | `Entry.imageNoWrap`, `outputImageDisjoint`, `returnOutside` and image placement use the new extent; `SafeStep`, image size/certificates, numeric fetch/frame bounds, `Slices`, `headline_of_slices`, `headline_given_word_slices` and final `headline` must cover the new bytes. The strict observation, ABI, exact-buffer rules and stepBound must retain their strength. |

[observed] New main cuts after the insertion: literal length 56, literal copy
68, offset 112, match length 127, match copy 140/156, refusal 238, end check
240 and success 247. Token 19 and shortcut 26 retain their indices; loaded
dispatch 22 is additional. `Abstract.run_eq_decode`, the strict `Lz4Spec`,
periodic-copy mathematics, byte/frame lemmas and unchanged copy strategies are
reusable. Frozen `Abstract.lean` itself needs no algorithmic change.

[inferred] A small interface adaptation to investigate is a disjunctive token
head: ordinary PC 19 with its pre-load cursor, or PC 22 with the next byte,
nibble, comparison flags and post-load cursor certified against the same
abstract token position. `TokenParse` then handles both cases; other copy
slices can still restore PC 19. This avoids forcing every cold path to preload,
but it changes the frozen invariant and must be proved and reviewed.

[inferred] Price **5–9 lane-hours**, expected about six: 1–2 for the new image,
scalar-pair dependence case and extent/PC migration; 2–4 for S/E's loaded-token
checkpoint, actual executions, flags, bounds and credit; 1–2 for composition,
axiom/image checks and regression; about one for independent review. This
is an estimate for adapting and reviewing the proof, not a proof run.
The original **331 lane-minutes = 5.52 lane-hours** beat its 12–24-hour estimate.
This candidate reuses its memory/overlap work but changes the loop checkpoint,
so pricing it as a two-word edit would be misleading. No re-proof is performed
or funded by this B1 delivery.

## Verification and reproduction

[observed] Frozen-source/binary and parity-input hashes are in
[the freeze receipt](../bench/recorded/2026-11-01-bold-freeze.json).
[Candidate audit](../bench/recorded/2026-11-01-bold-audit.json) and
[original audit](../bench/recorded/2026-11-01-bold-original-audit.json) each match
the corresponding linked function in that exact binary. Both use only cached,
byte-matching model dependencies. `audit.py` wraps its sole Lean `--run` in
`python3 ~/projects/laser-lanes/_orch/lean-guard.py <log> <cmd…>`, inside
`validator/`, with `LAKE_JOBS=1 LEAN_NUM_THREADS=1`. The two audits run serially;
no other Lean invocation or build is used.

[observed] Final checks so far: release/offline harness **9/9 tests pass**;
original **250/250** and candidate **254/254** words decode, **44 forms** in
each image; no relocations, forbidden register accesses, callee-save writes,
calls or non-return indirect transfers. The new unit test checks all 256 next
tokens at exact, spare and one-short capacity against both word arms, with
source/destination at both guard-page edges. The [full parity differential](../bench/recorded/2026-11-01-bold-differential.json)
passes **1,031,397 cases, 115,516,464 bounded calls and 277,956 guard calls**,
with zero unexpected disagreements, canary failures or guard faults. The raw
reference accepts the documented malformed classes on 787,680 ending-condition
and 338,944 zero-offset calls; both word arms and the strict facade refuse them.
The repository gate result is recorded below.

[observed] Commands run from the repository root (all local/offline):

```sh
LASER_BIN=/Users/ccheever/projects/laser/target/debug/laser RUSTFLAGS='-C target-cpu=native' cargo test --manifest-path showcase/decomp/harness/Cargo.toml --release --offline
LASER_BIN=/Users/ccheever/projects/laser/target/debug/laser RUSTFLAGS='-C target-cpu=native' cargo build --manifest-path showcase/decomp/harness/Cargo.toml --release --offline
showcase/decomp/harness/target/release/decomp-harness --differential showcase/decomp/bench/raw/generated/parity.txt
python3 showcase/decomp/proto/audit.py --arm d-words2 --out showcase/decomp/bench/recorded/2026-11-01-bold-audit.json
python3 showcase/decomp/proto/audit.py --arm d-words --out showcase/decomp/bench/recorded/2026-11-01-bold-original-audit.json
```

[observed] Profile reproduction and analysis:

```sh
node showcase/decomp/bench/run.mjs --sets parity --arms b-safe,d-words,b-mask0,b-mask1,b-mask2,b-mask3,b-mask4,b-mask5,b-mask6,b-mask7 --out showcase/decomp/bench/raw/bold/profile-fresh.jsonl --rounds 9 --iters 3 --warmup 1
python3 showcase/decomp/proto/bold-profile.py count --out showcase/decomp/bench/raw/bold/counts-fresh.json
python3 showcase/decomp/proto/bold-profile.py analyze showcase/decomp/bench/recorded/2026-11-01-bold-profile-part1.jsonl showcase/decomp/bench/recorded/2026-11-01-bold-profile-part2.jsonl --out showcase/decomp/bench/raw/bold/profile-summary-fresh.json
```

[observed] Final timing commands (fresh output paths):

```sh
node showcase/decomp/bench/run.mjs --sets parity --arms b-safe,d-words,d-words2 --out showcase/decomp/bench/recorded/2026-11-01-bold-parity-1.jsonl --rounds 9 --iters 3 --warmup 1
node showcase/decomp/bench/run.mjs --sets parity --arms b-safe,d-words,d-words2 --out showcase/decomp/bench/recorded/2026-11-01-bold-parity-2.jsonl --rounds 9 --iters 3 --warmup 1
node showcase/decomp/bench/analyze.mjs showcase/decomp/bench/recorded/2026-11-01-bold-parity-1.jsonl showcase/decomp/bench/recorded/2026-11-01-bold-parity-2.jsonl
```

[observed] The real Git index is outside this worktree's writable roots.
The repository gate uses the root-scoped isolated-index method from
[RESPLIT.md](../../../validator-dscan/RESPLIT.md), so fixture repositories
retain their own indexes. The exact local adapter setup is:

```sh
python3 - <<'PYSETUP'
from pathlib import Path
import subprocess
root = Path.cwd()
raw = root / 'showcase/decomp/bench/raw/bold'
binary, objects = raw / 'check-bin', raw / 'check-objects'
binary.mkdir(exist_ok=True)
objects.mkdir(exist_ok=True)
common = Path(subprocess.check_output(
    ['git', 'rev-parse', '--git-common-dir'], text=True).strip()).resolve()
(binary / 'git').write_text(f'''#!/bin/sh
if [ "$(pwd -P)" = "{root}" ]; then
  GIT_INDEX_FILE="{raw}/check-index" \\
  GIT_OBJECT_DIRECTORY="{objects}" \\
  GIT_ALTERNATE_OBJECT_DIRECTORIES="{common}/objects" \\
  exec /usr/bin/git "$@"
else
  exec /usr/bin/git "$@"
fi
''')
(binary / 'git').chmod(0o755)
PYSETUP
PATH="$PWD/showcase/decomp/bench/raw/bold/check-bin:$PATH" git read-tree HEAD
PATH="$PWD/showcase/decomp/bench/raw/bold/check-bin:$PATH" git add -- showcase/decomp/proto showcase/decomp/harness showcase/decomp/bench/README.md showcase/decomp/bench/recorded/2026-11-01-bold*
PATH="$PWD/showcase/decomp/bench/raw/bold/check-bin:$PATH" npm run check
PATH="$PWD/showcase/decomp/bench/raw/bold/check-bin:$PATH" git diff --cached --check
git diff --check
```

[observed] **Final gate: PASS.** [The log](../bench/recorded/2026-11-01-bold-check.txt)
records all budgets, **22/22 caps regressions**, issue formatting and LLP
references/metadata, with **zero errors and zero unchecked references**.
`cargo fmt --manifest-path showcase/decomp/harness/Cargo.toml --check` passes;
worktree and isolated staged whitespace checks pass. Every B1 retained file
is at most 1,500 lines (largest: a 1,400-line profile part). The
[gate receipt](../bench/recorded/2026-11-01-bold-gate.json) confirms unchanged
HEAD and real index, unchanged original words and frozen proof sources, and
matching frozen source/binary hashes. New files are staged only in the private
index. No commit was made; the orchestrator owns staging and the commit.

## Studio A held-out result and decision

[observed] This section was added by the orchestrating agent on 2026-11-01,
after the lane finished. The frozen binary `0164cc2b…` ran two valid sessions
on Studio A, with median loads 2.79 and 2.63
([record](../bench/recorded/2026-11-01-studio-a-bold.md)).

| Set | Level | `d-words2` S1 | `d-words2` S2 | `d-words` S1 | `d-words` S2 |
|---|---|---:|---:|---:|---:|
| parity | fast | 0.993 | 0.994 | 1.003 | 1.000 |
| parity | HC9 | 0.990 | 0.994 | 1.008 | 1.001 |
| held-out | fast | **1.008** | **1.009** | 1.010 | 1.011 |
| held-out | HC9 | **1.001** | 0.998 | 1.004 | 1.004 |

[observed] Parity clears on Studio A as it did on Studio B. Held-out fast
improves on the proved words by about 0.2% and stays above 1.00×. The
whole-file held-out fast cells are 1.011–1.015×.

[inferred] **The re-proof is not funded.** The orchestrating agent decided
this at about 85% confidence, under the program's standing delegation. The
reasons:
- It would cost 5–9 lane-hours to prove words that still miss the bold bar.
- Their measured gain over the proved words, at most 1.8% on parity and
  0.2–0.6% on held-out, does not change §6's conclusion.
- Further tuning would now be informed by held-out numbers. A new candidate
  would need a fresh held-out corpus before any claim against the bar.

Two blind reviews of commit d98f9c58, Sol and Grok, found no input on which
`d-words2` and `d-words` differ. Both ran before the held-out numbers existed.
- Sol said "do not fund" (0.94), because held-out was still unmet.
- Grok said "fund the re-proof" (0.81). Its own finding 2 keeps the Studio A
  held-out run as the gate, and the words then missed that gate.

Their findings that a future re-proof should take up:
- a guarded test that forces the early token load to read the last input
  byte: literal length 14 with exactly 17 bytes left, which neither the
  parity corpus nor the differential reaches (both reviewers);
- an explicit migration of `Concrete.lean`'s word indices and extent.

The reviews are in
`llp/reviews/0002.003.003-decompressor-record.bold.*`.

