# LLP 0038, Preparing raw text — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-WhitePrep.TXuVnu/panel/whiteprep.txt, SHA-256 400ac7f4e38c8f401f1204bc4337f3d7fe1c27d066a4eb68fe431e55ba26abe3

**Revise. Keep the experiment in LLP 0038 and retain shipping Rust.** The incremental blank summary is promising, especially for long leaves. The survey exposes substantial costs worth investigating before extending this interface.

### Correctness and ownership

The UTF-8 window argument holds for valid input starting at a scalar boundary. Four bytes per output slot suffice even when the window cuts a later scalar. Text reconstruction correctly adds the item origin, consumed offset and relative byte ends. Other kinds retain their original spans. Assert strictly increasing ends within the window before publishing rows. Test malformed suffixes beyond the output limit, source arithmetic near `usize::MAX`, and every multibyte split.

The leaf summary appears faithful to the original short circuit. An invalid preceding style wins even for a forced break, a nonblank predecessor suppresses leaf inspection, and the first disqualifying leaf cell wins. Preserve CRLF’s skipped second style. Add differential failure tests combining these cases with transparent controls, both place policies, repeated node indices across generations, unmatched closes and nested decoration.

The synchronous loans and Rust-owned vectors look sound. Matching final polls and residual credit does not establish identical suspension points. Compare committed progress at every checkpoint, cancel each owning job, drain releases and verify retained bytes and atomic payload lifetimes. Measure worst-poll latency. `white_next` can still traverse a million transparent rows within one charge.

### Performance and verification

Overflow deserves priority. K takes 170% longer than Prior and 107% longer than Fused in Section, with a 143% Full regression against Prior. This is a long single item. Short-item overhead alone cannot explain it. Clean synchronous cases bypass the reader entirely.

Aligned isolates the buffered implementation imperfectly because Rust can inline and trust UTF-8. Keep Fused as a primary engineering comparator. Profile scratch initialization, ABI calls, decoding and row copies separately. Try bounded direct writes into exclusively borrowed output, a checked ASCII bulk path and smaller adaptive batches. Preserve immediate yields and rejection semantics.

The 32-byte future saving also occurs in matched Rust. Measure stack peaks separately. Verification’s preliminary 3% increase remains uncertain. Repeat isolated clean and incremental builds against matched Rust, including application linking, proof retries and authoring time.

Named records and loans help readability. Packed words, numeric sentinels and repeated cursor bounds invite mistakes. Explore typed packed results and verifier-supported bounded cursors in sub-RFCs. Retest both link orders, all workloads, forced checks and cancellation before drawing performance conclusions. Continue experimental sections once correctness and ownership checks pass.
