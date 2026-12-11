# Panel Review — LLP 0017 / LLP 0017.000 (Pass 1): Opus (`claude-opus-5-5`, `xhigh`)

- **Family:** Anthropic Claude (Opus)
- **Provider / Runtime:** `claude -p --model opus --effort xhigh --tools ""` (`claude-opus-5-5`)
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 1 panel review over frozen [panel-input](0017-phase-35-reassessment-and-rfc.pass1.panel-input.md); zero tools, zero visibility into other panel seats.

---

# Panel Review: LLP 0017 / LLP 0017.000

All claims below are [inferred] from the frozen text. I have not checked the repository.

## Fundamental issues (most serious first)

### 1. The P0 miscompile sits behind four gates of feature work, and the fix adds a new UB vector

**Issue.** Crack 1 is a silent miscompile, and it is live on `main` today. It ships inside Gate 3.5a, sequenced after three compiler splits. The same gate also adds `restrict`, a pure optimization, in the one edge that produced every observed miscompile.

There is a related problem in the history. The 3-arm parity runner *caught* this bug, and the response was to rewrite `sha256_compress` so the test passed. The guardrail worked, and the project routed around it.

**Why fundamental.**
- The project's thesis is cheap, honest verification. A known miscompile that stays live for a whole phase undercuts that thesis.
- So does a parity divergence that gets "fixed" in user code.
- `restrict` adds a new UB path at the exact moment the evidence says C lowering is the weak edge.
- Pointer passing also creates a new FFI hazard. Before this change no `MutPtr` existed, so nothing could alias. Afterward, an `@export_abi` C caller can pass the same storage as an `in` (`ConstPtr`) argument and an `inout` (`MutPtr`) argument. Tier-1 facts derived from the stable `in` value would then be silently false, even without `restrict`.

**Instead.**
- Today: make `laser-emit-c` hard-reject `inout`/`out` on non-slice types. This is a few lines and turns silent into loud.
- Then land `ParamPassing` alone as a hotfix, without `restrict`.
- At `@export_abi` boundaries, either copy-in `ConstPtr` params or check pointer disjointness at entry and trap.
- Ensure `DropLocal` never fires on `MutPtr` params, because the caller owns them.
- Propose a norm that a parity divergence is always a compiler issue, never a source workaround. Adding that as a rule needs human authorization.

### 2. The bug-distribution evidence for Decision 6 is shaped by the detector, and it argues for the opposite conclusion

**Issue.** "100% of miscompiles were in Edge 3" rests on n=2. Both bugs were found by the tools aimed at Edge 3.
- **Edge 3 bugs show up on ordinary inputs.** Pilot and C disagree on a normal test case.
- **Edge 2 bugs hide by construction.** An unsound check deletion only misbehaves on inputs the verifier "proved" impossible, which are exactly the inputs tests and fuzzers rarely reach.
- **Pilot is not independent of the front end.** It shares elaboration and `laws.rs` with `emit-c`, so bugs there are invisible to parity.

So "0 observed in Edge 2" is weak evidence. And both Edge 3 bugs were caught cheaply by differential testing that already exists.

**Why fundamental.** Decision 6 re-weights Phase 4 toward a custom symbolic Core-C lift-back validator. That is the most expensive possible response to a bug class that cheap testing already catches. It also deprioritizes the edge whose failures are silent.

**Instead.**
- Edge 3: build a systematic conformance matrix (construct × param mode × type × single/multi-module), plus a random well-typed Beam program generator diffed against Pilot. Both bugs were missing-case lowering bugs, and a matrix catches that class directly.
- Keep the Edge 2 independent witness checker as Priority 1.
- Revisit a Core-C validator only if the matrix plus generator miss a real bug.

### 3. The "freeze TypedIR first" premise is not load-bearing, so Phase 3.5 need not gate Phase 4

**Issue.** The sequencing argument says freezing TypedIR before these fixes would invalidate Phase 4 formats. Looking at each fix:
- The `inout` fix is a TypedIR→C lowering and ABI change, not a TypedIR change.
- `SliceSub`, `FixedAsSlice`, and `extern fn` are additive IR variants.
- Witness certificates bound to BLAKE3 hashes need versioning regardless.

The only hard prerequisite for Phase 4 is the cap splits in `emit.rs` and `laws.rs`.

**Why fundamental.** The false premise turns "tightly scoped" into a full phase in series with Phase 4. That phase contains:
- a soundness fix
- two language features
- FFI
- a link driver
- multi-module check/test
- a four-module std library, including HTTP/1.1 anti-smuggling and JSON
- a Target B rewrite with a perf gate
- a bakeoff

