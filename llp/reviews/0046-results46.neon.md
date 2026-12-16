# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/results46.txt, SHA-256 92b24c7c8b15a07b8dafdf33b7ac62f5a80fca480194eee065bb1f6616a54da1

### Rust Comparison & How K Can Beat Rust
The Ibex comparison is asymmetric: K’s stripped PC-walk beat Rust (0.896–0.931×), yet Rust has no shipping API with only those outputs. Meanwhile, pinning one `ubfx` gave no consistent gain (0.995–1.006×; 1.011× slower on mini-runtime fill). Pinning three `ubfx` ops is unlikely to beat LLVM or shipping Rust `decode_inst`—and hoisting `shape`/`opcode` before `n==0`/`TRUNCATED` adds speculative work and live registers. To beat shipping Rust with identical guarantees (`no_gc`, `no_alloc`, bounds checks), K should target macro-wins: SIMD/NEON multi-instruction decode blocks, eliminating redundant slice-tail checks via proven bounds, and write-once `Instruction` initialization over zeroing 40 bytes/call.

### Research & Alternatives
Alternatives:
1. **Named copy-record return (0046.020):** preserves K’s nominal types, ABI, and portability.
2. **Anonymous tuples (`outputs x10 x11`):** less boilerplate, but expands core K types.
3. **`out` pointers:** adds aliasing and `memory` clobbers.
4. **Optional/symbolic pins (`width any`):** lets LLVM allocate while pinning instructions, curbing inline register-pressure regressions.

**Design choice:** Prefer **0046.020’s named copy-record**, later adding optional unpinned outputs and narrower integer fields. No ratification.

### Challenging 0046.020
- **Semantics & constraints:** `+&r`/`=&r` handles tied/changed inputs cleanly, respecting Clang’s ban on input+clobber overlap. However, `register __asm__` locals can force extra moves when inlined, and zero-initializing the C record relies on SROA to avoid stack spills. Clarify if `has_total_exit`’s two-arm `if` applies to record literals.
- **Typing & source stability:** Restricting fields to `u64` forces `as_u8` casts in `decode_inst`. Requiring *declaration order* couples assembly blocks to record layout edits. Parsing a local record in `compact` breaks its syntax-only `u32`/`u64` check.
- **Proof & compile time:** Extending Lean’s `machine`/`agree`/`disagrees` to `List Value` with length checks is sound, but leaves C lowering/SROA unverified and scales proof terms 2–6×. Extra `register` variables and per-field differential checks raise compile time.
- **Proposed test:** Omits speculative-decode cost on `UNKNOWN`/`TRUNCATED` exits against shipping Rust’s full `decode_inst`, and lacks a record no-spill check.

### Concrete Tests
1. **View base:** `inputs x9` (view), `outputs a x9 b x10`—reject if `x9` is unmodified; accept if overwritten.
2. **Tied late-read:** `inputs x9 x10 outputs a x10 b x9` writing `x10` before reading `x9`, verifying early-clobber.
3. **Order & exits:** Reject out-of-order fields (`shape` before `width`); test two-arm `if` returning literal records.
4. **SROA & shipping Rust:** Assert zero stack spills for `Parts` in linked `decode_inst`; benchmark full typed decode (including cold/truncated inputs) vs shipping Rust.
5. **Final-field fault:** Flip one bit in `opcode`; verify both `LASER_TRAP_CONTRACT` and Lean `disagrees` fire.
