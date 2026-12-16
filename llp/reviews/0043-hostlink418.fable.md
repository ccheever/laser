# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostlink418.txt, SHA-256 1a817a7cbbad8c945f3ec197adbd9b36c4c10197b64ce760f601d9b49385430f

**Verdict:** a scratch-only prototype is justified, because only it can produce the graph-form real-engine trace. Demand is still one reproducer.

- **.000:** Routing still rests on `has_host`'s line scan. Decide from parsed rows, and show every non-host route refuses.
- **.001:** `elaborate_module` takes no width, and `resolve`'s shadow, unused and effect checks run only from source. Mutation-test each on the graph route, serial and parallel (≥8 modules).
- **.002:** Relocation shifts line numbers. Compare symbol-normalized sections and pre-declare any line-bearing trap data.
- **.003:** Stripping `@export_abi` forks the bodies, so sharing saves only three records. With `u32::MAX` budgets the real engine probably never pends, so per-poll numbers are script-only.

**Rust comparisons:** the opaque no-LTO control is a handicap, not parity; judge against inlined shipping Rust. The K adapter's per-poll `assert_eq!` skews timings.

**K faster, guarantees intact:**
- Scalarize the 48-byte state across the loop.
- Drop the dominated `action!=TYPESET_POLL` recheck.
- Emit empty stack maps when only scalars cross a `may_gc` call.

**Decisive follow-up:** unchanged-sibling graph build on the real engine, with identical trace, counted pendings, and per-line time against inlined shipping Rust.
