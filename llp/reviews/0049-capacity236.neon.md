# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/capacity236.txt, SHA-256 3577a770c061d8d8d9fe8741c7901e2153fd2608abc6b03c2d7a6a6b45fcb220

**Verdict:** Satisfactory for experimental integration (no ratification).

**Correctness blockers:** None in this diff.
- **Per-root budget & Lean binding:** For >256-word entries, `fragmentBudget` (`decide +kernel`) enforces `Fragments.fits` over `decodeAll words`: ≤256 distinct PCs per root, ≤1,024 total steps, depth <256, full coverage, and header discovery from PC 0. `explore` independently caps descent at `min code.length 256`.
- **Authority, uses & aliases:** `quad.lean`'s `access` rechecks `base == root`, `Group.small`, `Group.earlier`, and `edit && permit` on every retained-address load/store. `assignReg` strips all prior bindings for shared W/X keys (`0..31`), preventing shadowed-value recovery across `iterate`, `model`, and `quad`; `headerEnv` forgets derived addresses at headers.

**Advice:**
- Enforce `depth < 256` in Rust's `check_paths` to fail fast before Lean.
- Add negative tests for inline-helper W/X shadowing, wrong-root retained pointers, and addresses crossing headers.

**Rust comparison challenge:**
Using both ABI and inline baselines is stronger, but optimized Rust/LLVM can still fuse or vectorize across loops (e.g., `sweep`'s six passes) where K's 256-word fragment cap and header-reset rules constrain scheduling. K can beat Rust with the same guarantees by using proof-checked `commute` non-aliasing and retained addresses to emit exact, register-tight NEON/pair schedules without LLVM's conservative aliasing or profitability heuristics, especially across ABI boundaries.
