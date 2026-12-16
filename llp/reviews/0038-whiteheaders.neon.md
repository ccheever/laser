# LLP 0038, Borrowing item groups — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-WhiteHeaders.wl3nDJ/panel/whiteheaders.txt, SHA-256 fdee3e54439e9921ee151fe66db168986e99f38beaa22d1fecc6032a27d241ca

**Recommendation: Revise.** Borrowing `Parts<Item>` slices is a sound direction—`accent` section drops 23.6% versus `Prior`—but `rtl` (+8.9%) and `brackets` (+4.6%) regress, K still trails `Aligned` and `Valid` by 2–4% and `Fused` by 39% on `rtl`, and the 5-pair survey leaves `Full` inconclusive.

**Provenance, mutation, and semantics:** `Items::parts()` cleanly avoids cloning `contiguous`, and `white_headers` commits `job.leaf`/`job.last` atomically on success. However, `gather_group` computes `end = item.bytes.end - first` without checking `item.bytes.start == first + len`, implicitly trusting `Items::append` contiguity despite `Item` exposing `pub` fields. `Items::single_text` is similarly brittle if any future mutation bypasses `append`. Capping `white_headers` at `WS_BATCH` (128) bytes throttles multibyte UTF-8 compared to `white_read`’s 512-byte window, and rejecting `tag > WS_BIDI` shatters batches on `rtl`’s atomics. Extending `white_headers` to atomics requires passing `places: bool` into `white_transparent`; otherwise `AtomicPlace` will corrupt `job.last` and break collapsed-box detection in `white_edge`.

**Scheduler, failure order, and cancellation:** All K loans stay on the synchronous stack and never cross `.await`, so cancellation is leak-free and the future shrinks to 720 bytes. Deferring missing styles and wide sources to the single-item path preserves failure order, though `white_group_tests` lacks failure-order cases straddling a batch boundary. The main scheduling drag is eager zero-initialization of 1.5 KB `headers` and 1 KB `words` arrays before verifying `used >= 2`, compounded by reserving byte length instead of scalar count near checkpoints—explaining the `rtl` and `brackets` regressions.

**Verification, comparators, and friction:** Lean certifies 856 safety sites and `result <= WS_BATCH` (eliding 576 checks, worth ~13.6% against `Forced`), but proves neither functional equivalence, UTF-8 semantics, scheduling, nor ABI/codegen. Ergonomics friction shows in SMT-pleasing workarounds (`let stop = item.end`), redundant in-loop bounds guards (`i >= WS_BATCH`, `part >= WS_BATCH`), and manual bit-packing across duplicated `white_words` constants. Tellingly, `Valid` (which also re-validates UTF-8) beats K by 2.5–3.2% on `accent`/`rtl` section, showing K’s gap is FFI/loop/codegen overhead rather than Rust’s `&str` trust. Build and link-order costs remain unmeasured.

**Fixes and beating Rust:** Pre-scan for `used >= 2` (or use tiered small/large scratch like `gather`), assert `item.bytes.start == first + len`, pass `places` to handle atomics, raise the loan to 512 bytes, and run the full 18-pair, two-link-order study. To beat `Fused` Rust without weakening guarantees, eliminate double-marshaling: write `WhiteRow` directly in K—or fuse item reading and `white_step` collapse in K to remove the `raw` allocation—and add a verified ASCII fast path to avoid per-byte `left_decode`.
