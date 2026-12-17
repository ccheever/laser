# LLP 0049.010, What should travel through a call? — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/contracts119.txt, SHA-256 7eb5e122248863922ee28567d5e32179188023e5503b78b9d283963646d913b1

### Second Design Review (No Ratification)

The revised research and three RFCs tighten scope, but each RFC retains a concrete blocker or over-reduction.

#### 1. RFC 0049.010.000 (Contract Replay): Proof vs. Authority to Elide
Separating *proof of coverage* from *authority to elide* (never transferring replay masks to emitted units) is right, but two blockers remain:
- **Pipeline ordering:** `BoundModule::check_graph` runs `BoundModule::replay` per module and aborts immediately on `check_coverage` failure, before graph-level replay can execute. `check_graph` must defer unresolved cross-module `ensures` until connected replay succeeds.
- **Body leakage:** Including "the real leaf body" in the replay copy risks proving callers from implementation details rather than contracts. If the local call rule inspects callee bodies, weakening `ensures` to `result<=8` will falsely pass. Replay must abstract leaves to their already-verified `requires`/`ensures`.

#### 2. RFC 0049.010.001 (Sibling Facts): Exact Loan vs. Alias
Keying facts by exact `LocalId` and rejecting alias substitution is sound, but `validated.rs` has two blockers:
- **View eligibility:** `Context::slots` and `Facts::kill` only recognize `p.is_param`. Accepting `let keys = buf.take_mut(k)` passed as an `In` argument requires tracking `(root, part, cut)` metadata per view without widening `editable()` to arbitrary locals.
- **Invalidation asymmetry:** `Facts::write` kills `buf` on writable `SliceTake`/`SliceTail`. Naive descendant invalidation would falsely kill `keys` when `data = buf.tail_mut(k)` follows validation. Writes to `buf` must kill both siblings, while writes to `data` spare `keys` only when `Cut::stable` matches and `Part::opposite` holds. Also verify whether `Cut::stable` (`local.mode == ParamMode::In`) excludes non-parameter `let` cuts.

#### 3. RFC 0049.010.002 (Operation Selection): Actual Returned Result vs. Presence
Moving from graph presence to the returned-value chain blocks decoys, but over-reduces: requiring every intermediate body to return *precisely* one unconditional call cannot select the motivating two-call Ibex3 scan wrapper or any wrapper with validation or combinators. It solves trivial forwarders, not realistic extraction.

#### 4. Challenging the Rust Comparisons & Beating Rust
- **Weak comparisons:** Fused Rust NEON beats selected K by 1.99x at 64 words and ties at 65,536 words (`0.952 [0.873, 1.032]`); split safe Rust also wins at 64 words (`1.209`). The split interface is non-shipping, batch reuse gains (`~0.75x`) match Rust because neither compiler elided a scan, and low-byte K vs. narrowed Rust confounds semantics and layout.
- **How K can beat Rust with equal guarantees:** (1) Convert *proof* into *certified authority to elide*: use `validated` data invariants (e.g., `keys[i] < 16`) to legally eliminate bounds and overflow checks that safe Rust cannot prove without `unsafe`. (2) Inline and fuse verified leaf IR/ASM across closed-graph boundaries to erase the 64-word call tax. (3) Verify fused SIMD loops directly instead of isolating small `unsafe asm` calls behind ABI barriers.