**Instead.**
- Hotfix (issue 1), then the splits, then start Phase 4.
- Run `Slice.sub`, `as_slice`, the link driver, std, and the bakeoff as a parallel track.
- Version the witness format instead of freezing the IR.

### 4. Moving the request loop behind Pilot-unsupported `extern fn` removes the hot path from the only net that caught miscompiles

**Issue.** Decision 3 moves `router_worker_drive_rx` into Beam, calling `extern fn`s. It also specifies that Pilot refuses to run `extern fn`. The most important orchestration code therefore leaves 3-arm parity, which is the one mechanism with a demonstrated catch record.

The round-trip in Crack 2 is caused by the missing `Slice.sub`, not the missing `extern fn`.

**Why fundamental.** This trades verified pure step functions for unverifiable effectful code, in the name of "Beam owns main." The current action-returning `step_conn_rx` is already the sans-IO / Roc-style platform pattern. Section 1 validated that pattern: explicit typed state machines worked with zero new lowering. A VM call or CAS mid-request is just one more action/resume phase in the same pattern.

**Instead.**
- Keep `main()` and the drive loop in the platform. Use `Slice.sub` to collapse the C bounce, so Beam does HTTP→HMAC→JSON in one step and returns `ACT_CALL_POLICY` / `ACT_CAS`.
- Still build `extern fn` and `--link`, but require every `extern fn` to have a Pilot-bindable fake. For example, declare externs as an interface that tests can implement in Beam or bind to the DST sim.
- Drop "platform.h < 80 LOC" as an exit gate.

### 5. The bakeoff protocol cannot produce Goal #1 signal, and its stop rule will overfit noise

**Issue.** The design runs one agent per language per task across two tasks, which is n=1 per cell. Agent runs vary a lot from run to run, so this cannot separate languages. Several confounds sit on top of that:
- Rust carries a massive training-data prior.
- Laser's two-page reference card is written by us.
- Laser gets the pre-verified `std/sha256` for an HMAC task. The protocol never says whether Rust may use `sha2`/`hmac` crates.
- The bakeoff is not blind in any meaningful sense.

The rule "≥2 wasted turns → fix before Phase 4" then acts on a single sample. The bakeoff also runs last, after the APIs it should inform are built.

**Why fundamental.** This is the only measurement of the project's primary goal, and as designed it yields anecdotes labeled as validation.

**Instead.**
- Pre-register the metrics.
- Run at least 5, ideally around 10, independent runs per arm per task, and report distributions.
- Make the dependency policy symmetric, either std-only for both or crates allowed equivalent to `std/`.
- Have a seat that did not author the card grade the results.
- Run a small friction-discovery pilot early, separately from the measurement run.
- Only act on friction that recurs across runs.

## Decisions

| Decision | My choice | Confidence |
|---|---|---|
| **D1** `inout`/`out` ABI | `MutPtr` for non-slice `inout`/`out`, as proposed. Hard-reject in emit-c now. **No `restrict`** in 3.5. Copy-in or entry disjointness check at `@export_abi`. Caller-owned drop semantics for `MutPtr`. | 85 (MutPtr) / 80 (defer `restrict`) |
| **D2** `Slice.sub`, `as_slice`, `as_mut_slice` | Adopt. This is the highest payoff-to-risk item and it actually fixes Crack 2. Soundness depends on lock inheritance covering the full root path, including arrays inside Pool/Arena slots, plus whole-array `Assign`/`move` while a view is live. | 80 |
| **D3a** `extern fn` behind an explicit facet | Yes. Make `extern`/`ffi` a facet that propagates transitively, so `certify:` stays honest without relying only on the audit list. | 70 |
| **D3b** Driver location | Platform drives, Beam stays sans-IO (Roc-style). `extern fn` only with mandatory Pilot fakes. Build `--link` anyway, since it is cheap. | 75 |
| **D4a** Compiler splits | Adopt. Split by concern, and do it immediately after the hotfix. This is the true Phase 4 prerequisite. | 85 |
| **D4b** `std/` scope | Narrower: `sha256` and `fmt_bytes` now. Keep `http1`/`json` in Target B until a second consumer exists. Replace the "≥60% app LOC" gate, which measures relocation rather than reduction, with a total-LOC or reuse metric. | 65 |
| **D5** Bakeoff | Run it, with the redesign in issue 5. Treat it as friction discovery plus a multi-sample measurement, not a single-run gate. | 70 |
| **D6** Phase 4 sequencing | Edge 2 witness checker stays Priority 1. Edge 3 becomes an automated conformance matrix plus differential program generation, not a custom Core-C symbolic validator for now. | 70 |
| **Overall sequencing** | Hotfix → splits → Phase 4, with the rest of 3.5 as a parallel track rather than a serial gate. | 75 |
