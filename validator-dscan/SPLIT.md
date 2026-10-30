# Frozen direct-scan proof split

**Status:** Statements frozen; four semantic rows open
**Author:** Codex, lane sc-dscanpf, Studio B
**Date:** 2026-10-30

[observed] This package stops at phases 1–2. It supplies exact image data,
the canonical headline statement, a proved conditional assembly and concrete
non-vacuity evidence. It supplies no unconditional dscan headline and asserts
none of the four universal transfer rows.

## Exact interface

[observed] The authoritative statements are in
[`SDscan/Split/Rows.lean`](SDscan/Split/Rows.lean):

```lean
def TransferRow (cut : Fin 4) : Prop := ∀ run : Run cut,
  MachineCompletion (after cut) run.a run.target run.observation

def HelperIdentRow : Prop := TransferRow 0
def InlineIdentRow : Prop := TransferRow 1
def QuoteRow : Prop := TransferRow 2
def LineRow : Prop := TransferRow 3
```

[observed] `Run cut` contains the actual target caller, original caller memory,
unchanged `InputContract lexerS3`, `MachineEntry`, canonical `ArtifactEntryFor`,
an observation, and a **source** `MachineCompletion` for the predecessor image
overlaid at the same image base. It contains no target control, safety,
observation, liveness, cursor, descriptor, memory, ABI or termination conclusion.

[observed] The source completion is an actual encoded execution of the exact
predecessor. `SourceWitness.path` extracts its decoded, safe, fetched,
returning instruction trace and observation/ABI facts, including for sources
with zero holes. Every admitted target has an admitted predecessor, by
`Reference.artifact`, `.machine` and `.admitted`, without any transfer row.
When its predecessor refinement holds, `SourceWitness.paired` supplies a `Run`
for **every** admitted target and replays the frozen IR to the original caller
memory. The first predecessor theorem is the closed shape headline.

[observed] Each target `MachineCompletion` is one existential fuel/final-state
witness. It includes actual fetch/decode execution, normal external return,
the same initialized observation, data safety, fetched-PC validity, no early
external return, constant SP, original LR, immutable input/image/pool bytes,
full ABI framing, and every-prefix x18/x29/v8–v15 preservation. Rows cannot
supply these clauses from different paths or weaken them to an operand audit.

[observed] The assembly is
[`SDscan/Split/Assembly.lean`](SDscan/Split/Assembly.lean):

```lean
SDscan.Split.lexer_dscan_refines_of_rows
  (helper : HelperIdentRow) (inlineIdent : InlineIdentRow)
  (quote : QuoteRow) (line : LineRow) :
  Refines lexerS3 dscanImage.toArtifact
```

[observed] It has exactly those four open hypotheses. It composes four
`refines_of_transfer` applications after `SShape.lexer_shaped_refines`.
Source/target admission, coverage, frozen-IR transport, completion uniqueness
and the universal target ABI conclusion are proved common infrastructure.
`SDscan.Headline` is the exact final proposition. The eventual, **unproved**
unconditional declaration is:

```lean
SDscan.lexer_dscan_refines : Refines lexerS3 dscanImage.toArtifact
```

## Image freeze and common facts

[observed] `imageAt 0` has the shape artifact definitionally. Stages 1–4
successively add helper identifier, inline identifier, quote contents and root
LF scanning. The final words equal all 6,105 staged words, with SHA-256
`15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806`.
The whole-literal kernel pin and shape-style IO hash check are in `ImageCheck`.
SHA-256 is an IO provenance check, not a newly axiomatized Lean hash function.

[observed] Canonical `Compatible` requires a prefix bitmap. The final proof
artifact marks words [0,4423), including 17 zero holes that the experiment's
sparse 4,406-word bitmap leaves unmarked. Every staged word remains exact.
`DESIGN.md` explains this proof metadata choice. No false decoder intention
is supplied for a zero word; rows must establish actual fetched execution.

[observed] Common, row-free facts include:

- `Contract.machine_padding`, `.source_initialized`, `.source_read`: actual
  entry LF bytes and initialized, unaligned read permission through `n+64`.
- `compatible`, `coverage`: all five artifacts have canonical static metadata
  and universal caller coverage, independent of execution correctness.
- `WordTransport.unchanged`: the complete complement of each exact cut's
  changed ranges is checked in the kernel, through chunk getters.
- `DecodeCheck.checked`, `.covered`: the 80 distinct changed words decode
  and the table covers every changed word position.
- `Reference.preserve` / `.admitted`: the predecessor overlay preserves all
  public source/output/scratch/frame bytes and the caller contract.
- `SourceIR.transport`: original-memory frozen-IR execution, observation,
  access safety and immutable preservation.
- `Fetch.decoded_of_check`: per-visit literal/PC checks plus safe preserved
  placement derive actual fetching; no global decoder claim for zero holes.
- `ScanSpec`: byte predicates, least-boundary specification and exact site
  coordinates. These definitions are not universal scan-correctness theorems.
- Existing showcase `LaneLemmas` and `ClassifierProof`: packed byte lanes,
  truth masks, classifier byte identities, first-boundary CTZ facts and loads.
  `DESIGN.md` inventories the still-needed bridges to the actual ISA semantics.

## Row ownership and prices

