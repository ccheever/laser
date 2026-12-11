# LLP 0011 Laser v2 (Pass 2) — xAI panel review

**Reviewer family:** xAI
**Provider / runtime:** Grok CLI; `grok -p ... -m grok-4.7 --reasoning-effort xhigh --deny "*" --no-subagents --no-plan`
**Reported model:** grok-4.7
**Date:** 2026-12-11 (UTC); started 2026-12-11T07:18:18Z, finished 2026-12-11T07:23:49Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; Pass 2 on the frozen revised packet; all tools denied (`--deny "*"`, `--no-subagents`, `--no-plan`; Linux host lacked `bwrap` for `--sandbox`)
**Input SHA-256:** `ca73a7319d0d482c4d11033672b51a3755583d340aba9e0333f8a7b04684d717`
**Response SHA-256:** `8a356faaf1ee11246b2d774b5a1167bdc2e145efb4d0eb7b0ac431f10f4011bd`

[observed] Independent Pass 2 review of the [frozen Pass 2 packet](0011-laser-v2-ibex3-systems-partner.pass2.panel-input.md): LLP 0011 after Pass 1 directional revisions. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

**Verdict: ready with minor fixes.** The Pass 1 direction holds: lexical Laws 1–5, link-bound capabilities, the `ibex-ts` fork, two-regime generics, and Beam-Light are the right architecture. Do not lock `LLP 0011.000` until the four amendments below are in the laws, the execution protocol, and the Target A bars. These are lock-blockers. They are not a restart.

Confidence: 75.

### 1. Law 3 misses the suspensions that actually move memory

Law 3 bans views across Laser `yield` / async / fuel checkpoints. The partner runtime suspends somewhere else. `Ptr32<T, Cage>` is defined as movable at any `ibex` GC safepoint, and `HostArena` copy-on-promotion can run on a minor GC during a turn. Nothing makes a `Ptr32` in a Laser local a GC root, and nothing ends a Law 1 lock or a `HostArenaSlice` when Laser calls into a realm that allocates, collects, or re-enters.

`offset + sizeof(T) <= cage_limit` still passes after the object moves. A mid-turn promotion that frees external bytes while the caller holds `HostArenaSlice` is a use-after-free. A JS callback into `publish` or `writable` while an outer `with` block still holds the frame is a second writer. Law 1 is a compile-time scope. It is not a lock the VM obeys.

Extend Law 3 to every foreign invalidation point: a call that may allocate in the cage, GC, or re-enter. Bare `Ptr32` does not live across that point. Reload it from a slot the `ibex` collector already traces, or confine `cage_load` / `cage_store` to dispatch frames whose root record `ibex` scans. Re-entering the VM ends derived views for that realm, the same way `yield` does. `HostArena` bytes stay pinned until the Laser turn scope returns. Promotion retargets JS roots at turn end. It does not recycle the external buffer under a live native pointer.

### 2. Fuel and DST still admit a blocking production lowering

The new protocol makes DST a seeded scheduler and tells `raw` calls to declare a cost bound or poll a budget hook. Polling cannot preempt a blocking `recv`. Production `io(net)` is unspecified, so it can lower to libc even when the DST link binds `sim_net`.

Target B’s fuel, cancellation, and OOM bars are then true only in the simulator. A tenant request stalls the host thread in the kernel, which is the failure `ibex3`’s fuel model exists to prevent. Bit-identical sim replay does not test that path.

Lower every `io(*)` operation to a Law 3 suspension completed by the same scheduler in production and in DST. Charge fuel for the wait. Cancellation and fuel exhaustion are states of that queue. Blocking libc on a fueled path fails `laser audit` as a containment break, rather than appearing as an unbounded-call note.

### 3. The object-code tailcall gate can discard the C11 plan

Checking that a pinned Clang actually emitted a tail call is the right response to a silent `musttail` drop. `llvm-objdump` cannot establish `@cc(preserve_none)`: disassembly does not show the register contract. On AArch64 a correct tail call is often a veneer or an indirect branch, so a ban on `bl` fails real Clang output.

Section 3.3 treats failure of that gate as the trigger for a second backend. A false failure then replaces the `emit_c` fork with a new code generator and a second trusted emitter.

Gate the build on LLVM IR: a `musttail` call, matching handler signatures, no pending cleanup, and `preserve_none` on that call. Keep one pinned-triple disassembly golden test for the A3 dispatch slice. Open a backend change only if Clang will not attach `musttail` to correct IR. An objdump mismatch updates the golden test.

### 4. The Target A Lean bar proves a model and gates the milestone on it

The Phase 2 exit bar requires a Lean 4 proof of `FrameBuffer` publish/detach, `HostArena` copy-on-promotion, and `Ptr32` cage bounds. Through Phase 3 the C11 emitter is still trusted, and the hash-bound witness checker arrives in Phase 4. A Phase 2 Lean development can show a hand-written state machine. It does not show that the binary, the collector, or the emitter implements that machine. Copy-on-promotion is a GC argument, large enough to stall Target A, or small enough that the bar would over-claim.

Make Target A’s seam bar an executable state machine run in lockstep with Pilot and `ibex3`: publish, detach, pin-until-return, turn-end promotion, cage bounds, plus CBMC on the seam header and the Tier-0 invalidation rule from item 1. Move Lean to Phase 4, bound to that model and the `TypedIR` hash. Keep the emitter on the TCB ledger until lift-back exists.
