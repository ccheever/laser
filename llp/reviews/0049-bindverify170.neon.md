# LLP 0049.017.009, Composition across modules — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bindverify170.txt, SHA-256 1ad52f4c469b117a72b4ef23cba0ac900e20980883a2ceb050484aaf1489e0c1

### Verdict: Ready to Land
No blocking bugs found. Once the rerunning suite finishes green, this opt-in proof export is ready to land as a scoped experiment. All first-pass blockers—resolving targets inside one checked `ProgramIr`, rejecting mixed projects, testing malformed IR, independently pinning `copy` vs `double` and original vs rebound instruction words, and testing `written` vs `published`—are cleanly addressed.

### Soundness, Trust Boundaries & Limits (Non-Blocking)
- **Correctness & refusals:** `project_client_input` enforces single-`ProgramIr` identity (`ptr::eq`), unique public K clients, strict backward reachability (`reached.len() + 1 == targets.len()`), and arity/mode/slot checks. `Consumer.olean` compiles with only `import Prefix` and is verified unchanged (`snapshot`) across schedules A/B, placements, and renames.
- **Limits:**
  1. *Trusted gaps:* IR-to-Lean quotation and lowering-to-linked-binary remain trusted (`test-region` only replays flattened `local.lsrk`).
  2. *Aliasing:* `Context::call` catches duplicate `InOut` slot IDs, not views aliased via `aliasView`/`SliceTake`/`SliceTail` (soundness relies on K's borrow checker via `program.has_errors()`).
  3. *Fragment:* Loop-free `u32`-slice clients only; Ibex3 byte views and records are properly refused, and `Falsify.lean`'s `published` law is a standalone word model, not a byte-decoder proof.
- **Concrete remedies (follow-up, not blocking):**
  - Also assert `program.k_sources.contains_key(&self.module.name)` in `project_client_input` for symmetry with client modules.
  - If generalized beyond this trial, generate `Consumer` quotations directly instead of hand-transcribing `caller`/`schedule`.

### Challenging the Rust Comparison
- **`copy.rs` handicaps `ra`/`rb`:** `#[inline(never)]` on Rust's `checked` and `split` plus indexing `d[i] = x` via `s.iter().enumerate()` (which retains a per-iteration bounds check on `d`) explains why K beats `ra`/`rb` on `4096-full` (`0.68x`). When Rust uses `s.iter().zip(d)` (`tuned`), K and `tuned` tie on `4096-full` (`~0.95–1.02x`).
- **Call overhead dominates short/early-stop paths:** Imported K (`ia`/`ib`) is `1.25–1.60x` slower than local K (`la`/`lb`) and `1.5–2.8x` slower than `tuned` Rust on `8-full` and `*-stop`.
- **Ibex3 (`pc.rs`):** K beats `matched` (`0.92–0.97x`), but `tuned` Rust (`#[inline(always)]` + `WIDTH` table) beats K by `1.18–1.31x`.

### Improving K Performance While Keeping Guarantees
1. **Cross-module inlining / LTO** for proved imports (`split`, `checked`) to eliminate the `25–60%` `ia/la` call overhead on short/early-stop paths without altering the source-level contract.
2. **Preconditioned internal entries** (keeping public guards intact) so `last` does not re-check `src.len <= dst.len` and `cut <= src.len` inside `split` and `checked`.
3. **Bounds-check elimination / table-lookup lowering** in `decode_pcs` and `last`'s `dst[n-1]` load to close the `~20–30%` gap to `tuned` Rust.
