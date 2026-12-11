# Panel Review — LLP 0017 / LLP 0017.000 (Pass 1): Fable (`claude-fable-5-1`, `xhigh`)

- **Family:** Anthropic Claude (Fable)
- **Provider / Runtime:** `claude -p --model claude-fable-5-1 --effort xhigh --tools ""`
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 1 panel review over frozen [panel-input](0017-phase-35-reassessment-and-rfc.pass1.panel-input.md); zero visibility into other panel seats.

---

Reviewing LLP 0017 and LLP 0017.000 read-only as one panel seat.

**Overall:** The five cracks are real, and Decisions 1, 2, and 4 are the right fixes. My concerns are about sequencing, about two instruments that will not measure what the RFC says they measure, and about one feature that removes the project's best bug-finder from its most complex code.

## Fundamental issues

**1. A live silent miscompilation is scheduled as a phase deliverable instead of a hotfix.**
- Issue: Native code today drops every mutation made through `inout` or `out` on records, fixed arrays, scalars, arenas, and pools. Gate 3.5a puts the fix behind three file splits, while a workaround in Target B masks it in the tree.
- Why fundamental: Any Beam author can get wrong native code with green Pilot tests for as long as this stays open. Phase ordering should not govern a P0.
- Instead: Land one commit now that rejects non-slice `inout` and `out` parameters in elaboration with a clear diagnostic, plus the parity regression. Then do the MutPtr lowering as the first substantive change of 3.5a and the splits after it, so the soundness fix is reviewable alone.

**2. The "TypedIR must freeze first" premise is overstated, and it serializes the longest-lead independent work behind unrelated gates.**
- Issue: Phase 4b's deliverable is a Lean-proved checker for Farkas and Octagon certificates over linear constraints. Its correctness does not depend on which IR nodes exist, and the hash binding is regenerated on every build.
- Why fundamental: The checker is the hardest and slowest piece of Phase 4, and the plan blocks it behind a Target B refactor and an agent bakeoff that never touch it. Only Phase 4a actually depends on the emitter changes in 3.5a.
- Instead: Start the Phase 4b checker concurrently with 3.5a. Hold only Phase 4a until the emitter is split and the passing-mode fix is in. Run bakeoff Task 1 right after 3.5b, not last, so language friction surfaces before the Target B refactor commits to the new idioms.

**3. Decision 6 picks the wrong instrument for the bug class the evidence shows.**
- Issue: Both real miscompilations were wrong rows in a type-directed lowering table, one keyed by op and width, one by parameter mode and type class. Both were caught by differential testing. The proposed response is a custom per-block symbolic Core-C validator, which is a research project and still leaves clang inside the TCB.
- Why fundamental: The RFC justifies promoting Edge 3 by the empirical distribution, and under that justification the matching response is systematic coverage, not translation validation. The evidence base is also thinner than stated. The zero for Edge 2 depends on classifying the unenforced-certify-on-cache-hit bug as not a verification-pipeline soundness hole, and "100% of miscompilations" is tautological because verification bugs are never called miscompilations.
- Instead: Make Edge 3's Priority 1 deliverable an exhaustive lowering-matrix test covering every op, width, parameter mode, and type class, checked against Pilot in all arms, plus an ABI checker on exported headers. Defer translation validation until that regime stops finding bugs. This answers Q5 in favor of the lighter option.

**4. Decision 3 moves the most complex orchestration code out of reach of the three-arm runner.**
- Issue: Pilot will refuse any module that calls an extern function. The request loop moved into Beam in Gate 3.5c becomes testable only by sanitizer arms, DST, and perf, not by the parity runner that found both real bugs.
- Why fundamental: The feature's purpose is to bring orchestration under Beam's laws and tooling, yet as designed it exits the strongest tooling. The 3.5c exit gate measures LOC, throughput, and sanitizers, none of which would catch a Pilot-versus-C divergence in that code.
- Instead: Let the test runner bind extern functions to test-authored Beam stubs compiled into all three arms. That is not the compiler fabricating values. It is the test author supplying deterministic hosts, which is what the DST harness wants anyway. With that in place, moving the request loop into Beam is right. Without it, keep the platform as driver for Phase 3.5.

**5. The blind bakeoff as designed cannot validate Goal #1 but is framed as doing so.**
- Issue: One run per language, two tasks, a Rust agent with years of pretraining against a Laser agent with a two-page card, and tasks sitting squarely inside the std library the same authors just wrote. Familiarity bias and task-selection bias run in opposite directions, so the comparative result is uninterpretable whichever way it falls.
- Why fundamental: An uninterpretable comparison will still get cited. The valuable output is the stop-and-fix rule and the friction log, and neither needs a Rust arm.
- Instead: Run a Laser-only friction study with several runs per task and keep the stop-and-fix rule. Record any Rust run as an explicitly labeled calibration anecdote, and state in the research LLP that Goal #1 stays unmeasured until a protocol with enough runs exists.

## Decision calls

| Decision | Choice | Confidence |
|---|---|---|
| D1: MutPtr for non-slice inout/out, MutSlice by value, restrict only under Law 1 proof | Adopt as proposed, hotfix first | 90 |
| D2: Slice.sub and FixedArray views as lexical second-class slices, no lifetimes | Adopt as proposed | 85 |
| D3: callable extern fn with extern-assumption accounting | Adopt | 90 |
| D3: multi-module check and test | Adopt, it is a bug fix | 95 |
| D3: laser build --link | Adopt | 80 |
| D3: extern behind an explicit propagating facet | Yes, propagate like may_gc so certify claims see it | 75 |
| D3: move the request loop into Beam in Phase 3.5 | Yes, only with the stub story from issue 4; otherwise platform as driver | 60 |
| D4: compiler splits | Adopt | 95 |
| D4: four-module std cut | sha256 and fmt_bytes as std; http1 and json as shared library modules until a second consumer exists | 70 |
| D5: comparative blind bakeoff as Goal #1 evidence | Reject as framed; run as friction study | 30 for the comparison, 85 for the reframe |
| D6: Edge 3 co-equal via Core-C symbolic validator | Reject the instrument; matrix tests plus ABI checker as Priority 1 | 30 for the validator, 75 for the alternative |
| D6: start Phase 4b checker now, in parallel | Yes | 80 |

On Q1, the passing rules are sound as stated. Pin one case in tests: an `inout` MutSlice parameter whose header is rebound in the callee must be rejected, or by-value headers reproduce the same bug class.

On Q2, the design is sound given the lattice as described. The one path to verify is a view derived through a Pool or Arena handle dereference, where the root is not a local path. If existing MutSlice derivation from slot contents already handles that, nothing new is introduced.

On the LOC framing in LLP 0017, the Hybrid number omits the crate code it pulled in for SHA-256, HTTP, and JSON, while the Laser number counts hand-written versions. Gate 3.5c's LOC-cut target will mostly measure that code moving into std. Gate on the actual Crack 2 symptoms instead: zero C round-trips on the hot path and zero duplicated formatters.

**Recap:** The cracks are real and the core fixes are right. Fix the soundness bug now, not inside a gate. Start the Lean checker in parallel instead of behind the whole phase. Replace the Core-C symbolic validator with exhaustive lowering-matrix tests. Give the test runner extern stubs before moving the request loop into Beam. Reframe the bakeoff as a friction study rather than a Goal #1 verdict.
