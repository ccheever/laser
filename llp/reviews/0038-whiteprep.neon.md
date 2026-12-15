# LLP 0038, Preparing raw text — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-WhitePrep.TXuVnu/panel/whiteprep.txt, SHA-256 400ac7f4e38c8f401f1204bc4337f3d7fe1c27d066a4eb68fe431e55ba26abe3

**Recommendation: Revise** (keep experimental; do not adopt).

**Correctness & Safety**
- **Raw text, UTF-8 window, source reconstruction:** `white_read`’s `4 * limit` window is sound for valid UTF-8: `limit` scalars take at most `4 * limit` bytes, so the `limit`-th scalar cannot be split. Source ranges reconstruct identically to `wide_collapse`, with `u32` overflow deferred via `may_fail`.
- **Style failures & leaf short-circuit:** `WS_INVALID` faithfully preserves `before`-then-`leaf` short-circuiting, `WS_BREAK` invalid-style panics, and O(1) box-close truncation.
- **Generation & transparent cells:** Packing `(index, generation)` into `u64` with a separate `rooted` flag handles zero keys. `white_transparent` skips `job.last` updates while still checking `leaf`, matching `whitespace.rs`. One latent assumption: `box_edge` truncates `raw` without truncating `atoms`, relying on atomics never carrying blank scalars.
- **Suspension, cancellation, ownership:** `Work` chunking (`prepaid`/`due_chunk`) matches per-scalar yields and shrinks the future from 768 to 736 B with no K heap allocation. However, cancellation/cut-drop heap tests and full test runs remain unexecuted.
- **Malformed input:** `white_read` rejects invalid/truncated UTF-8 and bad bounds without committing `job`, though callers must discard partially written `rows`.

**Performance, Comparison & Costs**
Even as an exploratory survey, the regressions are decisive: vs `prior`, `k` is slower on 11/12 `section` cases (`overflow` +170%, `accent` +96%, `rtl` +74%) and regresses `overflow full` by +143%. Comparing against `aligned` understates the cost because `aligned` inherits the slow two-pass `[0u64; 128]` stack buffer; `fused` Rust beats `k` by 32–107% across most non-trivial inputs. Worse, `small` (16 slots) beats `k` by 66% on single-item `overflow`, indicating uninvestigated buffer/codegen overhead beyond short items. Verification rises +3.0% (+25 ms) for just 8 `no_alloc`/`no_trap` sites while proving no semantics, and Rust build/authoring costs are unmeasured.

**Authoring Friction & Safer Ways to Beat Rust**
Manual `u64` bit-packing, duplicated sentinels, redundant verifier guards (`size>4`, `text.len>512`), and re-decoding valid `&str` bytes add friction without payoff. To beat Rust safely, eliminate the intermediate `u64` buffer: hoist or emit `WhiteRow` directly into pre-allocated slices, add an ASCII chunk fast path in K, or fuse raw gathering with `white_step` to reduce passes.

**Revisions & Retests**
1. Remove per-call `[0u64; 128]` zeroing; profile why `small` beats `k` on `overflow`.
2. Direct-write `WhiteRow` or fuse gather+collapse.
3. Run pending cancellation/cut-drop, million-row, and wide-dispatch tests, plus an atomic-in-leaf assertion.
4. Only after clearing `prior`/`fused` in `section`/`paid`, run the full 18-pair, two-link study.
