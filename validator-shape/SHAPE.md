# Layer 4 report: measured shape, checked reduction, frozen split

**Status:** Draft report; implementation and four-row cut checked
**Author:** Codex, lane sc-shape
**Date:** 2026-10-29 UTC

[observed] M0–M2 are complete. The new package composes image-to-image after
`STune.lexer_tuned_refines`. Its exact four-row assembly is
`SShape.Split.lexer_shaped_refines_of_rows`; it builds with only `propext`,
`Classical.choice`, `Quot.sound`. The four universal rows remain **open**.
No unconditional `SShape.lexer_shaped_refines` is claimed. That is the
requested split stop, not an incomplete attempt at the later row lanes.

## Built and measured

[observed] The selected image shortens four table-free letter/word CFGs and
the guarded root newline loop. It has **4,359 code words**, **6,105 total
words**, and SHA-256
`19a107f43d90f4a698555f82efd6f69f8974b2da8c0362fb749d348ef76a3480`.
It retains the 24,420-byte extent, 24,108-byte pool offset, 309-byte threshold
pool plus padding, and 25,904-byte caller frame. No identifier table, layout
pass, allocation, cache or schedule change enters the target.

[observed] Final unofficial Studio B sessions (`raw/shape/final-{1,2}.jsonl`)
measure **1.3941 / 1.3944× arm (c)**, saving **0.1740 / 0.1830×** over tuned.
That closes **85.3% / 85.2%** of this session's tuned→PARITY gap. A separate
follow-up pair measures shaped at **1.3987 / 1.4049×**, saving
**0.1605 / 0.1677×**. The normal `shaped` bytes equal timed `shape-loop`.
Counters remove **13,141,443** instructions (99,169,949 → **86,028,506**).
`DESIGN.md` contains every isolated and cumulative candidate and its price.
The historical PARITY control is retained as a control; the entire PARITY IR
pipeline was not rebuilt. These ablations do not claim complete causal
attribution of its source/allocation/cache/scheduling differences.

[observed] The certificate checks all **4,419** source sites, re-deriving
physical widths, relocation, source liveness, successor/entry restrictions
and variable-width trace emissions. Lean re-decodes all target instructions.
The four pure CFGs pass **1,024** byte cases with known-input-use coverage and
live-output comparison against the actual ISA. The exact newline instruction
lists and exit liveness are pinned. Universal interpretation of those facts
on arbitrary actual states is explicitly assigned to the rows.

[observed] `Split.Vacuity` proves admission and Run existence for an explicit
empty input. `Split.ExampleRun` proposes a bounded **160-instruction** literal
source trace, then kernel-checks its locations, safety, observation and ABI.
It also kernel-checks all four conclusions on the actual shaped trace. The
byte pin and exact assembly type pin pass. The audit covers **1,194 owned
declarations**, **947 theorems**, **26 Lean sources**, **69,852 reachable
declarations**, **zero admissions**, no added axioms and no execution overrides.
Source: `raw/shape/build-Audit.log`.

## Frozen rows and revised price

[inferred] `SPLIT.md` gives exact statements, file ownership, reuse points
and the remaining semantic work. Each lane owns only its row directory;
shared statements and assembly are frozen.

| Row | Conclusion | Prospective lane-hours |
|---|---|---:|
| Control | Actual target locations, branches, calls and host return | 3–5 |
| Safety | Every actual target access is permitted, no-wrap and initialized | 2–4 |
| Memory | Complete token/refusal bytes and initialization ghosts agree | 3–5 |
| Values | Returned counts, scalar callee saves and restored host LR | 2–4 |

[inferred] Total remaining **10–18 lane-hours**, plus **2–4 h** integration
and official Studio A timing. The principal open obligations are interpreting
finite macro checks on actual source states, proving byte origins and live
scratch/flag agreement, preserving the newline guard/cursor, and transporting
relocated saved LR payloads. No row may import another row's proof or add a
target correctness premise to `Run`.

## Decisions made in this lane

