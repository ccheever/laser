# LLP 0049.019.004, Block facts — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/writecode157.txt, SHA-256 a7496330c324379a6c514eda9739035c6f25815a137418c7454f0fdcc5046f9e

**Concrete Issues (Prioritized)**

1. **Label namespace / `else:` bug (`expand.rs`):** `Builder::emit` checks `identifier(name)` instead of `variable(name)`. Top-level `else:` (or `x0:`, `log2:`, `stride:`) is accepted as a label instead of rejected, and can shadow keywords or expressions.
2. **Expression / expansion gaps (`expr.rs`, `expand.rs`):**
   - `expr::resolve` matches `adr` offsets only on exact `"-("`/`"+("` without spaces; stray `(` expressions leak to confusing downstream errors; unary `-` (`#(-4)`) is unsupported.
   - `repeat` checks `starts_with("comptime for ")` and `"bind "` (space-only), missing tab-separated forms.
3. **Aliasing:** `bind` blocks overlapping bindings (`w0`/`x0`, `s0`/`v0`), but raw registers (`w7` aliasing `next=x7` in `hit-blocks.lsrm`) pass undiagnosed—consistent with physical semantics, though `bind` also admits `x16..x17`/`v*` that `Entry::parse` only rejects later.
4. **Approval boundary:** `Entry::parse` now runs `expand::prepare` and `resolve`. Soundness holds because `align` stays gated and instruction/Lean checks run post-expansion, but expansion bugs now sit on the public proof path.
5. **Tests:** `symbolic_layout_reproduces_the_complete_linked_search` silently returns when `setup()` is `None`, contradicting the RFC's missing-tool failure rule. Missing coverage for malformed `comptime if`/`else:`, `adr` offset overflow, and `--prove-asm` on expanded inputs.

**Rust Comparison & Speed**
- Comparing hand-tuned `clz`+`br`+NEON assembly against Rust conflates microarchitectural specialization with compiler quality; benchmark varying `used` distributions where `br target` risks indirect-branch mispredictions.
- **Speed without weakening guarantees:** Replace per-plan `llvm-mc` subprocesses (`encode()`) with an in-process encoder—the independent Lean decoder preserves identical word-level soundness.
