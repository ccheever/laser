# Panel Review — LLP 0017 / LLP 0017.000 (Pass 1): Grok (`grok-4.7`, `xhigh`)

- **Family:** xAI (Grok)
- **Provider / Runtime:** `grok -p ... -m grok-4.7 --effort xhigh`
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 1 panel review over frozen [panel-input](0017-phase-35-reassessment-and-rfc.pass1.panel-input.md); zero visibility into other panel seats.

---

Phase 3.5 should exist, and it should be smaller. The `inout` miscompilation is a real P0, `Slice.sub` / `FixedArray.as_slice` are the right view design for this lattice, and file splits plus a tiny `std/` are justified. Three of the six decisions aim the phase at the wrong work.

## Fundamental issues

### 1. Bug location is the wrong priority function for Phase 4

Decision 6 treats “2 silent bugs in `laser-emit-c`, 0 unsound deletions in `laser-verify`” as a reason to build a per-block symbolic Core-C lift-back validator at co-equal Priority 1 with the Lean witness checker.

That inference does not hold. Both historical miscompilations were found by the 3-arm differential runner you already have. A translation validator with a compiler-supplied block map closes Edge 3 only if a dishonest map cannot make a bad block pass. Until that is true, the validator is new trusted machinery, in the same family as the Async Alive2 work this RFC keeps opt-in.

Historical bug counts are also the wrong metric for honest TCB closure. Differential tests are weak exactly where Edge 2 is dangerous: an unsound check deletion is invisible when every arm agrees and the fuzzer never hits the eliminated case. Zero observed unsound deletions, after LLP 0015’s false positives, is not evidence that the witness checker is the low-value edge.

**Instead:** Keep the Lean Farkas/Octagon checker as the only Priority 1 TCB deliverable. For Edge 3, make one `ParamPassing` spec the ABI source of truth and gate it with mandatory 3-arm tests (the 3.5a regressions, including wrap width and `inout`). Revisit a symbolic lift-back only after that net misses a miscompilation class.

### 2. The bakeoff action rule can move `TypedIR` on noise

Decision 5 is aimed at a real gap (Goal #1 has no data). The protocol cannot support the decision it is allowed to make.

Two fresh tasks, one agent pair, one run each, will be dominated by run variance and by Rust priors that a 2-page card does not cancel. Task 2 is not the same problem in both languages: generational `Pool` and `certify:` have no Rust counterpart, and Task 1 sits on `std/` HMAC for Laser versus the Rust crate ecosystem. The stop rule then promotes “≥ 2 wasted turns” directly into fixes before the `TypedIR` freeze. That is how a single confused session becomes language surface.

**Instead:** Keep `llp/0017.001` as a research record. Pre-register the metrics, run at least three repetitions, and let that record change diagnostic text only. An IR or law change waits for a second reproduction on another task or model. Phase 4 does not block on this.

### 3. Gate 3.5c inverts the boundary Phase 3 just justified

Callable `extern fn`, multi-module `laser check` / `laser test`, and `laser build --link` fix Crack 3. Requiring `router_worker_drive_rx` to move into `router_core.lsr`, `platform.h` to shrink below 80 lines, and the same-host bakeoff to hold ≥ 200k req/s does not.

Section 1 of LLP 0017 says the C driver, run before `laserc`, is what caught the GC pin bug and proved ASLR determinism and VM isolation, and it adopts “C-driver spike first” as a standing pattern. Gate 3.5c puts epoll-adjacent orchestration, fault reset, and `ibex_embed_vm_call` sequencing on the Beam side of `may_gc` externs, which is the side a later runtime spike can no longer isolate. The 175.2 ns `evalPolicy` figure (0.5% of one 35.55 µs request) does not transfer to a loop rewritten across an extern boundary. A throughput hold on that rewrite can fail the phase for reasons unrelated to soundness.

**Instead:** Land `extern fn` and `--link` so a Beam `main` is possible. Leave Target B’s platform as the driver that calls into Beam. Count the LOC win from `std/` extraction and `Slice.sub` only.

### 4. The P0 fix is on the same exit gate as an open language design

`sha256_compress` still discards `inout` updates in C11. Gate 3.5a’s exit criterion also requires `Slice.sub`, `FixedArray.as_slice`, Law-1 lock inheritance, and the three-way file split. Questions 1 and 2 are still open, so a slip on view-locking holds the silent miscompilation in tree. `ParamMode::InOut` already exists in the IR; the bug is the lowering. New `IrStmt`s are what actually threaten a later witness-format freeze.

**Instead:** First exit is the split required to fit the cap, plus `ParamPassing`, plus 3-arm `inout`/`out` tests, with `sha256_compress` restored to `inout h`. `Slice.sub` / `as_slice` are the next gate.

## Decisions

| Decision | Choice | Confidence |
|---|---|---|
| 1. `inout` / `out` ABI | One `c_param_passing`: `MutPtr` for `inout`/`out` scalar, `Record`, `Sum`, `FixedArray`, `Arena`, and `Pool`; `MutSlice` stays by value so the `laser_rt.h` fat pointer remains the only slice ABI. Callee does not drop an `inout`/`out` binding. `f(inout x, inout x)` and overlapping views stay Law-1 rejects. Forwarding `MutPtr` to `ConstPtr` is a normal C qualifier conversion. **Do not emit `restrict` in 3.5.** `Arena` gets one indirection, the same as `Record`, unless it is already a reseatable handle. | 81 (defer `restrict`: 84) |
| 2. `Slice.sub` / `as_slice` | Lexical views, no lifetime parameters. `as_slice` on a stack `FixedArray` is sound under the current lattice only if the derived view holds a Law-1 lock on the **root** for its whole lexical scope and that lock rejects assign and move, not only stores. Second-class rules cover return and storage in `Record` / `Sum` / `Arena` / `Pool`. A slice passed to `extern fn` is a non-retention assumption, recorded as such. | 73 |
| 3. `extern fn` and who owns `main` | Explicit `extern` facet; `no_gc` / `may_gc` and trap/alloc claims stay separate audited assumptions and cannot be folded into `certify: no_trap` or `no_alloc`. **Platform stays the driver** for Target B. | 88 on the facet; 78 on Roc-style driver |
| 4. `std/` cut | Committed `std/` is `sha256` and `fmt_bytes`, both pure, `0` `raw`, 3-arm tested. `http1` and `json` move only as verbatim extractions to deduplicate Target B, with no stability promise. | 70 |
| 5. Blind bakeoff | The 2-task, one-shot protocol with an automatic repair rule is not clean enough to touch `TypedIR`. Run it as non-blocking research under the rule in issue 2. | 82 |
| 6. Phase 4 order | Edge 2 witness checker is Priority 1. Edge 3 is the ABI spec plus expanded 3-arm coverage. Symbolic Core-C lift-back stays with the other Alive2-class work. | 77 |

Copy-and-Patch, `machine`/`yield`, and `Own[ByteBuf]` should stay deferred. The Phase 2–3 evidence for those three is sufficient.