[inferred] These choices were not dictated by the brief:

- Select the five local regions after tuned, instead of a full IR rewrite;
  this already exceeds the 0.10× bar with a smaller proof interface.
- Use x17 for four predicate temporaries, with boundary liveness checked;
  preserve complete extent/pool placement by zero padding after code.
- Defer individual interval fusions, caller homes, caching and scheduling;
  the measured marginal speed does not justify their additional proof here.
- Use whole-macro emissions for pure CFGs and guarded pieces for the newline
  loop, preserving a single deterministic source-trace projection.
- Reuse generic source-admission, IR heap replay, word-path completion,
  observation and ABI lemmas; copy their local adapters into this new namespace.
- Extend reserved-state checking locally for the two exact new ORR-immediate
  forms. The earlier sufficient checker rejects immediates; the unchanged
  semantic placement contract is proved directly for these forms.
- Replace nested prior-witness reuse with an independently checked literal
  trace after the memory failure below. No additional raw elaboration input
  is introduced by that quotation.

## Verification commands and results

[observed] Exact build, comparison and benchmark argv are retained in
`raw/shape/commands.txt`; kernel build results are in `build-results.jsonl`
and `guard-results.jsonl`. Final verification:

| Command / family | Result |
|---|---|
| `screen.py build …` | Normal/counter ablations and selected binaries built; their linked image bytes were checked |
| `screen.py verify …` (three final batches) | **45 named binaries**; 343 inputs each (310 dev, concatenation, 32 goldens), zero span mismatches; **44** applicable binaries × **32** projected goldens |
| `screen.py bench … --label final --session 1/2` | **342/342** successful unofficial rows |
| `screen.py bench … --label hoist --session 1/2` | **108/108** successful unofficial rows; no Lean/build/comparison workload overlapped these or final sessions |
| Earlier `--label screen` pair | **252/252** successful rows; diagnostic only because construction overlapped part of session one |
| `screen.py count tuned only-dispatch only-newline shape-loop` | Counts bound to checked counter hashes; selected total **86,028,506** |
| Sequential `LAKE_JOBS=1 LEAN_NUM_THREADS=1 lake build SShape.<module>` | All 26 owned modules and final audit pass |
| `showcase/lexer/build-route-b.sh` under the same environment | **PASS**; calls the new regeneration chain and builds all five packages; **24.16 s** |
| `LAKE_JOBS=1 LEAN_NUM_THREADS=1 lake build` in `validator-shape/` | **PASS**, **8,572 jobs** traversed from warm cache; **2.01 s** |
| `shasum -a 256 -c inputs.sha256` through regeneration | **3/3** new input pins pass, plus all upstream pins |
| `shasum -a 256 -c raw/shape/SHA256SUMS` from its directory | **10/10** image/certificate/executable pins pass |
| `shasum -a 256 -c SHA256SUMS` in `raw/shape/bins/` | **45/45** executable pins pass (earlier relative-manifest invocations used the parent/repository directory and were corrected) |
| `sh -n` on the three route/regeneration scripts | **PASS** |
| Python AST parsing and explicit new-package cap/whitespace scan | **PASS**; no source exceeds 1,500 lines |
| `npm run check` | **PASS**: 7 budget categories, **22/22** caps tests, issue format, **130** LLP docs / **8,188** refs / **13,829** files; zero errors or unchecked refs; **7.59 s** |
| `git diff --check` | **PASS** |

[observed] `npm run check` inspects tracked files. New package files were
**not staged**, as instructed; the orchestrator must rerun it after adding
them. The explicit source hygiene scan covers the new package meanwhile.
No tests use held-out input. No proof replay used a new axiom or native proof
admission. No earlier proved module, headline, frozen IR, issue or LLP changed.

## Failures and memory

[observed] The initial static placement attempt failed because the old
syntactic reserved checker excludes logical immediates. The local proved
extension resolves this. Intermediate proof elaboration errors were corrected
before the final audit. `/usr/bin/time -l` could not query sandboxed
`kern.clockrate`; subsequent resource measurements use Python/libproc.

