# LLP 0049.017.012.000, Pure conditional values — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/choicefix231.txt, SHA-256 e4ee274a305ad9f61817ac8bfbf3f0f702fea3d23dba46ea1e6680ae60cad2b1

**Disposition:** Code and proof blockers resolved; ready on expressiveness only (no ratification; performance claims remain unverified pending active trial data).

**Prior Objections Addressed:**
- **Preflight (Fixed):** `preflight` in `loopcheck.lean.in` now bounds `p.initial`, `p.result`, `p.body`, `c.enter`, and `c.header` before grouped checking on both value and legacy-grouped paths, preserving the direct `follows` exemption.
- **Double Evaluation (Fixed):** `selectReplay` and `selectedReplay` compute `(byValue, validate)` in one `checkFor` pass, eliminating duplicate kernel evaluation while keeping `equivalent` sound.
- **Tests (Fixed):** `group_tests.rs` now covers nested choices, mixed `cbz`/`csel`, helper flag-kill rejection, an in-bounds extra load inside `full:`, `preflight`/`Group.join`/`charge` edges, and budget boundaries (9 vs. 10; 13 vs. 14).

**Soundness & Logic:** `E.narrow`, `E.pick_eval`, `Group.joined`, `Group.compact_fold`, `Decision.apply` (clearing unsigned-guard state on value `csel`), and `check_paths` weighted accounting are sound. No semantic blockers found.

**Rust Challenge & Beating Rust:** Comparing scalar ARM64 (`batch`/`lanes`) against `rustc -O -C target-cpu=native` concedes 4× NEON auto-vectorization; "no shipping Rust equivalent" also ignores standard `-O` or `core::arch::aarch64` baselines. With equal guarantees, K can beat Rust by adding verified 128-bit NEON ops (`ld1`, `cmeq`, `eor`, `bsl`, `add`) proved lane-wise under `AccessOK`, combining zero-overhead bounds/alias proofs with multi-accumulator unrolling and load/ALU interleaving without `unsafe`.
