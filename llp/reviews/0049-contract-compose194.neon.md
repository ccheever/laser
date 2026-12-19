# LLP 0049.017.011, Composition by contract, round 1 — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the same draft and evidence. Fable reviewed in a fresh session and also authored the RFC.
**Input:** Laser-Ibex3.M7rKdG/panel/compose194.txt, SHA-256 c80d4e34b16276f8ec3cf813b623a1802bc842f3ca9f636217d4241d9e4f34dc

**Decision: Revise** the RFC before any compiler or surface-syntax work. **Ready only for a narrowed library-first experiment** (Step 1, rebased on `4f518433b`) and the `link.rs` decoder merge. Do not ratify.

### 1. Stale Baseline & Overstated Savings
The draft motivates itself with a Trail problem that `4f518433b` already solved. `Forward.lean` now uses `needsCount` and `delivery : Epilogue`, `BridgeCalls.lean` bypasses `x6` when `!fromRegister`, and `Refusal.lean` already disproves `clear-reg` while `clear-cell` passes. The RFC’s real remaining value over the new baseline is narrower: replacing the closed `Bool` transport switch with an open carrier parameter, generalizing `Link.pair`, cutting the 20/22 image-dependency rebuild closure, and unifying `link.rs` with the shared decoder.

### 2. Concrete Technical Corrections
- **Arm exhaustiveness & disjointness (Soundness):** The RFC omits a proof obligation that `when` guards partition all reachable exit states. If arms omit a case, the reaching set can become empty (vacuously approving any `take`). If arms overlap, contradicting one arm does not exclude the other. Require explicit, checked exhaustiveness and either disjointness or deterministic priority.
- **Region subtyping (Ownership):** `DecodePcs` marks `pcs[result.count..]` as `scratch` on `ok`, even though `decode_pcs` never wrote past `count` (it is `kept`). Add `kept <: scratch` to the lattice (`kept <: scratch <: raw`, `published <: scratch <: raw`), and specify disjointness/aliasing rules when multiple `edit` slices or output slots cross a handoff.
- **Carrier authority & Lean sketch:** `def Carrier := State → State → Memory → Nat → Prop` omits the arm index and read-permission/alignment invariants. Also, `take ... via x6` couples the client to a specific carrier; Step 4’s claim that "neither client may change" holds only if the replacement provider exports *both* carriers. Decouple exact-word demands from `take` sites—they check linked identity, not value transport.
- **Ergonomics & Feasibility:** Per-arm contracts, region splits, and `carries` clauses add substantial authoring overhead before we know if `Epilogue` + open carriers suffice. Prove the abstraction in Lean before freezing syntax.

### 3. Discriminating Negative Test
**Circular arm narrowing via an unverified carrier:** A provider exports `carries ok: live in x6` and `carries reject: live at [slot,#0]` (clearing `x6` to `0` on `reject`). A client branches on `x6 != 0` to "exclude" `reject`, then takes `live` via `x6`. The checker must refuse this: a branch may narrow the reaching arm set only using carriers valid on *every* currently reaching arm.

### 4. Rust Comparisons & How K Can Beat Rust
The RFC rightly rejects apples-to-oranges Rust baselines (40-byte `decode_all`, checked two-copy helpers, final-slot write combining vs. ordered appends). However, against *matched tuned/inlined Rust*, K still trails (1.17–1.22× on Ibex3 observer; 1.01–1.25× on wide products).

To **beat tuned safe Rust with the same guarantees**, K should exploit what safe Rust cannot express without `unsafe` or inlining:
1. **Cross-module certified `published` extents**, eliminating post-call bounds/init checks at ABI boundaries.
2. **Verified custom register carriers** (`carries ok: live in x6`) that skip spilling/reloading `Receipt`/`Boundary` structs on hot paths while keeping memory fallbacks.
3. **Contract-preserving wide schedules** (e.g., 4-at-a-time appends) proved against the same handoff.

### 5. Smallest Useful Implementation Now
Skip `contract`/`carries`/`take` syntax. Instead:
1. Generalize `Forward.lean`’s `fromRegister`/`Epilogue` to an arm-indexed `Carrier` parameter and move `BridgeCalls.lean` out of the generated image’s import closure.
2. Freeze and replace `link.rs`’s 9-op enum with the shared decoder.
3. Test the `DecodePcs` transfer and the circular-narrowing negative test in Lean first.
