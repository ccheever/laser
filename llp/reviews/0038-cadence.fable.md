# LLP 0038, Scheduling the itemizer — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed scheduling repair, sources, tests and first paired run. The research records the follow-up.
**Input:** Laser-Schedule.WYPzFc/panel/cadence.txt, SHA-256 cdd5fdd9a7ef28fa184763718b4717c1706c01d19f1a572c57e0ccaeb6e565d9

**Verdict: keep as an experiment, revise the draft, do not adopt.** Rust keeps shipping. This is a read-only review; nothing was run.

**Scheduling and correctness**
- The repair is supported: 0 of 49,632 calls are mis-timed, and K's per-job counts now equal ship where prior differed (mixed, marks, indic). I found no defect by reading.
- The schedule lives in Rust glue (`pay`, `Rows::next`). K only returns charges, so its certificates do not cover the property claimed.
- The poll trace uses one default style. The 256-balance test forges `j.phase = ITEM_EDGES`, bypassing `finish_answer`.

**Ownership**
- Stale indices are safe only through revalidation on every call.
- Input stability is enforced by Rust borrows, not K.
- `before_fault`'s result is discarded and K trusts `a==1`.
- Two `#[should_panic]` tests accept any panic.

**Ergonomics and syntax**
- A 23-field cursor record, positional `a, b, c` and included phase constants replace one async loop.
- `as_u64(0)` in the itemizer versus bare `0` in replies is inconsistent.
- Guards like `i>=rows.len` after `count>rows.len` suggest 913/913 was partly bought by hand.

**Rust comparison**
- `inline` charges per cell and binary-searches splits. K's wins over it (overflow about −45%, early −22%) likely come from Rust-side `pack`/`pay` batching, so neither control isolates the language.

**Performance**
- No parity: K is slower than ship on label (+8–10%), short (+25–68%) and brackets (+15–29%); accent and editor are open.
- Brackets K ≈ inline, so that cost sits in the shared reply path, not the scheduler.
- The repair costs roughly 2–6% versus prior on brackets, cjk, emoji, rtl and editor, mostly with intervals above zero on both links, yet reported "open".
- The future is 1,440 B versus 1,240 for ship.

**Faster K, same guarantees**

Forced checks cost only 3–8%, so the gaps are call structure, not checks. None of these changes the charge sequence:
- Merge BEGIN/SCRIPTS/EDGES into one checked open.
- Use per-event entry points with a single phase compare.
- Add a whole-span single-reply path that skips descriptors and scratch zeroing.
- Let the checker carry loop ranges so manual guards disappear.

**Missing decisive tests**
- Production `collect` versus shipping `itemize_steps` on generated multi-style, split and level flows, all 256 balances, comparing each request's poll.
- A K/Rust scan × K/Rust replies factorial, plus a Rust port of the windowed state machine.
- Warm-loop job timings (jobs are fresh processes of 4–24 iterations) and more than two link layouts for sub-5% effects.
- Maximum work per poll, not only poll counts.
- Why prose and rtl scheduled share the K median 6446.64.
