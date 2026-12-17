# LLP 0048, Language design — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer96.txt, SHA-256 b13907b2baace9fffdc07cc1e7a77db02b654436b737ca21f833ce65e0e73fd2

**Overstatements**
- "Optimized safe Rust" is one untuned autovectorized loop. The fastest arm is `unsafe` Rust intrinsics, ~1.3× faster than libyuv, so normalizing to libyuv flatters portable K: 1.53× there, 2.04× to the best arm at 960. No shipping Rust arm exists.
- The quoted 1.03 portable-vs-Rust ratio is the best width; the CSV shows 1.06 at 1920, 1.10 at 320 and 1.16–1.25 at 16. The doc's own rule bars size selection.
- Explicit "Pass" rows rest on replay (`proved=false`); the bad read was caught only when executed. Explicit K is weaker-guaranteed than safe Rust, so 4.78× is not a same-guarantee comparison.

**Risks**
- The ceiling failure measures a missing instruction (`uaddlp`), not schedule, helper or fact costs.
- Workarounds (`lsr #0`, mov-then-and, add-as-or) suggest unlisted missing facilities.
- Author's binary stamp differs from the frozen commit; five builds per order; one host; `helper.lsrk` untimed; Rust flags and three schedules' rows absent here.

**Next move**

Narrow the proposal to one shared instruction-semantics table giving *static* memory and effect proofs for explicit leaves, vectors included. First tests: admit the compiler's own portable output, then the `uaddlp`/`uadalp` schedule, targeting 22 ns and a tuned safe-Rust arm. K then beats Rust with intrinsics speed, certified bounds and no panic path, where Rust needs `unsafe`, plus shape proven once per frame instead of per row.
