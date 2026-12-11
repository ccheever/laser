# LLP 0014 Phase 2+ Plan (Pass 1) — xAI panel review

**Reviewer family:** xAI
**Provider / runtime:** Grok CLI; `grok -p ... -m grok-4.7 --reasoning-effort xhigh --deny "*" --no-subagents --no-plan`
**Reported model:** grok-4.7
**Date:** 2026-12-11 (UTC); started 2026-12-11T09:15:51Z, finished 2026-12-11T09:18:06Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; Pass 1 on the frozen packet; all tools denied (`--deny "*"`)
**Input SHA-256:** `6a57246382acb08c51047820a07fa68a01a1b4a6a68b3cc7cd6cc0255dfcab7d`
**Response SHA-256:** `96016eed8cf7afd398227861f9907230a7abdc1b91a06b8611be91dba7dd02dc`

[observed] Independent Pass 1 review of the [frozen Pass 1 packet](0014-laser-v2-phase-2-and-beyond.pass1.panel-input.md): LLP 0014 as drafted on 2026-12-11 before revision. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

The RFC is not ready to commit to. The Phase 2 problem is right — live `ibex3` and a real Tier-2 program — and A2 plus differential testing against `ibex-bc::verify` is the right prove-it. Three load-bearing parts of the plan do not hold as written.

## Fundamental issues

### 1. Target A3 has no single linkable ABI

Computed-goto dispatch, a Sunfish `.a`, and `musttail` + `preserve_none` are three different products. `ibex-vm`’s `dispatch.c` is one translation unit: shared locals, GNU C labels, `OP_LABEL` / `NEXT_AT`, and an included arithmetic fragment. That cannot be linked as `libdispatch.a`. A `musttail` + `preserve_none` lowering is a second calling convention, and it does not exist on this host (Clang 18.1.3). Phase 4’s C11 / Alive2 / CompCert story does not apply to GNU computed goto either, so the hottest code in the replacement sits outside every verification edge.

Treat A3 as one explicit ABI. Emit ordinary handler functions that take an explicit interpreter-context struct, and call them from the existing computed-goto loop in `dispatch.c`. Keep handler bodies in the Laser C11 subset so the later lift-back can see them. Leave `musttail` / `preserve_none` out of the Phase 2 exit gates until a Clang 19 host exists and the context-struct ABI is already live.

### 2. Phase 3’s control model cannot meet its own gates

The seam protocol has `PausedOnFuel` and no parked-on-host-I/O state. An HTTP router whose handler is JS has two stacks: Laser’s `machine` / `yield` loop, and an `ibex3` turn that must return on fuel or on a host read without blocking `epoll`. A body read, a `HostPromise`, or a mid-turn lease pause has nowhere legal to sit. `IBEX_GC_STRESS=1` inside the simulator also conflicts with bit-identical replay unless every GC and fuel pause is an event the simulator injects from the same RNG. The 175k req/s gate can pass on Laser parse + HMAC alone, with `libibex3.a` linked and cold.

Specify ibex turns as scheduled atoms: enter, fuel-pause, park on host I/O, resume with bytes, abandon realm. Draw GC and fuel from the sim clock. Require the Target B benchmark to enter `ibex3` on the measured path. Build that atom model and the `os`/`sim` trace equivalence on a tiny handler before keep-alive, HMAC, tenant caps, and the Go bakeoff.

### 3. Phase 4 does not remove the TCB it names

A natively compiled Lean 4 checker is a large TCB. Octagon + Farkas witnesses cover Tier-1 integer bounds only. `SAT_A` instantiation to `QF_UFLIA` / `QF_UF` is a heuristic, and Z3/Bitwuzla stay trusted for any `forall` contract you still ship. A 1–3k LOC Necula-style lift-back does not establish `TypedIR ≡ Core-C` for barriers, `restrict`, and the real dispatch TU.

Ship a tiny C or Laser checker for Farkas certificates of Tier-1 octagon proofs, bound to `TypedIR` and `--spec-lock` hashes. Label SMT and Alive2 as cached bug-finding. Bound Edge 3 to scalar Tier-1 kernels plus the A3 context-struct handlers. Keep Lean offline as the proof that the small checker is right.

### 4. Full `simdutf` is on the critical path of the wrong proof

A1’s replacement target, from the inventory, is IBSL v1, `row_rev`, `is_ascii_simd`, and the linear seam tokens. `validate_utf8_simd` (3-table `lookup_16`, `slide_prev`, `sub_sat_u`) adds a large `v128` lowering and a bounds problem octagons have not yet discharged, then the exit gate demands zero `raw` and zero remaining hot-loop checks. That can stall A1 on a component `ibex-seam` is not shown to need for this slice.

Make A1 match the live seam: header, directory, ASCII scan, `FrameBuffer`, `HostArenaLease`. Land the twelve-plus-four `v128` surface when a real call site in A1 or A3 needs it.

## Forks

**Fork 1 — computed-goto vs `musttail` (82).** Commit A3 to the context-struct handlers called from today’s computed-goto TU. Do not staff a second `preserve_none` backend in Phase 2.

**Fork 2 — Cargo vs standalone (86).** Inner loop is a standalone harness that links `libibex3.a` and stays inside the `< 200 ms` budget. One Cargo `build.rs` test that typechecks the generated Rust wrappers against real `ibex3` types is an exit gate. Standalone alone misses FFI drift; Cargo-only misses the iteration budget.

**Fork 3 — linear vs affine (77).** Keep the Phase 2.0 split. It is sound if elaboration treats the two kinds differently: `fail` and scope exit insert `laser_arena_drop` / `laser_pool_drop` only for unmoved `AffineRaii`, and every exit, including `fail`, must still consume `LinearProtocol`. A `tailcall` with an affine cleanup still to run is a type error. Model the inserted drops as ordinary calls in the IR so a later witness checker sees them. Generated Rust wrappers for `FrameBuffer` and `HostArenaLease` need typestate. A `Result`-and-slice wrapper is memory-safe and protocol-unsafe.

**Fork 4 — A2 before A1 (80).** After Arena/Pool lowering and `SliceReadLe`, write A2 first. That is the first real Tier-2 program. A1’s IBSL and seam tokens follow. SIMD UTF-8 waits, as in issue 4.

**Fork 5 — Phase 3 / 4 traps (84).** Both phases have a load-bearing hole: Phase 3 has no host-I/O park state and ties DST replay to an uncontrolled GC stress mode; Phase 4’s “Z3 and `laser-verify` leave the release TCB” claim is false for contracts and for dispatch. Fix those definitions before either phase is scheduled. `epoll`/`kqueue`, Copy-and-Patch, and Wasm/MSL are correctly non-goals or conditional.

## Verdict

**Not ready.** Do not commit the RFC as the Phase 2–4 plan. Revise A3 to one context-struct ABI, cut `simdutf` from A1, reorder to A2 first, and rewrite the Phase 3 seam and the Phase 4 TCB claim. The A2 differential-fuzz gate, the affine/linear split, and the standalone-plus-one-Cargo linking split can stay.
