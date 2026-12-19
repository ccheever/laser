# LLP 0049.017.012.000, Pure conditional values — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/choiceguard231.txt, SHA-256 6130edea20243181432d804a65b924a0b795827406a1b7d371cf328435e4de5a

**Disposition — Hold for final evaluator trial (no ratification).** No soundness blockers found.

**Code & Proof Review:**
- **Evaluator & Negative Control:** `run_tac` in `loopcheck.lean.in` is rejection-only; `decide +kernel` still discharges `decodeAll` and `validate = some true`, keeping `equivalent` axiom-clean. `Forced.lean` confirms bypassing `run_tac` cannot forge a proof.
- **Legacy Cost & Compatibility:** `check_paths` accurately tracks weighted split cost. The 1,024/1,025 boundary confirms legacy acceptance at 1,024 and early refusal at 1,025 (2.93 s / 0.76 GiB vs. 43.23 s / 46.3 GiB). Acyclic `match_key` is preserved.
- **Mixed Cases:** `assert_mode` verifies `byValue = false` for `mixed` and `byValue = true` for read-guarded `guarded`.
- **Blocker:** The final trial with `Lean.Elab.Tactic.Basic` is still running; full-suite compatibility, compile latency, and RSS overhead remain unverified.

**Rust Challenge & Beating Rust:**
"No shipping Rust equivalent" ignores `rustc -O -C target-cpu=native` (4× NEON auto-vectorization) and `core::arch::aarch64` baselines. With equal guarantees, K can beat Rust by proving 128-bit NEON ops (`ld1`, `cmeq`, `eor`, `bsl`, `add`) lane-wise under `AccessOK`, combining zero-overhead bounds/alias proofs with multi-accumulator unrolling and load/ALU interleaving without `unsafe`.
