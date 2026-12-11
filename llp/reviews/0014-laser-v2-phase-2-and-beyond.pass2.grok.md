# LLP 0014 Phase 2+ Plan (Pass 2) — xAI panel review

**Reviewer family:** xAI
**Provider / runtime:** Grok CLI; `grok -p ... -m grok-4.7 --reasoning-effort xhigh --deny "*" --no-subagents --no-plan`
**Reported model:** grok-4.7
**Date:** 2026-12-11 (UTC); started 2026-12-11T09:24:42Z, finished 2026-12-11T09:31:21Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; Pass 2 on the frozen packet; all tools denied (`--deny "*"`)
**Input SHA-256:** `d4f8293be8979ddc531998fd323cc833d63a8bd2d086dd0ad43a6d2681361738`
**Response SHA-256:** `cd38e0ba81e6cfa0250d93610eef40f73f83c934c2656d08e15fe52097802345`

[observed] Independent Pass 2 review of the [frozen Pass 2 packet](0014-laser-v2-phase-2-and-beyond.pass2.panel-input.md): LLP 0014 revised after Pass 1. The seat did not see the other Pass 2 responses. The response below is unabridged and advisory; it ratifies nothing.

---

**Ready with minor fixes.** Confidence: 74.

The Phase 2 order, the A3 header ABI, the enumerated A2 oracle, and the split between binding Target A and later sketches can stand. Four contradictions in the newly locked contracts and gates should be repaired before `DropLocal` elaboration and the A2 exit gate are implemented. A0 can start as written.

### 1. A2’s zero-trap gate contradicts the residual-check ledger

The A2 exit gate says every malformed, truncated, or overflowing `.ibc` slice ends in `fail VerifyErr.*` and never in `LASER_TRAP_BOUNDS` or `LASER_TRAP_OVERFLOW`, “proved by Tier-1”. The same gate then requires a residual ledger whose justified leftovers are data-dependent bytecode operand checks and `Pool` generation checks.

Those residuals are exactly the checks Tier-1 cannot delete, and they are reachable on the malformed corpus. Under the trap lowering this plan is written against, a residual bounds or overflow check *is* `LASER_TRAP_*`. Tier-1 cannot prove the zero-trap claim for checks it could not remove, and 10,000 fuzz inputs do not prove “any input”. As written, A2 can fail its own exit gate while behaving correctly, or pass it by calling traps “residuals”.

Treat a user-written `fail VerifyErr.*` as a non-trap. Make the binary gate “zero `LASER_TRAP_*` sites in the A2 image”, and make the ledger list only remaining `fail` branches. Do not call that property a Tier-1 proof.

### 2. Normal-path `DropLocal` silently cancels protocols that Tier 0 says must be consumed

Section 1.1 says three things at once:

- Every unmoved `AffineRaii` local, including `Arena[T]` and `Pool[T]`, gets `DropLocal` on ordinary block exit, `return`, and `fail`.
- That container may hold a `LinearProtocol` element only if `drop_fn` runs the element’s cancellation consumer.
- Normal execution still rejects an unconsumed `LinearProtocol` on every `return` and `fail`.

Move a `HostArenaLease` into an `Arena` and return. The bare local is consumed by the move, so Tier 0 accepts. `DropLocal` then runs `abort_lease`. The protocol ends without `reclaim` or `abort` in the source. That is accidental omission through a container, which is the hole cancellation consumers were added to close. An implementer cannot tell whether a nested linear value is still a Tier 0 obligation or is already discharged by the move.

On normal paths, implicit `DropLocal` applies only to `AffineRaii` whose elements are themselves `AffineRaii` or plain data. A container that still holds `LinearProtocol` elements is linear: the caller must run an explicit consumer. Compiler-inserted cancellation runs only for abandonment (realm kill, fuel exhaustion, cancelled frame), and only for obligations still owned by that frame.

### 3. Class 2 has two owners for one obligation

Section 1.1 gives each `LinearProtocol` value a Laser cancellation consumer, including bulk cancel of every live field in a frame. Section 1.2 also gives the Rust typestate wrapper a `Drop` that calls that same consumer, while `mem::forget` must leak rather than free.

The draft never says an `@export_abi` return **moves** the obligation out of the Laser frame. After `publish`, both sides can believe they own the token: Rust `Drop` reclaims it, and a later Laser abandon cancels it again. Idempotent double-cancel on a reused arena slot is how the UAF returns. Forget-safety (“leak, never UAF”) holds only if the side that does not own the token does not free it.

An exported Class 2 token is a move. After the move, Laser abandonment must not see it. Rust `Drop` is the only normal-path backstop. Laser cancel applies only to tokens still owned by a live Laser frame. One side frees.

### 4. A1’s bit-exact gate uses the GC mode section 3.1 says is not deterministic

A1 requires 100% bit-exact parity against `ibex-seam` on real slabs, 10,000 fuzzed slabs, and `IBEX_GC_STRESS=1`. Section 3.1 then says that flag is an uncontrolled stress switch, and that seeded, injectable GC points are a Phase 3 prerequisite because of that.

A binding A1 exit gate that demands bit-exact output under an uncontrolled collector will flake or stall A1. The deterministic GC work is correctly deferred; the A1 gate still depends on it.

Split the gate. Bit-exact parity is the corpus without stress. `IBEX_GC_STRESS=1` plus ASan/UBSan is a survival test: no UAF, no double-free, no leaked lease on the paths `Drop` actually runs. Bit-exact GC interleavings wait until the Phase 3 deterministic schedule exists.

The pre-A2 *implementation* slice should stay smaller than the pre-A2 *spec*: `DropLocal` and the uniform-move rule for `AffineRaii`, plus the Class 1 wrapper A0 already needs. Class 2 typestate codegen and abandonment bulk-cancel are A1 and Phase 3 work, against the rules above, so they do not sit on A2’s critical path.
