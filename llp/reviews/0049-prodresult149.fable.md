# LLP 0049.017, Composing checked operations — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/prodresult149.txt, SHA-256 802b0fb443b24d0aa45101397172cc90093d269052a4babb27a7c89883aa9c91

**No blocker to the read-only Keeps.** The 341 and 4,096 cells, ns figures and intervals match the rows. Encodings, cycle lengths and blocks match the listings. 17 and 32,768 rows weren't supplied.

**KEEP** products, u32 prefixes, capture and Rust in production, after two fixes:
- Scope `maxRecDepth` and `maxHeartbeats` in `Packet.lean.in` with `in`; file-wide they reach the "verbatim" consumer.
- `Checks.lean.in` runs for one of four workers, and replay prints one refusal. Itemize the rest.

**REVISE the Withdraw.** [inferred] At 4,096 one iteration costs 0.70, 1.40 and 1.64 ns for four-carried, ordinary K and carry-16. That 1:2:2.35 matches recurrences of one `umlal`, two (`umlal` then `umlal2` into one register), and `umlal` plus two `add`s. Those trees lost, not register carrying; both tuned controls carry accumulators.

**REVISE the independent decision.** 16 clears all four gates by point estimate; only its 341 /K upper bounds (.775, .806) cross .769. 32 fails 341. "Most of the time outside the full-block loop" is unsupported at 341: 16 takes 11.8× the time for 12.0× the words, ordinary K 15.7×.

**Rust.** Matched Rust compiles to ordinary K's loop: one LLVM artifact, not two baselines. `sable_tuned` reads correct but carries eight accumulators. No Rust control has K's schedule, so language and schedule costs stay confounded.

**Arm64.** `coral_score`'s listing shows no vector product, so "same-schedule" cannot be checked; 32 beating it (.970) suggests otherwise. Each K candidate contains LLVM's vectorized residual loop: dead for 16, a non-block path for 32's 16–31 leftovers.

**Next.** Root-carried 16: `umull`/`umlal` into fresh v2–v5, reduce, then one `add` into carried v0/v1. Same instructions, `Four` interface, client, templates and fuel. Keep if it clears both gates at both sizes; otherwise withdraw the class.
