# Layer 4: table-free Boolean CFG and scan-loop fusion

**Status:** Draft
**Author:** Codex, lane sc-shape
**Date:** 2026-10-29 UTC

[inferred] The orchestrator brief funds source-shape work and requires an eight-hour stop. Its attribution of human authorization is not independently confirmed here. No layout pass, identifier table, frozen IR change, earlier proof edit, staging or commit is part of this layer.

## Governing context

[observed] `llp/foundation/` is empty; the root is Draft. The context pack covers `validator-shape/` and the two route-(b) scripts. Governing constraints are LLP 0002.003 [§3.1](../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base), [§3.3](../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary), [§3.4](../llp/0002.003-validated-native-backend.rfc.md#34-producers) and [§3.6](../llp/0002.003-validated-native-backend.rfc.md#36-benchmark-discipline). LLP 0002.003.001 [§7.2](../llp/0002.003.001-s4-search-record.research.md#72-promotion-and-inlining-on-v2-and-the-table-free-control) records the table-free endpoint. The scope fence permits the bounded verified fragment backend. The only documentation additions are those requested by the brief. Hand-off from `llp-orient`: none.

## Measured gap

[observed] Start (`date -u`): **2026-10-29 19:19:11 UTC**. Final M0 target construction: **19:30:39 UTC**; selection timing finished **19:29:04 UTC**. The final sessions are `raw/shape/final-{1,2}.jsonl` and `final-results.json`, produced by `screen.py` with `bench/run.mjs --unofficial`: nine rotated rounds, 50 iterations/process, five warmups, reversed order in session two. No build, Lean elaboration or comparison ran during these final sessions. The earlier `screen-*` pair is diagnostic: construction overlapped part of its first session. No final claim uses that pair.

| Image / change | Session 1 /c | Session 2 /c | Saved /c, S1 / S2 | Code words |
|---|---:|---:|---:|---:|
| Tuned baseline | 1.5681 | 1.5774 | 0.0000 / 0.0000 | 4419 |
| Newline fusion alone | 1.5263 | 1.5378 | 0.0419 / 0.0396 | 4412 |
| 15 interval fusions alone | 1.5693 | 1.5812 | -0.0011 / -0.0038 | 4368 |
| 4 letter/word dispatch fusions alone | 1.4805 | 1.4768 | 0.0876 / 0.1006 | 4366 |
| Caller homes alone | 1.5794 | 1.5818 | -0.0112 / -0.0045 | 4548 |
| Descriptor caching alone | 1.5368 | 1.5394 | 0.0313 / 0.0380 | 4482 |
| Load scheduling alone | 1.5644 | 1.5616 | 0.0037 / 0.0158 | 4419 |
| Newline + intervals | 1.4808 | 1.4787 | 0.0873 / 0.0986 | 4361 |
| Previous + caller homes + routing cleanup | 1.5158 | 1.5095 | 0.0523 / 0.0679 | 4368 |
| Previous + descriptor caches | 1.4451 | 1.4486 | 0.1230 / 0.1287 | 4426 |
| Previous + scheduling | 1.4470 | 1.4419 | 0.1211 / 0.1354 | 4426 |
| Alias-resolved state + descriptor caching alone | 1.5579 | 1.5590 | 0.0102 / 0.0184 | 4507 |
| Previous + routing cleanup | 1.5498 | 1.5429 | 0.0183 / 0.0345 | 4364 |
| **Selected: dispatch + newline** | 1.3941 | 1.3944 | 0.1740 / 0.1830 | 4359 |
| Selected + interval fusions | 1.3997 | 1.4056 | 0.1684 / 0.1718 | 4324 |
| Previous + descriptor caching | 1.3779 | 1.3769 | 0.1902 / 0.2005 | 4379 |
| Previous + scheduling | 1.3716 | 1.3754 | 0.1965 / 0.2020 | 4379 |
| Historical table-free PARITY control | 1.3641 | 1.3625 | 0.2041 / 0.2149 | historical |

[observed] Final sessions contain **342/342** successful rows with 1,451,061 consumed bytes, 259,741 tokens and zero refusals. The concatenation SHA-256 is `eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`. Thirty-nine binaries passed **343 span comparisons each** before timing (310 dev files, concatenation, 32 goldens); all 38 applicable normal/counter experiment binaries passed all 32 expected golden projections. Logs are `verify-d4168380b15a-*`; `checked.json` binds their hashes. The selected alias `shaped` and its counter were subsequently checked identically (`verify-3f096b14079b-*`), bringing the named checked set to 41. Arm (c) is the explicit equality oracle. No held-out inputs were opened.

[observed] The selected normal image is byte-identical to timed `shape-loop`. It takes **4.06056 / 4.05225 ms**, versus tuned **4.56746 / 4.58392 ms** and PARITY **3.97310 / 3.95935 ms**. Basic-block counters remove **13,141,443** instructions: 99,169,949 → **86,028,506**. Newline alone removes 10,129,513; dispatch alone removes 3,011,930. Sources: `*-dynamic.json`, `*-counts.txt`, `*-blocks.json`.

[inferred] The selected bundle saves **0.1740 / 0.1830×**, closing **85.3% / 85.2%** of this session’s tuned→PARITY gap. Its residual is **0.0300 / 0.0320×**. This directly isolates a useful subset of PARITY-like source shape on tuned. It does not establish a complete causal decomposition of the historical PARITY source, allocator and schedule: those pipelines differ. The measured interactions are substantial (dispatch and newline together exceed their isolated sum); these are ablations, not additive cycle shares.

[observed] A follow-up pair isolates PARITY’s loop-invariant descriptor/address hoister on tuned and cumulatively on shaped (`hoist-{1,2}.jsonl`, 108/108 rows). Tuned is **1.5592 / 1.5726×**, shaped **1.3987 / 1.4049×**, hoist alone **1.5749 / 1.5741×**, shaped + hoist **1.3793 / 1.3929×**. All four new normal/counter binaries passed the same 343 span and 32 projected-golden checks first (`verify-c22911af3430-*`). This adds only **0.0194 / 0.0120×** after shaped and is slower alone; it is deferred. The final named checked set is **45** binaries. These follow-up sessions ran with no Lean/build/comparison workload from this lane. Selected shaped remains ≥0.16× faster than tuned in this independent pair.

## Choice and price

[inferred] Choose an **image-to-image** step after `STune.lexer_tuned_refines`: replace four pure ASCII letter/word control-flow regions with arithmetic predicates, and shorten the guarded root newline loop. The load guards, input cursor, call protocol, frame offsets, memory stores, original constant pool and extent remain. No cache, allocation or scheduling change enters the target. This achieves the requested ≥0.10× with a smaller proof than reproducing all of PARITY.

| Candidate | Composition / prospective lane-hours | Decision |
|---|---|---|
| Four dispatch CFGs + guarded newline loop | After tuned; actual-path macro replay, live scratch agreement, relocated links; **10–18 h rows + 2–4 h integration** | Select: ~0.18× |
| 15 individual interval fusions | Same source overlay and live replay; **+3–6 h** | Slower alone and after selected shape |
| Caller-home reuse | New call placement/spill invariant, **+10–20 h** | Slower in direct screen |
| Descriptor and loop caching | Entry/backedge availability, alias framing and call invalidation, **+6–12 h** | Only ~0.02× incremental after shape/ranges; defer |
| State aliases and write-through caching | Same cache invariant plus root/scanner alias widths, **+8–16 h** | ~0.01–0.03× alone; defer |
| Load scheduling | Commutation/dependency proof, **+4–8 h** | ~0.00–0.02×; defer |
| Full PARITY-like IR rewrite | Own refinement to frozen IR, generic lowering, fresh route-(b) instances; **20–40 h shape + 10–20 h caller homes**, before replay/integration | Not needed for selected gain |

[inferred] These estimates price the proof interfaces, not measured effort. The selected bundle buys approximately 0.008–0.015× per proof-hour including integration. The remaining measured endpoint gap is below 0.05× here; that does not bound later gains from other endpoints.

## Exact target

[observed] `raw/shape/shaped.bin`: **6,105 total words**, **4,359 code words**, **1,668 zero gap words**, the original **309-byte threshold pool + 3 padding bytes**. Pool byte offset **24,108**, total extent **24,420 bytes**, frame **25,904 bytes**. SHA-256: `19a107f43d90f4a698555f82efd6f69f8974b2da8c0362fb749d348ef76a3480`. Normal/counter binaries are `raw/shape/bins/{shaped,shaped-count}`. `ImageCheck.lean` checks every constructed byte and the SHA.

```lean
SShape.lexer_shaped_refines : Refines lexerS3 shapedImage.toArtifact
```

[inferred] This is the eventual unconditional headline. At the split, only `SShape.Split.lexer_shaped_refines_of_rows` is claimed; the four universal rows remain open. No conditional theorem is presented as the unconditional headline.

## Proof architecture and reuse

[inferred] Python proposes physical positions, source liveness and variable-width source-trace emissions. Lean re-decodes the literal words and rechecks every source site, branch relocation, live demand and macro entry. Pure CFG byte checks execute the fixed ISA, with input-dependency coverage; they do not by themselves prove universal machine refinement. The source is the actual safe located tuned path obtained from its unconditional headline. The deterministic target projection emits an entire pure macro at its source entry, skips its interior, and emits the newline recipe in guarded pieces. Four rows carry control, safety, complete output memory/initialization and returned scalar/ABI values.

| Existing interface (file:line) | Reuse |
|---|---|
| `validator-tune/STune/Headline.lean:18` | Closed source refinement |
| `validator-clean/SClean/ExecutablePath.lean:97` | Generic actual located safe path from a completion |
| `validator-tune/STune/Lookup.lean:37` | Source chunk lookup into actual intentions |
| `validator-promote/SPromote/DecodeSound.lean:38` | Kernel decoder chunk checks |
| `validator-promote/SPromote/Static.lean:162` | Typed uses/definitions, including flags |
| `validator-clean/SClean/IRReplay.lean:15` | Generic relocated-heap frozen-IR replay |
| `validator-clean/SClean/ReservedPath.lean:19` | Actual instruction reserved-state preservation |
| `validator-promote/SPromote/Observation.lean:1` | Output-byte and initialized-ghost observation congruence |
| `validator-promote/SPromote/CompletionUnique.lean:17` | Universal completion ABI by determinism |
| `validator/Validator/Lower/FragmentV1/Paths.lean:71` | Safe located word path to fetched encoded path |
| `validator/Validator/Showcase/FragmentV1Machine.lean:671` | Canonical frozen `Refines` |

[observed] For an IR-level alternative, the lowering theorem is generic (`validator-s4homes/S4Homes/Recipe/Headline.lean:24`, `rows_of_compile`), but its compiler result still needs new checked literals. Layer 1’s frozen source-to-inlined-program proof and compiled image are instance-specific (`SInline/Stage/LexerData.lean:10`, `SInline/Headline.lean`); they cannot be applied to a newly rewritten program by name. Layers 2a/2b/3 contain generic decoder, scalar, path and memory lemmas, but their allocations, certificates, block lookups and closed headline proofs pin literal source/target images (`SPromote/Static.lean:107`, `SClean/Headline.lean:18`, `STune/Certificate.lean:77`, `STune/Headline.lean:18`). A new IR needs new semantic substitution, compilation facts, images, all those literal certificates and checker instances, placement and row proofs. “Re-run the checkers” alone does not regenerate a refinement theorem. The selected image step reuses the closed chain intact.

[observed] The first attempted `FastPlacement` proof rejected the four new ORR immediates because `Encode.reserved` accepts logical operands only in shifted-register form (`validator/Validator/Lower/FragmentV1Encode/Reserved.lean:15`). This is a false sufficient-check result, not a refutation of refinement. `SShape/Placement.lean` proves logical reserved-state preservation directly against the existing `Arm64.exec`, extends the local sufficient checker and assembles the unchanged semantic `ImagePlacement` contract. No earlier checker or semantic contract is edited.

## Milestones

[inferred] Initial wall-clock plan: M0 ≤2.5 h; M1 2–3 h; M2 1–2 h; M3 0.5 h. Absolute eight-hour stop: **2026-10-30 03:19:11 UTC**. Stop after the building split and M3. Revised row estimates are recorded in SPLIT.md after the statements build.
