# NEON direct-scan proof design

**Status:** Draft; phases 1–2 only; semantic rows open
**Author:** Codex, lane sc-dscanpf, Studio B
**Date:** 2026-10-30

## Scope and governing context

[observed] The lane brief authorizes this package, its design, literal checks,
split, assembly and non-vacuity evidence. No previous proof, headline, frozen
IR, experiment producer or staged input is changed. `llp-orient` found an empty
`llp/foundation/` and a Draft root/current corpus. The relevant implemented
boundary is LLP 0002.003 [§3.1](../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base),
[§3.3](../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary),
[§3.4](../llp/0002.003-validated-native-backend.rfc.md#34-producers), and
[§11.8 decision 7](../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route).
LLP 0002.003.001 [§7.11–§7.13](../llp/0002.003.001-s4-search-record.research.md#711-route-b-layer-3-recipes-proved)
and the shape/tune designs supply the image-to-image composition pattern.
The `style` skill applies to the package structure. Hand-off: none.

[observed] The existing source theorem is
`SShape.lexer_shaped_refines : Refines lexerS3 shapedImage.toArtifact`.
The [Studio A record](../showcase/lexer/bench/recorded/2026-10-30-studio-a-dscan.md)
reports dscan-all at 0.986–1.001× arm (c). No timing, corpus selection, remote
execution or headline closure is part of this lane. The canonical input,
observation, safety and ABI clauses are retained.

## D0: actual word-level entry contract

[observed] `SDscan/Contract.lean` checks `paddingBytes = 64` and
`paddingByte = 10` by `rfl`. `machine_byte` transports every source byte
at offsets below `n+64` from the caller's `InputContract` through the actual
`MachineEntry`. `machine_padding` consequently proves that the **initial
machine memory**, rather than just an abstract source buffer, holds LF at
`source+n+i`, for every `i < 64`.

[observed] In particular these lemmas instantiate directly at
`SShape.Run.target`, with the existing run's `contract`, `machine` and `entry`
fields and `image := SShape.shapedImage`. No additional hypothesis is needed
at the shape proof's actual entry state.

[observed] `source_initialized` proves the actual initialized ghost is true
on the same entire region. `source_read` proves `FragmentV1Machine.AccessAllowed`
for any positive-width read with `offset+width ≤ n+64`, using the actual
canonical entry snapshot, source-region extent and no-wrap facts. There is
no 16-byte alignment premise. This applies to a 16-byte load at a cursor and
the identifier's second 16-byte load at cursor+1: their union is **17 bytes**.
`Arm64.execMemory` implements Q loads with `Mem.readLE address 16`, and
`Lower.accesses` records all 16 bytes. The entry contract therefore passes D0.

[inferred] Entry availability is not a loop invariant by itself. Each row
must carry immutable source bytes and initialized ghosts through actual
prefixes, recover the source descriptor and cursor from real frame/register
values, and establish each vector iteration's bounds. The LF sentinel stops
the root/identifier scans by `n`; a cursor advanced by 16 is allowed only
after showing no stopping byte in the current block. The quote loop is also
guarded by its trimmed logical end. None of these contextual facts is added
to `Run` as a premise.

## Exact image and the sparse bitmap issue

[observed] `ImageData.lean` quotes changed 64-word chunks over the already
proved shape bundle. The final 6,105 words have SHA-256
`15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806`.
The extent is 24,420 bytes; the original 309-byte pool remains at byte 24,108,
followed by its original three padding bytes. The frame remains 25,904 bytes.
`ImageCheck.lean` checks the complete staged literal in the kernel and hashes
the reconstructed bytes using the same IO provenance pattern as shape.

[observed] The experiment JSON counts **4,406 marked code words**, with
holes at word 4359 and [4376,4392); its last marked word is 4422. Canonical
`FragmentV1Machine.Compatible` requires a **prefix** bitmap through
`PlacementLaws.bitmap`. Thus its sparse measurement bitmap cannot itself
inhabit the canonical refinement type. The proof artifact uses a 4,423-word
prefix (17 additional marked zero words), preserving **every staged word**,
entry offset, pool address, frame parameter and calling convention. This is
a proof-side fetch permission superset, not a new machine image. The staged
JSON and `.words` files remain byte-identical and retain their original labels.

[inferred] Zero holes must never execute. The package deliberately supplies
no fabricated intentions and no `ImagePlacement` instance that would claim
the zero holes decode. Row witnesses must prove actual `Word.Decodes` and
`Word.InCode`, or the equivalent fetched encoded execution, at every visited
PC. Decode excludes a visit to any undecodable zero word. Canonical compatibility
and universal caller coverage are already proved for every intermediate image;
this bitmap choice does not add caller assumptions.

## Chosen substitution and composition

[inferred] Choose **scan-loop simulation against the scalar continuation**,
with one complete image-to-image transfer per physical site. Each row recovers
the predecessor's actual fetched safe source path, compresses repeated scalar
iterations into NEON iterations, and rejoins at the unchanged physical PC.
`ScanSpec.lean` fixes the byte predicates, least-boundary statement and site
coordinates. It does not assert the scalar or NEON implementation correct.

| Cut [observed] | Before → after | New execution / unchanged continuation, word indices |
|---|---|---|
| 0 | shape → helper only | helper entry 1832; new [1832,1875); resume 1889 |
| 1 | helper → both identifiers | inline entry 3360; new code ends 3403; resume 3446 |
| 2 | identifiers → identifiers + quote | branch 3669 → gap [4392,4423); hit resumes 3677; exhausted resumes 3719 |
| 3 | previous → exact dscan-all | branch 76 → gap [4360,4376); resume 84 |

[observed] The literal unchanged-word certificate checks the exact complement
of each cut's changed ranges, including gap, pool and padding words. No
relocation is performed: all pre-existing branch offsets, saved link payloads,
frame offsets and PC coordinates stay fixed. This avoids re-proving the
earlier layers' relocation and compiler certificates.

[inferred] The two identifier rows are separate because their register and
frame contexts differ, despite identical classifiers. In each, prove the
least stopping cursor, hyphen lookahead and clamping to the scalar limit;
then preserve the live registers, flags and frame values demanded by the
unchanged continuation. For quote, preserve closing/escape/error dispatch,
the delimiter byte in x4/x22, the updated cursor and flags on the hit path.
On exhaustion, the target may advance x11 past the trimmed end by up to 15;
prove that value dead along the refusal continuation. Do not require equality
of that dead cursor or of omitted scalar temporary homes.

[inferred] Each row owns its whole contextual transfer, including unchanged
instructions before and after the site, all load/store permissions, complete
token/refusal observations, immutable bytes, SP, original LR, x18/x29,
scalar callee saves and full v8–v15. A register operand audit alone proves
none of those execution facts. In particular, omitted scalar-loop stores
can leave private home bytes different; continuation liveness must justify
the difference instead of assuming full heap equality.

[observed] `Reference` proves every admitted target has an admitted predecessor
overlay, preserving all public bytes and padding. `SourceIR` proves frozen-IR
replay back to the original caller memory. `SourceWitness.paired` obtains a
source completion from a predecessor refinement; `SourceWitness.path` exposes
its actual decoded, safe, fetched, returning path without any target premise.
`Split.refines_of_transfer` then derives the next **canonical** refinement.
`Split.lexer_dscan_refines_of_rows` composes all four cuts after shape.

[inferred] This split deliberately uses existential complete target executions,
so the rows do not have to agree on a speculative deterministic target trace
or an unproved liveness table. Each `MachineCompletion` binds every conclusion
to one target fuel/final state. The predecessor completion, not a predecessor
headline or another row proof, is the row's source premise. All four rows can
therefore be developed independently. Literal word equality and public-byte
overlay transport are closed here; dynamic contextual transport remains each
row's responsibility.

## ISA lemma inventory

[observed] No new ISA form is needed. The following definitions are pinned in
`Validator/Arm64/{Neon,Memory,ALU,Exec,Types}.lean`; the model has execution
examples, but those examples do not supply universal instruction bridges.
Search also found substantial reuse in
`Validator/Showcase/{LaneLemmas,ClassifierProof}.lean`.

| Operation | Already available [observed] | Required row-level bridge [inferred] |
|---|---|---|
| Vector lanes / MOVI | showcase `pack_extract`, `lane_pack`, `lane_splat`; ISA `lanes` uses a fold of shifted ORs | `Arm64.lanes 8 f = Showcase.pack 8 16 f`, lane extraction and MOVI splat, with actual register updates and PC advance |
| CMHI, CMEQ | ISA `execVecCompare`; showcase `lane_zip`, `alpha_lanes`, `ident_lanes`, 256-byte alpha/digit identities | ISA comparison result lanes are `truthByte` of the unsigned comparison/equality; transfer to showcase `vgt`/`veq` |
| ORR, AND | showcase `lane_or`, `lane_and`, `truth_or`, `truth_and` | `execVecLogical` reads the pre-state operands, writes only its destination vector, preserves flags/memory/other registers; compose the pinned classifier with aliasing destinations |
| SHRN #4 | showcase `shrn_truth`, `vector_distance`, `mask_distance` | ISA eight-halfword fold equals showcase's sixteen packed truth nibbles; low 64 bits hold nibble i at bit 4*i; upper 64 bits clear |
| UMOV D[0] | ISA `.vecToGP .x64 64` execution is low-lane extraction | Read exact low 64 bits after SHRN into x0, preserve vector file/flags/memory and unrelated registers |
| MVN / RBIT / CLZ / LSR #2 | scalar ISA functions; `BitVec.ctz x = x.reverse.clz` is **definitionally true** in pinned Lean; showcase `ctz_characterization`, `mask_distance` | Execute the exact scalar sequence: identifier complements the **64-bit extracted mask**, line/quote use positive stop masks. Prove zero-mask backedge vs nonzero hit; distance is first matching byte, 0..15. No new CTZ theorem is needed |
| Unaligned LDR Q | ISA `execMemory`; showcase `readLE_byte`, `lane_load`; D0 `source_read` | The actual Q load writes the addressed 16 bytes into its vector; relate `Arm64.lane` to showcase lane notation, prove cursor+1 lookahead addressing and live-state framing |
| Branches, CSEL, increments | existing generic scalar/path lemmas | First-hit/empty-block progress, no integer/address wrap, limit clamp, hit flags and the exact physical continuation PCs |
| Reserved state | existing scalar reserved checks/path lemmas | Local `ReservedInstruction` proofs for new vector compare/logic/MOVI/SHRN/UMOV/Q-load forms using actual destinations; do not weaken the old checker |

[inferred] Also prove LF terminates each predicate, block induction and finite
progress from `n-start`, and the scalar-loop specification at its real context.
The quote row must derive that no LF occurs before the trimmed line end; global
UTF-8 validity alone does not give that fact. The identifier row must account
for lookahead across the logical scan limit, with the final result clamped.
These are contextual proof obligations, not missing ISA forms.

## Fetch and coverage at gap blocks

[observed] Source-to-gap branches are at 76 and 3669. New code occupies
[4360,4376) and [4392,4423); each block's internal backedges/hit branches and
external rejoins are pinned by the literal. `compatible` and `coverage`
already establish the canonical prefix, pool separation and existence of
admitted entries for all images.

[inferred] The line/quote rows must establish actual entry PCs, every load and
backedge's decoded word, the correct hit branch, and the rejoin. `Word.Decodes`
must use placed **machine memory**, retained after each safe store. `Word.InCode`
must concern the actual path, including both gap blocks and excluding holes.
Use `Word.placed_exec`, `SClean.ExecutablePath.Runtime.after`, and generic
completion lemmas. `Fetch.decoded_of_check` already derives actual fetching
from static per-visit literal/PC checks, preserved placement and a safe path;
it does not assert any gap-block branch or loop invariant. A prefix bitmap or 80 successful decoder results alone
does not establish these dynamic facts.

## Frozen rows, prices and risks

| Row [inferred] | Lane-hours | Principal work / risk |
|---|---:|---|
| `HelperIdentRow` | 3–5 | Scalar helper invariant, 17-byte lookahead, classifier/SHRN bridges, dead homes, returning helper context |
| `InlineIdentRow` | 3–6 | Same predicate in the larger scan-line context; proving frame/cursor origins and live continuation values |
| `QuoteRow` | 3–6 | Trimmed-end invariant, LF sentinel, delimiter/escape/refusal joins, overshooting dead cursor on exhaustion |
| `LineRow` | 2–4 | Root loop bound, LF first-hit induction, gap fetch, clamp and continuation transport |
| Integration / axiom audit after rows | 1–3 | Resolve any shared bridge duplication, replay complete package, install the eventual unconditional headline |
| **Additional proof funding** | **12–24** | **11–21 row-hours + 1–3 integration** |

[inferred] Estimates include ISA bridges, dynamic unchanged-word transport,
safety and ABI in each row; there is no unpriced universal “glue row”. They
assume the existing scalar/source-path infrastructure is reusable. A shared
bridge library can reduce duplicate effort, but that is an integration
optimization, not a row premise. These whole-completion cuts exceed the
preferred 1–3 h size; pretending they are smaller would hide contextual work.
Uncertainty remains about a factor of two, as in DSCAN.md's 12–30 h sketch.
This design/split lane and later S6, receipt/deployment integration or new
performance claims are excluded from the additional proof price.

[inferred] **Riskiest: QuoteRow.** Its NEON mask is simple, but correctness
depends on the trimmed-line invariant and on asymmetric hit/exhaustion joins.
A proof that equates every cursor/private home would be false on exhaustion.
The inline identifier's larger live context is the second risk. Return an
interface obstruction to the orchestrator; do not strengthen the headline.

## Reproduction

[observed] From `validator-dscan/`, `PYTHONDONTWRITEBYTECODE=1 python3 generate.py
--check --regenerate` replays the existing assembler/producers into this
package's ignored `raw/regenerated/`. All five variants' `.words`, `.json`
and `.bin` files compare byte-for-byte with the staged originals. The audit's
complete parsed JSON values compare equal; its register counter key order
depends on Python set iteration, so report serialization can differ. No
staged file is rewritten or re-blessed. The exact changed ranges and 80
distinct decoded new words are retained.

[observed] Final guarded build, concrete non-vacuity and repository gate
results are recorded in [SPLIT.md](SPLIT.md).
