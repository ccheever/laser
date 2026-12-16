# LLP 0045, Ibex3 in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/portlang01.txt, SHA-256 ea7e90be6758a877053cde985a7e2d73bd4ebabccf221294c613c2b86d7a33cb

## Laser K panel review: LLP 0045.000 and its four RFCs (advisory, not ratification)

**Research LLP 0045.000: sound, with a counting gap.** The three lessons match the code shown. The corpus counts are lexical and ignore each RFC's restrictions (bare names, no calls or arithmetic), so recount under the exact grammars. Laser's own demand is only 11/16/1/1 lines. I agree none of this closes the speed gap.

**Membership (.000): revise.**
- **Evaluation order:** effect-free operands make it unobservable.
- **Blocker:** `has_reads` treats any `name (` as a read and `expr` renders it as a call. So `in (` probably enters the guard-splitting path, the displaced-proof hazard from lesson 1. Formatter spacing cannot fix a token-level check.
- **Fix:** rewrite to the parenthesized `or` chain before `value`/`guarded_terms`. Require Beam and IR hash identical to the handwritten form, including a 16-way list beside an indexed read when `remaining` runs out.
- **Duplicates:** reject duplicate literals instead of calling them harmless.

**Intervals (.001): revise, same fix.**
- **Evaluation order:** reversing the first comparison is unobservable.
- **Blocker:** where the desugar happens decides whether the interval is one guard term or two slots. Desugar before analysis, parenthesized.
- **Check:** reject literal-empty intervals, as Rust does for empty range patterns.

**Window (.002): weakest; restrict or withdraw.**
- **Evaluation order:** this is the only RFC with a new observable order, since it uses call syntax without call sequencing.
- **Simplicity:** two positional same-typed arguments invite start/count swaps where K otherwise uses labels, all to save about five characters.
- **Fix:** allow only bare names and unsigned literals, so nothing can trap or take effect between the two checks. Recount the 4,968 lines under that rule and withdraw if few survive.

**Byte rows (.003): strongest.**
- **Evaluation order:** none; it is purely lexical.
- **Conditions:** comment stripping must be string-aware (`b"//"`), and the IR hash must equal the one-line form.
- **Gap:** row width is unchecked, so a dropped byte silently shifts every later entry. Consider requiring equal decoded width per row, and measure how many tables that rejects.

**Rust comparison.** Rust wins every matched row (1.04–1.46×); the 0.54 rows are non-equivalent and rightly discarded. Challenges:
- **Baseline:** confirm the control is safe Rust at the shipping profile, and that K's emitted C gets equal optimization, including inlining `decode_inst` across the boundary.
- **Guarantees:** K appears to trap on overflow (`-%` exists) while release Rust wraps. If so, rerun Rust with `overflow-checks` on.
- **Metrics:** report executed checks and instructions per decoded instruction, not only µs.
- **Memory:** K peaks at 80,840 bytes against Rust's 61,440 in collection.

**Beating Rust with checks kept and no new syntax:**
1. **Table invariants:** verify them at translation time (for example, every REL16 entry has n≥3). Shape-dependent reads then need no runtime check, which Rust cannot do without `unsafe`.
2. **Proof-discharged checks:** `n<=code.len-start` already dominates `tail`/`take`, and with item 1, `at<n` covers `bytes[at]`. Emit these unchecked with a Lean certificate instead of relying on the optimizer.
3. **Caller rows:** decode directly into caller storage, skipping the twelve-field zero-init and the 40-byte return, and shrink the row.