[inferred] A row lane should add only its directory below and export
`SDscan.Split.<Row>.proof : SDscan.Split.<Row>Row` in its own `Proof.lean`.
Do not import another row's proof, edit the common statement files, change
image data, strengthen `Run`, or assume another row. Report necessary common
interface repairs to the orchestrator. The whole target completion is the row's
responsibility; the estimates include contextual safety/ABI and unchanged code.

| Row / directory [inferred] | Lane-hours | Physical substitution |
|---|---:|---|
| `HelperIdent` / `SDscan/Split/HelperIdent/` | 3–5 | [1832,1875); scalar continuation 1889 |
| `InlineIdent` / `SDscan/Split/InlineIdent/` | 3–6 | word 3361 and [3363,3403); continuation 3446 |
| `Quote` / `SDscan/Split/Quote/` | 3–6 | entry 3669 and gap [4392,4423); continuations 3677/3719 |
| `Line` / `SDscan/Split/Line/` | 2–4 | entry 76 and gap [4360,4376); continuation 84 |
| Orchestrator integration | 1–3 | Close the exact headline after all four proofs; audit/replay |
| **Total additional funding** | **12–24** | **11–21 row-hours; no hidden universal glue row** |

[inferred] Helper and inline should prove the same least-boundary identifier
predicate, including the two overlapping 16-byte reads, hyphen lookahead,
LF termination, 16-byte progress and the limit clamp. Their incoming register
and frame contexts differ. Derive descriptor/cursor/bound and liveness facts
from actual prefixes; none is available merely from the existence of a safe
source completion. Private scalar result homes may become dead and differ.

[inferred] **Quote is riskiest.** Derive the trimmed line-end invariant,
preserve the delimiter byte in x4/x22 and flags at the hit join, retain all
escape/refusal behavior, and justify the potentially overshooting cursor on
exhaustion as dead at that continuation. UTF-8 validity alone does not imply
there is no LF before an arbitrary limit. Do not require equal dead cursor or
private-home values, and do not assume their irrelevance without proof.

[inferred] Line should show the least LF at/before n, progress on a zero mask,
safe loads even at the end, no wrap, clamp to x9 and the exact gap-block return
to word 84. The quote/line rows must prove every internal PC, backedge and hit
branch fetches a real decoded instruction, excluding all zero holes.

[inferred] These statements are larger than the preferred 1–3 h slices because
they include full context. Estimates retain approximately factor-two uncertainty.
Shared ISA bridge reuse may lower the sum; no estimate assumes another row's
proof is already available. Later S6/receipt/deployment work is outside this split.

## Non-vacuity and validation

[observed] `Split.Vacuity` constructs a concrete admitted canonical empty-input
caller for every stage. `Split.ExampleRun` quotes a bounded actual source trace
and rechecks its fetch/decode, safety, observation, return and ABI in the kernel
for every stage. It builds `Run cut` for each of the four cuts without any row
hypothesis, and proves each concrete target completion. Empty input establishes
non-vacuity; it does not prove any universal scan row or exercise NEON scanning.

[observed] The conditional assembly's `#print axioms` reports only
`[propext, Classical.choice, Quot.sound]`. No bit-vector decision oracle,
nonstandard axiom or `sorry` is part of the split.

[observed] The full finite non-vacuity build passed in **218.6 s**, peak
**5.26 GB** (`raw/nonvacuity.log`). It checks five target-image completions and
four exact predecessor-overlay completions, each with the same 160-instruction
literal. Each source completion is checked directly at the `Reference.state`
that `Run` requires; no large extensional state-equality adapter is assumed.

[observed] An earlier monolithic direct-fetch decision was stopped by the
32 GB guard at **32.04 GB after 169.2 s**. The delivered checks instead use
`Fetch.decoded_of_check` and separate finite witness modules, sequenced by
imports so their compilations cannot overlap. The guard limit was not raised.

[observed] Reproduction, from `validator-dscan/`:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 generate.py --check --regenerate
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/final-build.log lake build
```

[observed] The repository gate uses an isolated index/object directory because
the real worktree's Git metadata is read-only to this lane. This makes every
new package file visible to tracked-file checks and leaves the real index
unchanged. Exact setup and command, from the repository root:

```sh
export GIT_INDEX_FILE="$PWD/validator-dscan/raw/check-index"
export GIT_OBJECT_DIRECTORY="$PWD/validator-dscan/raw/check-objects"
export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
mkdir -p "$GIT_OBJECT_DIRECTORY"
git read-tree HEAD
git add -- validator-dscan
npm run check
```

[observed] Final `lake build`: **pass**, exit 0, **3.4 s**, **2.98 GB** peak,
8,914 cached/build jobs reported (`raw/final-build.log`). Upstream modules were
replayed from the warm cache; none was rebuilt. The Audit checks the four-row
statement, complete literal pin and both non-vacuity theorems. Their printed
axioms are subsets of `propext`, `Classical.choice`, `Quot.sound`.

[observed] `npm run check`: **pass**, exit 0, **22/22** caps regressions,
issue formatting passed, **130** LLP documents / **8,963** references,
**0** errors and **0** unchecked. The isolated index includes all **34** new
package files; Node is v26.11.1. Output is `raw/npm-check.log`.

[observed] No commit, stash, agent, clone, network access, remote command,
existing proved-module edit, frozen-IR change or headline-contract change was
made by this lane. Four universal rows remain open for a funding decision.
