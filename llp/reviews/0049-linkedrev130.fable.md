# LLP 0049.012.009, Linked iterations — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/linkedrev130.txt, SHA-256 79a2614fd0342a4a048b42084f48aefea6934efd3401b6f7dd76d4db9cfbb789

**Independent review, 0049.012.009 revision** (packet only, nothing run, no ratification)

**Counterexample.** In `_partial_value_tally`, replace `0x1b4`/`0x1b8` with `cmp w10,#0x800,lsl #12; b.eq 0x1e8`. Packets and size are unchanged; tests through 129 rows pass. At 8,388,608 words it discards every partial and returns status zero. The branch is untaken at every triangle vertex. Vertex evaluation proves only convex sets: `eq`-never and `ne`-always need strict separation, and each 32-bit value needs a no-wrap range obligation.

**Coverage.** `uxtw`→`sxtw` at `0x1f8` survives unless the tail runs under symbolic prior progress. Model `none` conflates malformed with exhausted fuel; status four must not. Both operations are symmetric in a row's words, hiding a permuted token map.

**Proof versus trust.** Kernel-reduced `check = true` certifies evaluation, not meaning; the trusted checker moved into Lean. Gate on the axiom list, refusing `ofReduceBool`; printing is not gating. Entry-only checking leaves my earlier bypass open.

**Stronger implementation.** Add step semantics for the dozen integer instructions beside `applyBlock machine`. Prove each abstract transfer sound once: `check ws = true` implies execution returns the fold, reads stay inside the slice and a rank decreases. Explore from entry, refusing exits from the word list, instead of inferring symbol gaps.

**Author control.** One distinct row per partial folds schedule conformance into correctness. Emit separate fold and schedule verdicts. Clang still chooses everything except width.

**Rust.** Every matched ratio exceeds one. Grouped Rust functions are two to four words shorter. The one sub-one figure is exploratory and touches one. Requiring identical code means reruns measure checking cost, not speed. The emitter never calls tally.

**Faster.** A semantic check makes the `x0` packet shape and word budget unnecessary: admit `ldp [x9,#off]`, one counted back edge from `schedule_guard`, vector-lane partials reduced once per group, and a counted straight-line tail. Give Rust the same.
