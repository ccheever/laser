# Panel Review — LLP 0017 / LLP 0017.000 (Pass 2): Fable (`claude-fable-5-1`, `xhigh`)

- **Family:** Anthropic Claude (Fable)
- **Provider / Runtime:** `claude -p --model claude-fable-5-1 --effort xhigh --tools ""`
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 2 panel review over frozen [pass2.panel-input](0017-phase-35-reassessment-and-rfc.pass2.panel-input.md); zero visibility into other panel seats.

---

Reviewing the two frozen documents as one Pass 2 seat, read only, reporting only what I still consider fundamental.

**Overall:** The Pass 1 directional changes hold. I have four remaining issues. None reverses a direction, but the first is a contradiction the revision introduced and the second is a possible second P0 of the same class as Crack 1.

**1. Step 0 is a hotfix in name only, and it contradicts Decision 1 and disposition row 1.**
The summary, Decision 1, and the disposition table all say the P0 fix lands as its own commit before splits and features. Step 0 then bundles the fix with the full Edge-3 conformance matrix, a structured generator for hundreds of well-typed Beam programs, the export-ABI aliasing guard, and new ownership rules, and makes all of it the exit gate. Generating well-typed programs under affine ownership and Law 1 is a project of its own. Two concrete breaks follow. First, the matrix has a multi-module axis, but multi-module test tooling does not exist until Gate 3.5b, two gates later, unless the matrix bypasses the CLI through a Rust harness, which the plan should then say. Second, the fix touches the C emitter, which has about 90 lines of headroom under a hard cap, and the split that relieves it is scheduled after the fix.
What I would do: Step 0 becomes the unified passing rule in a new small module, mutation propagation for every non-slice type class, a handful of targeted parity regressions, restoring the real SHA-256 compress signature, and a recorded audit of every other non-slice `inout` or `out` site in shipped Beam across A0 through A3, Target B, and the examples. That audit belongs in LLP 0017 so the blast radius is observed rather than assumed to be one function. The matrix and generator move to 3.5a or a parallel track. Separately, nothing in the Edge 2 witness checker depends on splitting those three files. It lives in the verifier and can start now.

**2. Decision 1's by-pointer `in` passing is only sound under a call-site rule the RFC never states.**
Large records, and now large fixed arrays, are passed by const pointer. Every `inout` or `out` argument is passed by mutable pointer. A call that passes a field of a record as `in` and the same record as `inout` lets the C arm observe the callee's writes through the const pointer. The two arms can only agree if such a call is rejected statically. This is a rule gap, not a lowering-table row, so the proposed matrix would not catch it. The RFC states the external version of this rule for exported functions and the view version in Decision 2, but not the plain-argument version. If the elaborator already rejects root-overlapping arguments, say so in Decision 1 and add the negative tests to the matrix. If it does not, this is a second P0 and belongs in Step 0.

**3. The Edge 2 deliverable targets a different sub-class than the only Edge-2 failure ever observed, and "TCB closure" overclaims it.**
LLP 0017 cites the LLP 0015 warm-cache soundness hole as evidence that Edge 2 bugs hide. That bug was pipeline plumbing. The Farkas and Octagon reasoning were fine. A Lean-checked certificate checker over a versioned VC format catches a wrong certificate. It does not catch a stale or mis-keyed deletion set unless it consumes VCs regenerated from the current TypedIR and the exact per-site deletions applied to the emitted C, with neither taken from the cache. The Lean proof also covers only "certificate implies VC valid." The TypedIR-to-VC encoder stays trusted, including its model of wrapping arithmetic, which is where the A1 bug lived.
What I would do: define the witness as artifact-bound and checked at emission on fresh VCs. Run the Edge-3 matrix with Sunfish both cold and warm so cache-dependent divergence becomes visible. Add a cheap encoder differential in which concrete Pilot traces must satisfy every path constraint the encoder asserts. Replace "TCB closure" with "TCB reduced to the VC encoder plus the checker."

**4. "Covers 100% of the compiler" is false, and the claim is load-bearing.**
Both documents say the matrix covers the whole compiler, and Decision 6 uses "matrix green" as the trigger for deferring Core-C translation validation. The matrix covers lowering-table rows. It does not reach control-flow lowering, drop placement, trap unwinding, lock-sensitive emission, or aliasing. The structured generator is what reaches those, and its coverage is unknown until it exists. State the matrix's coverage as the lowering-table surface, list what it does not cover, and make the deferral trigger "matrix green plus generator demonstrably reaching the listed classes."

Considered and not fundamental: whole-root lexical locking in Decision 2 is coarse for buffers held inside records, but it is sound, it can be relaxed later without breaking existing programs, and Target B's host-passed receive and transmit slices sidestep it. It is a friction-study watch item, not a blocker.

**Verdict:** Ready with minor fixes. **Confidence:** 78.
