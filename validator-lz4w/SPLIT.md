# LZ4 words: frozen statement and proof split

[observed] Slice 1, 2026-10-31, lane `sc-lz4proof0`. All deliverables live in
this package. The hand-written words and frozen `Lz4Spec` sources are unchanged.
No unconditional word-refinement theorem is claimed. No commit was made.

## Boundary and orientation

[observed] Governing context: [LLP 0000](../llp/0000-fire.explainer.md), the
empty foundation and current overlay, [LLP 0002.003.003 §2](../llp/0002.003.003-decompressor-record.research.md#2-the-word-shaped-prototype)
and [§3](../llp/0002.003.003-decompressor-record.research.md#3-the-specification-and-its-review),
[PROTO.md](../showcase/decomp/proto/PROTO.md), [CONTRACT.md](../showcase/decomp/CONTRACT.md),
and [SPEC.md](../validator-lz4/SPEC.md). Orientation also read UTF-8's theorem,
image, layout, safety, ABI, lane and memory lemmas, and the Arm64 memory semantics.
The `llp-orient` and `style` skills were applied read-only. No LLP update is
needed for this bounded proof slice; hand-off is to the remaining word lanes.

[inferred] `Lz4W.Headline`, in [Statement.lean](Lz4W/Statement.lean), is the
frozen target. Read `Entry`, `Observation`, `Returns` and `SafeRun` alongside
`Lz4Spec.decode`; these definitions are part of the statement, not later
implementation choices. The target quantifies every permission predicate,
argument tuple and machine state satisfying `Entry`:

- `n, cap ≤ 2^30`, inclusively; arbitrary byte alignment and arbitrary scratch,
  flags, SP, vector registers and initial destination contents.
- Exact readable source and writable destination extents, disjoint from one
  another and from the 1,000-byte image. Instruction bytes are readable.
- Representable one-past source/destination/image pointers, aligned code and
  return address, `pc = base`, x0–x3 equal the arguments, and x30 the return.
- A positive number of actual `Arm64.step`s, at most
  `1024 * (n + cap + 1)`, ends with `RET x30` and reaches the supplied return
  address. No earlier step is at that return address.
- w0 is all ones precisely for `decode = none`; otherwise it is the complete
  output length. x0 has the zero extension of that w0 value. Returned lengths
  are bounded by capacity, and every byte of the successful output is equal.
- Every execution, including refusal, preserves memory outside destination
  capacity, SP, x18–x30 and all 128 bits of v8–v15. Every executed instruction
  has no SP, x18 or x29 register access. Every data byte read is in source or
  destination; every data byte written is in destination; every fetch is in
  the frozen image.

[inferred] `NoWrap` uses strict `< 2^64`, matching the UTF-8 theorem's
representable endpoints. A nonempty region whose mathematical one-past end is
exactly `2^64` is excluded: these words retain one-past pointers in x1/x3 and
compare them unsigned. This is a pointer-arithmetic precondition, not readable
padding. There is **zero** input padding and **zero** destination slack beyond
capacity. There is no initialized-destination premise. Destination readability
arises from the initialized history established by earlier stores.

[inferred] The contract leaves partial output on refusal and bytes between a
successful decoded end and capacity unspecified. Accordingly `MemoryFrame`
protects the complement of the entire destination capacity. Strengthening it
to protect the complement of the returned prefix would be false for wild
copies. Quantification over every initial destination memory makes acceptance
and the returned prefix independent of caller initialization.

[observed] The UTF-8 predecessor is
`Validator.Lower.Utf8Lower.encoded_refines_spec`. This statement keeps its
arbitrary-entry/exact-run/return/ABI/access shape, with three differences:
no UTF-8 source padding, permitted stores with a capacity frame, and the
strict `Option ByteArray` observation rather than a Boolean validator result.
No fragment/lowering theorem is needed for these hand-written words.

## Exact image and completed abstract slice

[observed] [Image.lean](Lz4W/Image.lean) contains the 250 words extracted from a
new local assembly of `decode.s`. [check_image.py](check_image.py) parses the
Mach-O section itself, rejects relocations, compares every byte, and checks
SHA-256 `0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44`.
The default is read-only except for ignored assembly output under `raw/`;
`--generate` regenerates the Lean file from [image-template.txt](image-template.txt).
`Image.decodes` and the size theorems are kernel checked. There is no pool or
padding word. `image_static` kernel-checks register footprints of the decoded
instructions, including no calls or indirect transfers other than `ret x30`.
The GP footprint case analysis follows the prototype audit and distinguishes
SP from XZR; no `validator/` lemma was changed or generalized.

[observed] [Abstract.lean](Lz4W/Abstract.lean) is an executable phased model.
Its state has the input cursor, logical output history, previous match start,
and phase. The phases are token, literal length, literal copy, offset, match
length, match copy, end checks, accept and refuse. A length phase is a macro
using the frozen `readLength`/`extension`; a copy phase handles a whole logical
run. Matches reuse the spec's periodic byte function. Machine transfer widths,
shortcut margins, wild writes and small-offset seeds are not in this model.

[observed] `turn_eq` proves one phased production agrees with `sequence` and
its semantic checks, despite earlier literal-capacity checking in the model.
`loop_eq` proves equality to `sequences` for **arbitrary** cursors, histories
and previous-match starts. `run_eq_decode` proves the requested equality for
**all** inputs and capacities, including empty input, canonical zero capacity
and both resource-limit failures. The recursion decreases remaining input;
there is no guessed global fuel. Kernel sanity examples cover overlap, exact
and spare capacity, invalid ending/offset, empty and extension cases.

[inferred] The model deliberately postpones offset validity until after match
length parsing, as the grammar does. The words may refuse the offset earlier.
The contract observes the refusal and memory frame, not which malformed
condition was diagnosed first. A refusal path can advance the abstract phases
to refusal without physically performing every abstract read.

## One invariant and public loop envelope

[inferred] [Split/Statements.lean](Lz4W/Split/Statements.lean) freezes the shared
`LoopInv c cut a s`. It carries once, at every checkpoint:

1. Bounds on the input cursor, output length and previous match start.
2. The cut's PC, abstract phase, live scalar values and guards learned before
   that cut. In particular the token cut requires `pos < n`; the shortcut cut
   retains its 17-byte input and more-than-32-byte output margins.
3. The unchanged source snapshot and image, the initialized and correct
   logical output prefix, and the memory/ABI frames from the original entry.
4. `Abstract.resume input cap a = Abstract.run input cap`: the remaining
   answer incorporates the entire prior parse history. It does not assume
   that answer is successful. Each path also supplies `Abstract.Steps` to its
   successor, rather than choosing an unrelated history.

[inferred] `HeadInv` is this same relation at the token cut. Intermediate
checkpoints retain the head's history, which lets token, extension and copy
proofs compose instead of asking each copy strategy to redo the earlier parse.
`PathSlice` consumes `LoopInv` at its checkpoint and restores it at a later
checkpoint or supplies `Exit`. `head_to_head` **already proves** the public
`HeadResult`: from a loop head, a positive actual run reaches the next head
with `HeadInv`, or establishes `Exit`. This end-to-end envelope is derived
from the local path hypotheses; it is not another open bridge or a task for
each path author. `seek_head` composes the remainder of a sequence once.

[inferred] The initialized prefix ends at the logical output cursor, not at
the farthest speculative store. A local match proof may temporarily extend a
physical initialized prefix past the logical match length, and must discard
that suffix on returning to `LoopInv`. Offset 16–31 copies must load/store
16 bytes sequentially; two loads before both stores would be wrong. The
8+8+2 shortcut has the same sequential obligation at offset 8–17.

[inferred] In the 3/5/6/7 seed, the effective history distances are 9/10/12/14.
`EffectiveDistance` and kernel theorem `seed_distance_valid` freeze the
multiple-of-period and at-least-eight facts. A small-copy proof must also show
that each seed byte and the following four-byte transfer use initialized
history, and that the read cursor retains the original match's phase. Merely
proving the adjusted distance is large enough is insufficient. Offsets 1/2/4
must establish their repeated pattern; offsets 8–15 use sequential eight-byte
transfers. Every strategy restores the same logical periodic output.

[inferred] The shared credit is
`1024*(n-pos) + 256*(cap-out.size) + 32*cutWeight + 64`.
Every nonterminal slice supplies a positive instruction count, a strictly
smaller successor credit, and `count + successorCredit ≤ currentCredit`.
Entry pays its count plus the first credit from `stepBound`; an exit pays
its entire count from the current credit. These are explicit proof obligations,
not a proved performance estimate or an extra caller precondition. The checked
assembly adds them and derives the frozen whole-call bound.

[observed] Frozen cut map, counted in the source and corresponding to the
identical 250-word image:

| Cut | Word index | Abstract phase / live facts |
|---|---:|---|
| token | 19 | token, input remains |
| shortcut | 26 | short literal copy, combined margins |
| literalLength | 52 | saturated high nibble, x7=15 |
| literalCopy | 64 | parsed literal length in x7 |
| offset | 108 | literals appended, token in x6 |
| matchLength | 123 | valid offset, saturated low nibble |
| matchCopy | 136 or 152 | length/offset; x10 is required only at 152 |
| endCheck | 236 | final literal count represented by min(15,count) |
| success | 243 | accepted logical output |
| refused | 234 | refused continuation; partial output unobserved |

[inferred] At match cuts x5 already names the **current** match's start, while
`Abstract.lastMatch` still names the preceding completed match. On completion
both agree again. At word 136, x10 has not yet been calculated; treating it as
live there would make the offset path's obligation impossible. These details
are part of the frozen relation, so later lanes need not invent competing
interpretations.

## Open statements, dependencies and price

[inferred] These are lane-sized assignments, not separate trackers. All
prices are lane-hours and all rows are 1–3 hours. The only open hypotheses of
`headline_of_slices` are `Slices` and `AbstractCorrect`; the latter is already
proved by `Abstract.run_eq_decode`. Every field of `Slices` is listed here.

| Slice | Frozen statements / work | Depends on | Price |
|---|---|---|---:|
| M | Shared placement/fetch, scalar/Q load-store byte facts, capacity frame and ABI helpers; reuse `readLE_byte`, `lane_load`, `writeLE_frame`, `Conformance.exec_frame` | exact image, statement | 1–2 |
| E | `EntrySlice`, `TokenParse`: size/zero cases, normal setup, token guards and all outgoing cuts | M | 1–2 |
| X | `LiteralExtension`, `MatchExtension`: terminated extensions, remaining-capacity arithmetic, truncation and oversize branches | M | 1–2 |
| S | `ShortRunShortcut`: 16 literal bytes, checked offset, 8+8+2 match, long/small departures | M; E/X interfaces | 1–2 |
| L | `LiteralWildCopy`, `LiteralTailCopy`: wild32 and exact 16/8/4/2/1, final-vs-offset departure | M | 1–2 |
| O | `OffsetCheck`: missing/zero/prehistory offset, short/long match departure | M | 1 |
| W | `MatchWideCopy`: offset≥16, sequential Q transfers, discard wild suffix | M | 1–2 |
| P | `MatchSmallCopy`: 1/2/4 patterns, 3/5/6/7 phase-preserving seed, 8–15 transfers | M, W's reusable periodic-transfer fact | 2–3 |
| T | `MatchTailCopy`: capacity guard, exact 16/8/byte copies, match-at-input-end refusal | M; periodic-transfer facts from W/P | 1–2 |
| R | `EndChecks`, `RefusalExit why` for every reason, `FinalReturn`; exact w0, strict actual-end rules and RET | M | 1–2 |
| I | Supply all fields, instantiate checked assembly, audit axioms and repeat image/repository checks | E,X,S,L,O,W,P,T,R | 1 |

[inferred] **Total remaining: 12–21 lane-hours.** The abstract-model theorem,
headline and assembly in this slice are complete. Allowing the originally
priced 2–4 hours for this first slice gives **14–25** for the program versus
PROTO.md's **12–24**. The modest upper increase prices the explicit frame,
return and shared-invariant work; the split removes repeated history proofs.
The small-offset seed remains the largest uncertainty. These are estimates,
not a promise that the unchecked word lemmas already exist.

[inferred] M should land first. E, X, L, O, W and R can then run in parallel
against these frozen interfaces. S can run against the E/X statements before
their proofs land. P can develop pattern/seed proofs while W establishes the
shared periodic transfer fact; T can develop byte/exact tails concurrently,
then consume those facts. I is the final join. No lane may strengthen `Entry`
or add a new replay/dispatch hypothesis to make its path easier. If a shared
interface is wrong, repair it once and report the change before dependent work.

[inferred] Refusal reasons cover empty source, noncanonical zero capacity,
literal extension input/capacity, literal input/capacity, missing/zero/prehistory
offset, match extension input/capacity, match capacity, match at input end,
short final literals and last-match distance. They all reach the same two-word
`Lfail` exit. Earlier paths prove the failed semantic condition and preserve
the root answer while moving to its refused cut. Initial n/cap-above-limit
branches are unreachable under `Entry`; `Abstract.run_eq_decode` still covers
those logical inputs. The refusal lemma is uniformly quantified over the
reason rather than duplicating the same RET proof fifteen times.

## Conditional assembly and trusted boundary

[observed] [Split/Assembly.lean](Lz4W/Split/Assembly.lean) proves:

```text
headline_of_slices : Slices → AbstractCorrect → Headline
headline_given_word_slices : Slices → Headline
head_to_head : Slices → HeadInv c a s → HeadResult c a s
```

[observed] The second theorem supplies the already-proved abstract equality.
`finish` uses strong induction on shared credit. `run_add`, `safe_append` and
`returns_prepend` compose actual executions, footprints and the last RET.
There is no extra global simulation, termination or refusal hypothesis outside
the listed fields. The checked axiom inventory contains only `propext`,
`Quot.sound` and, in the head-to-head composition, `Classical.choice`.

[inferred] The trusted boundary is Lean's kernel/standard axioms, the pinned
Arm64 decode/exec model and the frozen strict spec. The image-check script and
assembler connect the proved data to `decode.s`; they are byte checks, not
kernel proofs of the assembler. The Arm64 model has total byte memory; the
explicit entry permissions and run footprints express the actual access
contract. There is no claim about hardware faults, timing or caches.

## Reproduction

[observed] All Lean/Lake commands run **inside `validator-lz4w/`**, serially,
with one job/thread and the required guard. Both dependencies are path-only;
no network, remote command, clone, agent, stash or commit is used.

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/final-build.log lake build Lz4W
python3 check_image.py
```

[inferred] The real worktree index is read-only. Use the root-scoped isolated
index below so caps fixtures keep their own indexes. The temporary adapter,
index and objects all stay ignored under this package. Run from the repository
root; no real staging or commit occurs.

```sh
mkdir -p validator-lz4w/raw/check-bin validator-lz4w/raw/check-objects
python3 - <<'PYSETUP'
from pathlib import Path
root = Path.cwd()
raw = root / 'validator-lz4w/raw'
(raw / 'check-bin/git').write_text(f'''#!/bin/sh
if [ "$(pwd -P)" = "{root}" ]; then
  GIT_INDEX_FILE="{raw}/check-index" \
  GIT_OBJECT_DIRECTORY="{raw}/check-objects" \
  GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects \
  exec /usr/bin/git "$@"
else
  exec /usr/bin/git "$@"
fi
''')
(raw / 'check-bin/git').chmod(0o755)
PYSETUP
(
  export GIT_INDEX_FILE="$PWD/validator-lz4w/raw/check-index"
  export GIT_OBJECT_DIRECTORY="$PWD/validator-lz4w/raw/check-objects"
  export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
  git read-tree HEAD
  git add -- validator-lz4w/
  git diff --cached --check
)
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" npm run check
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --check
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --cached --check
```

[inferred] The final handoff reports the commands' observed results. The final
Lean/axiom log is `raw/final-build.log`; repository output is
`raw/final-check.log`. A literal all-source scan and the axiom inventory should
be repeated after later word proofs replace hypotheses.

[observed] Frozen source SHA-256 values at this handoff:

- `Lz4W/Statement.lean`: `1dcd69ce285899e5e18bd843d91068dfc433cff39d97baef9c42f87e00bd9fb3`
- `Lz4W/Split/Statements.lean`: `beaca6ab156a2ab598d1beb85648b26446b48692e9a1867721b9c602e7c57cea`
- `Lz4W/Abstract.lean`: `ccb5932616463f559a3317beeb9eca2aaa94ffa3ea744421875c8d3f0fe006e7`
