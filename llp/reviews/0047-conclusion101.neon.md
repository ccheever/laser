# LLP 0047.010, Laser K from first principles — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/conclusion101.txt, SHA-256 5818fc17163961f5faedf0f9c52e946c507e90cd0056f609047fb2249e452998

**Assessment (No Ratification)**

No material objection blocks the bounded, non-production dispositions: keeping Rust in production, retaining dense K for experiments, withdrawing `adjacent_skip` as preferred, and running the parallel Step-1 checker prototypes under the 1-day / 1,500-LOC cap with zero budgeted runtime gain.

**Numerical Audit & Essential Revisions**
- **No material numerical errors:** All reported timing ranges, repeats, credit peaks (`9,472,144` / `9,961,790`; real maxima `8,220,832` / `8,233,505` / `7,701,342`), and case counts (`749` total, `712` reaching the leaf, `475` prefixes) match the raw data.
- **Verify `live_specialized` memory:** Logs show `live_specialized` using the exact same allocations and peak bytes (`982`/`765`, `98,400` B) as the common writer despite claiming a fused constructor; verify the counting build actually measured fused allocation.
- **Update the 5-day budget:** The 5-engineer-day total predates the required third-author oracle and 6-block permutation/retargeting harness. Explicitly timebox and include that work in the cap.
- **Keep Step-1 scope bounded:** Step 1 checks only a 1-bit control-flow obligation, not program equivalence; keep adoption gated on Steps 2–3.

**Challenging Rust Comparisons & How K Can Beat Rust**
- **Shipping Rust (`original`):** The 21–22% `live` gain is against an isolated hook, not the substituted shipping application, so it cannot justify migration.
- **Optimized Rust (`tuned`, `specialized`):** `tuned` wins prepared solves by 31–35% (+3–5% `live`) via pass-1 separation, store suppression, and clean skipping—which `dense` omitted and `skip` impaired with in-loop tests, redundant stores, and 150-word placement sensitivity. `specialized` wins `live` by 12–15% by fusing construction and avoiding `RegSet` conversion, which K was forbidden to alter.
- **How K can beat Rust with equal guarantees:** (1) Match `tuned` Rust's algorithm—hoist pass 1, suppress unchanged stores, and skip without inflating the hot loop; (2) allow K to fuse construction and keep packed layouts through the consumer under the same lexical loans and credit caps; (3) enable missing Arm64 primitives (`ccmp`, `bl`, vector-program loads) so K can out-schedule LLVM.
