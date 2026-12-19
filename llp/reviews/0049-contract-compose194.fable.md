# LLP 0049.017.011, Composition by contract, round 1 — Fable

**Family:** Fable
**Provider/runtime:** Anthropic Fable via Claude CLI, claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the same draft and evidence. Fable reviewed in a fresh session and also authored the RFC.
**Input:** Laser-Ibex3.M7rKdG/panel/compose194.txt, SHA-256 c80d4e34b16276f8ec3cf813b623a1802bc842f3ca9f636217d4241d9e4f34dc

**Verdict: revise.** Ready only for the library experiment (steps 1–2), rebased on 4f518433b. Not ready for syntax, the loop and block unification, or any Rust claim. Not ratified.

**1. The motivating evidence is stale.**
- At HEAD, `bridge` concludes `needsCount (pack i j) u.regs`, `delivery : Epilogue` checks both exits, and `Refusal.wrongReturn` proves `leaves 0 = true`.
- The clear-x6 writer already runs with the cell caller and is refused for the register caller, so mutation rows 1–2 pass today and test nothing new.
- The real delta is narrower: `fromRegister` is one Bool fixed per image, a third transport edits `needsCount`, `valueFrom` and `bridge`, and nothing is in source. Restate savings against that.

**2. Soundness corrections.**
- **Carriers are incomplete.** `cell` holds at `mem (s.r 5)`, the entry address, but the caller loads through x5 at the take, and today only the writer's frame bank protects x5. A memory carrier needs a carrier for its base, a width (`x6[31:0]`), and an explicit rule where a carrier is also a declared clobber.
- **Region states conflate two axes.** `kept` is a frame equality; the others are initialization levels. `trail[live..]: scratch` and `pcs[count..]: scratch` claim initialization for words the provider never wrote, which is unsound if entry was `raw`. Use entry-to-exit pairs per span: {raw, init, published} with optional `kept`. That trips your fifth-state stop rule, so settle it first. Your `stop` arm does match the source.
- **`published` needs content.** `Again` and `test_twice` rely on prefix values, which linear facts cannot state. Allow opaque named relations that Arrival transports uninterpreted, or disproof 1 fires immediately.
- **Arms.** Refinement must prove exhaustiveness, map machine exits to arms (`check_exit` is per exit) and cover fuel exhaustion. Shrinking is sound only on discriminators the client can observe.
- **Authority.** `take … via x6` binds a client to one implementation. Put carriers in a named convention between contract and provider.
- **Ownership.** On a tail transfer the loan passes to the callee's return; it does not end at the edge.
- **Arrival** must emit a Lean-checked certificate like `Epilogue`, or it adds trust.

**3. Discriminating negative test.** A writer meets both arms, publishes the cell at the entry address and returns x5 advanced by 8.
- The sketched carrier still holds on every reaching arm.
- Required: both callers refused, cell at `ldr w2,[slot,#0]` and register at `add x3,slot,#8`, each naming `slot`.
- Positive twin: garbage in x6's high half on `reject` must pass.

**4. Scope and feasibility.**
- `link.rs` admits no branches, so arm dataflow in machine callers is vacuous now. Test shrinking in portable `last_pc`.
- Drop loop and block edges; a helper call inside a loop is still unsolved.
- Step 4's four-at-a-time writer is infeasible: the inspector rejected vector `and` and immediate shifts. Use the register-shift scalar writer.
- Step 3 hides three unbuilt dependencies.

**5. Rust.** The four comparator citations are accurate, but the draft omits the adverse numbers:
- Observer 1.166–1.215× and decode 1.264–1.317× tuned Rust.
- Portable Trail 4.85× tuned Rust at the 4,096-ID stop.
- Adjusted Trail failed 3 of 48 duplicate controls.

Matching the comparator to K's contract can handicap Rust. Keep two: a matched-contract peer, and the strongest legal implementation under the brief, inlined, beside assembly. Shipping Rust is only an oracle.

K could plausibly win where safe Rust cannot carry the fact across a non-inlined call:
- raw buffers with no zeroing and unchecked reads of the published prefix;
- a guard-free `fare` entry on arm `ok`;
- register carriers that remove the store-to-load dependency;
- combined writes under an openly weakened final-slot contract.

All of these are unmeasured.

**6. Smallest useful step now.** Parameterize `Supplies`, `delivery` and `bridge` by a carrier that includes its base. Prove both instances in one build. Add the x5 test. Count files edited for a third transport. No parser or export work until that holds.
