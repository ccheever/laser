# LLP 0011 Laser v2 (Pass 2) — Claude panel review

**Reviewer family:** Claude
**Provider / runtime:** Claude Code CLI; `claude -p --model claude-fable-5-1 --effort xhigh --tools ""`
**Reported model:** claude-fable-5-1
**Date:** 2026-12-11 (UTC); started 2026-12-11T07:18:17Z, finished 2026-12-11T07:24:40Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; Pass 2 on the frozen revised packet; all tools disabled (`--tools ""`)
**Input SHA-256:** `ca73a7319d0d482c4d11033672b51a3755583d340aba9e0333f8a7b04684d717`
**Response SHA-256:** `c5b2bdb8cc41459c4d25301ce843af73888b21e759fa86c675a107a351e9da26`

[observed] Independent Pass 2 review of the [frozen Pass 2 packet](0011-laser-v2-ibex3-systems-partner.pass2.panel-input.md): LLP 0011 after Pass 1 directional revisions. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

**Verdict first:** ready with minor fixes, confidence 75. Pass 1 settled direction and I would not reopen any of its five decisions. What remains are five spec gaps at the seam. All of them belong in the Phase 0 spec lock, and none blocks starting the `ibex-ts` fork or the syntax trial.

**1. The HostArena lease contradicts Law 3 under resumable fuel.**

Issue: §2.3 types the host-to-VM transfer as a turn-scoped borrow. Target B runs fuel-sandboxed tenant realms inside per-connection `machine` state. The RFC never says whether a fueled turn can suspend while the lease is alive. If it can, the connection machine yields to the scheduler while the cage still holds a 64-bit pointer into the pooled receive buffer. That is a view held across a suspension point. Law 3 forbids it, but the checker cannot see it because the reference lives in the cage, not in a Laser frame. If it cannot, every fuel exhaustion forces a promotion copy, and the zero-copy claim needs that caveat.

Why fundamental: this is the exact boundary the Target A Lean proof is meant to cover, and the RFC now claims zero UAF by construction. As written, Laser code can legally recycle or compact the buffer while the VM still points at it.

What instead: make the lease a move, not a borrow. The buffer moves into the realm and a linear lease token comes back. The token is an owned value, so machine state may hold it across yield under Law 3 unchanged. Reclaiming the lease forces promotion of surviving strings and returns the buffer. State that the Lean model includes suspension and lease cancellation, not only a synchronous turn.

**2. The laws forbid the RFC's own view-producing accessors, and container authorship is undefined.**

Issue: Law 1 says no reference may be returned from a function. The Tier-1 row lists `split`, and every §6 sample derives a writable view from a method on the frame. So some functions return views. The document does not say which ones, or how their lock attaches.

Why fundamental: if only compiler intrinsics may produce views, every owning container must be built into the compiler or written in `raw`. That puts pools, arenas, slab tables, and every scene-tree or struct-of-arrays accessor Target B needs into the TCB. The raw line-count bar then becomes hard to meet honestly. If user functions may produce views, the RFC must say how without a lifetime solver.

What instead: adopt single-root projections. A function may return a view only if its signature names exactly one `in` or `inout` parameter as the root, and the returned view inherits that parameter's lock. One root, lexical scope, no solver. Also set lock granularity at the field path rather than the whole root. Otherwise Target B cannot parse into a receive buffer while writing a send buffer on the same connection.

**3. Cage pointers are bounds-checked but not GC-stable, so verified dispatch is only contained dispatch.**

Issue: a `Ptr32` becomes stale at any GC safepoint. The checked load proves alignment and cage bounds only. A handler that holds a cage pointer across an allocating operation reads another object's bytes, inside the cage, as the wrong type.

Why fundamental: stale-after-move is the dominant bug class when native code hosts a moving GC. A3 exists to write the dispatcher in safe, verified Laser. Without this rule, Summary item 1 covers process memory only, and the seam proof covers containment only.

What instead: treat cage pointers as derived views of the realm, invalidated by any operation carrying a may-GC facet. Add a `no_gc` facet so most opcode handlers prove they never allocate and may carry pointers through the tail chain. Allocating handlers re-derive. This reuses the lexical machinery already adopted and adds no new theory.

**4. Pass 1 over-rotated capabilities to "static, bound once", which breaks Target B's per-tenant budgets.**

Issue: §2.2 describes capabilities as static parameters bound once at main or link time. The same section charges each allocation against a realm or request byte cap. Target B requires per-tenant OOM kills and epoch-fenced capability handles. A capability bound once at link time cannot be attenuated per request.

Why fundamental: this is a contradiction the Pass 1 revision introduced. Dropping effect handlers was right, but handlers were also the only place dynamic attenuation could have lived. If agents read "static" literally, the router cannot be written as specified.

What instead: define capabilities as first-class affine values. Roots are created only in `main`. Attenuation is a pure derivation yielding a sub-budget or sub-scope capability. "Link-bound" should mean only which implementation `main` receives, simulated or OS. One paragraph fixes it, but it changes signatures, so it belongs in the spec lock.

**5. Target A embeds Laser inside Rust, so its zero-glue bars can be met by relocating the glue.**

Issue: A2 and A3 replace subsystems that ibex3's Rust code calls. That direction requires Rust-facing shims and layout mirroring on the ibex3 side. Schema generation emits descriptors for TypeScript, Swift, Kotlin, and Wasm, but not Rust. The exit bar counts raw lines on the Laser side only. Open question 4 leaves the boundary unresolved.

Why fundamental: the thesis is that Laser removes seam duplication. If Target A moves duplication into ibex3's Rust and does not count it, the prove-it proves nothing about the thesis.

What instead: resolve open question 4 before Phase 2. Define the A2 and A3 boundary as a C ABI owned by Laser, emit Rust bindings from the same schema source, and count shim lines on both sides in the raw and glue bars.

**Minor fixes worth folding in:**
- Phase 0 Part A measures authoring accuracy from a two-page card, which mostly measures training familiarity. The user deprioritized that. Weight the structural ceiling metrics above accuracy, or the trial selects Rust-Subset by construction.
- Pilot has no cage model, so three-arm parity for A3 and Target B needs recorded-trace stubs at the seam. Say so.
- The direct-backend escape hatch is disproportionate to a musttail failure. List a computed-goto single-function dispatcher as the first fallback.

**Final verdict:** ready with minor fixes. Confidence 75. Items 1 through 4 are amendments to Laws 1 through 5 and §2.2 for the Phase 0 spec lock. Item 5 is a Target A measurement rule. Phase 0 and the Phase 1 fork can start now.
