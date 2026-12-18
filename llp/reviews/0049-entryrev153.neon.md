# LLP 0049.019.001, Public machine procedures — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/entryrev153.txt, SHA-256 21fb33cd7ce57f13b5d115e44287d0cf2417ec716adf1d673763478a8a26c2aa

**Verdict:** Scope is right for an experimental opt-in (standalone Darwin Arm64 `u32` leaf, explicit flag, no fallback), but **evidence is not yet adequate**: the artifact shows `"linked": null`, `"runtime_binding_verified": false`, and no recorded runs for rewritten `deposit`, `mix`, negative tests, or benchmarks.

**Blocking discrepancies:**
1. **Proof boundary:** `projection` (64-to-32-bit high-bit independence) is disconnected from `machine` and `equivalent`. `machine` evaluates 64-bit `x` ops directly on 32-bit `E`, so dirty upper bits are assumed away rather than proved via 64-bit state simulation. Also, `prove_asm.rs` gates `target_os = "macos"` without `target_arch = "aarch64"` or passing `-target arm64-apple-darwin` to `clang`.
2. **Execution claim:** Linked-image and in-process runtime evidence are absent.

**Next step:** Before opt-in, execute and archive the Stop matrix (both `deposit` schedules, `mix`, negative mutations, `--require-linked-entries` on a linked client, in-process verification) and add the `aarch64` guard.

**Rust baseline & speed:** A C-ABI `out_ret` Rust baseline handicaps Rust with an extra store and call boundary. To beat idiomatic Rust without weaker proofs: return `u32` in `w0` (status `0` is already proved), admit branchless `csel` and indexed loads in `model.lean`, and inline proved blocks into callers.