[observed] The first direct reuse of the previous example's nested computed
trace failed kernel memory checks after **166.06 s**, with reported peak child
RSS **136,841,986,048 bytes**. The 45 GB cutoff was missed on that run; a
`-M 30000` setting did not bound its physical RSS. This was a resource failure,
not a kernel-checked mathematical refutation. The replacement quotes data
and independently checks a short literal trace. A libproc monitor records the
launched process tree and stops a build at **38 GB RSS**. Its successful retry
used **13,086,654,464 bytes**, **107.67 s**; no monitored run hit the cutoff.
The highest successful earlier module was the exhaustive macro check at
**22,368,927,744 bytes**. Later full route replay peaked at **1.44 GB**.
No process was killed by name; `.lake` was neither cleaned nor deleted.

## Files and handoff

[observed] New tracked-source candidates (all remain untracked in this lane):

- `.gitignore`
- `DESIGN.md`
- `SPLIT.md`
- `SShape/Audit.lean`
- `SShape/Certificate.lean`
- `SShape/Checker.lean`
- `SShape/Checks.lean`
- `SShape/DecodeAssembly.lean`
- `SShape/DecodeFacts.lean`
- `SShape/Endpoint.lean`
- `SShape/Image.lean`
- `SShape/ImageCheck.lean`
- `SShape/Lookup.lean`
- `SShape/MacroChecks.lean`
- `SShape/PathCompletion.lean`
- `SShape/Placement.lean`
- `SShape/PureCases.lean`
- `SShape/Reduction.lean`
- `SShape/Reference.lean`
- `SShape/Run.lean`
- `SShape/ScalarLemmas.lean`
- `SShape/Sound.lean`
- `SShape/SourceIR.lean`
- `SShape/SourceWitness.lean`
- `SShape/Split/Assembly.lean`
- `SShape/Split/ExampleRun.lean`
- `SShape/Split/Rows.lean`
- `SShape/Split/Vacuity.lean`
- `SShape/StatementPins.lean`
- `certificate.py`
- `inputs.sha256`
- `lake-manifest.json`
- `lakefile.toml`
- `lean-toolchain`
- `regenerate.sh`
- `screen.py`
- `SHAPE.md` (this report)

[observed] Existing files changed: `showcase/lexer/regenerate-route-b.sh`
now regenerates through shape; `showcase/lexer/build-route-b.sh` builds the
new package after tune. Those are the only edits outside `validator-shape/`.
No staging, commit, checkout, reset, stash, push, subagent, clone or remote
command was used.

[observed] Bench handoff is under `raw/shape/bins/`, including `shaped` and
`shaped-count`, with `SHA256SUMS`. `raw/shape/SHA256SUMS` also pins the selected
image/certificate and controls. `rerun-interleaved.sh` records the quiet
Studio A command without `--unofficial`. `binaries.json` records all 45 hashes.
Official numbers and four universal row proofs remain with the orchestrator.

## Wall clock (UTC)

[observed] `date -u` stamps and `raw/shape/milestones.txt`:

| Event | UTC | Elapsed for sequential milestone |
|---|---|---:|
| Start | 2026-10-29 **19:19:11** | — |
| M0 target chosen, constructed and counted | **19:30:39** | **11m 28s** |
| M0 additional loop-cache pair (overlaps M1) | **19:41:22** | inside the 2.5-hour M0 box |
| M1 checker and reduction complete | **19:53:44** | **23m 05s** after M0 |
| M2 frozen assembly and concrete replay complete | **20:03:00** | **9m 16s** |
| M3 / end | **20:08:11** | **5m 11s** |

[observed] Total wall clock: **49m 00s**. Final timestamp: **2026-10-29T20:08:11Z**.

[inferred] Stop after the checked split and M3, as authorized. The absolute
eight-hour deadline is 2026-10-30 **03:19:11 UTC**. No later row proof work is
started in this lane.
