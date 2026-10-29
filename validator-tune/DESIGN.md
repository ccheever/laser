# Layer 3: checked post-clean instruction recipes

**Status:** Draft
**Author:** Codex, lane sc-tune
**Date:** 2026-10-29 UTC

[inferred] This lane follows the orchestrator's funded route (b). The lane
brief attributes “B for now, maybe layout proof later” to ccheever on
2026-10-28; this document does not independently confirm that attribution.
Block layout and identifier tables are excluded. No existing proved module,
headline, frozen IR, or experiment source is edited.

## Governing context

[observed] `llp/foundation/` is empty. The root is Draft. The relevant
implemented boundaries are LLP 0002.003
[§3.1](../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base),
[§3.3](../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary),
[§3.4](../llp/0002.003-validated-native-backend.rfc.md#34-producers), and
[§3.6](../llp/0002.003-validated-native-backend.rfc.md#36-benchmark-discipline).
LLP 0002.003.001 [§7.2](../llp/0002.003.001-s4-search-record.research.md#72-promotion-and-inlining-on-v2-and-the-table-free-control)
records the table-free endpoint. Only development inputs and goldens were
opened. Hand-off from `llp-orient`: none; the brief authorizes these artifacts.

## Measured gap

[observed] Start: **2026-10-29 01:28:12 UTC** (`date -u`). Sources are
`screen.py`, `raw/tune/{safe-results.json,safe-1.jsonl,safe-2.jsonl}` and
`*-steps.json`. Each cell is a median of nine rotated process medians,
50 iterations and five warmups, `bench/run.mjs --unofficial`. The brief's
`showcase/lexer/run.mjs` does not exist; the existing harness is
`showcase/lexer/bench/run.mjs`. Ratios are same-session arm (c).

| Transformation after promotion-clean | Alone, sessions 1 / 2 | Cumulative, sessions 1 / 2 | Code words, cumulative |
|---|---:|---:|---:|
| Clean baseline | 1.8285 / 1.9013 | 1.8285 / 1.9013 | 6,027 |
| Operand and result routing, dead GP/flag writes | 1.7790 / 1.7905 | 1.7371 / 1.7872 | 4,750 |
| Indexed addresses | 1.9063 / 1.8917 | 1.7505 / 1.7341 | 4,655 |
| NZCV branches | 1.7991 / 1.7809 | **1.5969 / 1.6015** | **4,419** |
| Immediate/width recipes | 1.8707 / 1.8570 | 1.6372 / 1.5912 | 4,390 |
| Load scheduling | 1.8923 / 1.9041 | 1.6250 / 1.6299 | 4,390 |
| Caller-home reuse plus routing | 1.7596 / 1.7662 | 1.5385 / 1.5944 | 4,401 |
| Fixed-extent selected target | — | **1.6005 / 1.5915** | **4,419** |
| Historical V2 final-state control | 1.6518 / 1.6443 | — | historical binary |
| Historical PARITY range control | 1.4138 / 1.3998 | — | historical binary |

[observed] Final corrected sources are `raw/tune/safe-results.json` and
`safe-{1,2}.jsonl`: **306/306** successful timing rows, 17 arms per session.
The whole fixed-extent target is **4.85354 / 4.85408 ms**. Routing exposes
**95** indexed folds; that matcher finds zero on clean alone. Counters record
**133,065,920** instructions for clean and **99,169,949** for tuned: a 25.47%
reduction (`{clean,tuned}-dynamic.json`). Thirty-four ordinary/counter binaries
passed the complete span suite before these sessions: 310 dev files, one
concatenation and 32 golden files, **343 comparisons per binary**. Applicable
binaries also passed all 32 expected golden projections. Arm (c) is an explicit
member of the equality set, whose original harness oracle is arm (b).

[observed] An earlier, rejected screen and focused pair are preserved in
`raw/rejected-movk/`. The focused pair measured the exact fused newline recipe
alone at about 0.15× saved, but only **0.0298 / 0.0294×** additional once the
recipe stack was present. This is diagnostic evidence on the earlier stack,
not a final-image performance claim. The loop recipe is omitted.

[observed] That first screen used the existing experimental result-routing
helper, which retargets an implicit read-modify-write `movk`. At source words
3390–3394 it can replace a complete all-ones construction with a final
`movk x15, #65535, lsl #48`, leaving arbitrary lower bits. The concrete ISA
counterexample is proved in `STune/RecipeRegression.lean:26` (standard axioms
only). The first timed image `f60df65b…` is rejected. The package-local
`screen.route_results` excludes MOVK producers; all affected binaries were
rebuilt, span-checked and timed again. No existing experiment file was edited.

[inferred] The baseline-to-endpoint gap in the final sessions is
**0.4147 / 0.5015×** arm (c). The chosen image recovers **0.2280 / 0.3097×**,
leaving **0.1867 / 0.1917×** to the PARITY range control. Shared Studio B
variation is visible even between byte-identical no-op ablations. No row is
discarded. The historical final-state/PARITY difference mixes shape,
allocation, caching and scheduling; it is **not an isolated causal shape
measurement**. Existing arithmetic-range matchers require the diamonds from
PARITY's table-removal control, not clean's Boolean CFG. No isolated shape or
arithmetic-range speedup on clean is claimed. Establishing one would require
a new shape/semantic-fusion producer and lies beyond the selected layer.

## Choice and price

[inferred] Choose **routing + indexed addressing + NZCV branches**, applied
as an image-to-image step after `SClean.lexer_clean_refines`. The producer
never invokes the deferred layout pass. It checks that the threshold pool
and padding remain byte-identical. No extra tables, allocation, home reuse,
loop hoisting, source shape changes or scheduling are in the target.

| Candidate | Proof composition and estimated lane-hours | Decision |
|---|---|---|
| Routing | New symbolic/live-value replay after clean; 6–10 h | Include |
| Indexed addresses after routing | Same replay, address-expression soundness; +2–4 h | Include |
| Flag branches | Same replay, Boolean/NZCV congruence; +3–5 h | Include |
| Caller homes | New interprocedural placement and spill invariant; +10–20 h | Defer: marginal gain small |
| Scheduling | Block permutation and safety-order proof; +4–8 h | Reject: no measured gain |
| Immediate/width recipes | Scalar normalization extension; +2–4 h | Reject: cumulative slowdown |
| Fused newline | Separate cross-block loop simulation; +4–8 h | Defer: only ~0.03× incremental |
| PARITY shape | Re-enters source semantic refinement; 20–40 h | Potential >0.15×, but confounded; next integration/shape study |
| Arithmetic ranges on clean | New CFG match/semantic fusion; 4–10 h | No applicable direct matcher; not selected |

[inferred] These are prospective prices, not measured proof costs. The
selected bundle's estimated 11–19 h buys ~0.23–0.31×, roughly 0.012–0.028× per
proof-hour. Source shape may exceed the 0.15× threshold but has weaker
marginal evidence and a larger proof interface. No earlier proof is reopened.

## Exact target

[observed] `raw/tune/tuned.bin`: **6,105 total words**, **4,419 code words**,
**1,608 zero gap words**, the original **309-byte pool + three padding bytes**.
SHA-256: `1d99836c6885d4f59027925249aef8bcc1be303cf5ce0aaba5c8294d80d5428b`.
`raw/tune/bins/{tuned,tuned-count}` are the normal/counter executables.
The gap is outside the code bitmap; pool byte offset **24,108**, total extent
**24,420 bytes**, frames **25,904 bytes** all retain the clean caller ABI.

[inferred] Keeping the pool and extent fixed is a lane decision. It adds no
executed instruction, buys a simpler admitted-source overlay, and was timed
as the actual target. It is padding after compacted code, not block layout.

```lean
STune.lexer_tuned_refines : Refines lexerS3 tunedImage.toArtifact
```

## Proof architecture and reuse

[inferred] The certificate proposes only a zero/one position map, basic-block
boundaries and liveness. Lean re-decodes literal words, rechecks relocation,
recomputes effects and symbolically interprets scalar/address/branch recipes.
No Python Boolean is a theorem premise. The proof must still lift the checked
finite facts to **actual** safe execution; a successful checker is not itself
the headline. All remaining semantic obligations are named in the reduction.

[observed] Reuse points at lane start:

| Interface | Use |
|---|---|
| `validator-clean/SClean/Headline.lean:18` | Unconditional clean refinement |
| `validator-clean/SClean/ExecutablePath.lean:97` | `from_completion`: actual located safe clean trace |
| `validator-clean/SClean/ScalarExecution.lean:76` | `compile_holds`: fixed ISA scalar semantics |
| `validator-clean/SClean/Normalize.lean:113` | `Term.normalize_eval`: proved normalizer |
| `validator-clean/SClean/IRReplay.lean:15` | Relocated-heap IR replay, including initialized safety |
| `validator-clean/SClean/RelocatedHeap.lean:16` | Named-region memory relation |
| `validator-promote/SPromote/DecodeSound.lean:38` | Bounded decoder checks |
| `validator-clean/SClean/ReservedPath.lean:19` | Actual-path reserved state preservation |
| `validator-promote/SPromote/Observation.lean` | Output-byte and ghost observation congruence |
| `validator-promote/SPromote/CompletionUnique.lean:17` | Universal completion ABI by determinism |
| `validator/Validator/Lower/FragmentV1/Paths.lean:71` | Fetch/code validity from placement and safe path |
| `validator/Validator/Showcase/FragmentV1Machine.lean:671` | Exact frozen `Refines` type |

[inferred] Source admission uses a clean overlay at the same image base,
with the same pools and extent. The source path is obtained from the closed
clean theorem. The target path is the fixed projection of the actual source
PC trace. Link values need code-origin transport even with fixed extent:
compacted call return coordinates differ. The split must retain this burden,
as well as target safety and initialized output equality.

## Milestones

[inferred] Initial budget: M0 0.5–2 h; M1 2–3 h; M2 1–2 h; M3 0.5 h.
The eight-hour stop is **09:28:12 UTC**, earlier than the absolute 09:45
UTC deadline. A frozen, building split after reporting is an authorized
stop. Later row-lane estimates will be in SPLIT.md; integration remains
provisionally 8–16 h beyond this layer and may need a distinct shape layer.

[observed] M0 first closed at **01:39:28 UTC**; the MOVK defect reopened its
candidate selection. Corrected M0 timing completed at **02:01:17 UTC**, within
the two-hour box. Producer, comparison and timing stamps are in
`raw/tune/milestones.txt`. M1 work overlapped that correction.
