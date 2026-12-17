# LLP 0047.010, Laser K from first principles — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/conclusion101.txt, SHA-256 5818fc17163961f5faedf0f9c52e946c507e90cd0056f609047fb2249e452998

**No material objection** to the bounded, non-production recommendation or to the fourth-trial dispositions (dense kept for experiments, skip withdrawn, Rust in production). This is not ratification, and three revisions are essential before the step 1 freeze.

**Numbers**
- I found no arithmetic errors. Table and repeat ranges, floors, 749 − 33 − 4 = 712 and 2 + 2 + 1 = 5 days all reproduce from the logs.
- 0047.010's 30.7–35.0% for skip K versus tuned Rust is first-run only; the repeat reaches 35.7%.
- The identical-call control excludes 1 in two prepared cells ([0.9952, 0.9978] and [0.9967, 0.9985]). That is inside the 1% floor but comparable to the skip effect.
- Skip used 99.6% of the credit budget; say so beside "admitted".

**Essential revisions**
1. **Reconcile prepared and integrated ratios.** With identical non-solver work, the old and matched pairs imply the dense solver is 24–43% of the full call, while the tuned pairs imply 14–16%. At 25%, the prepared gap predicts at least +6% integrated, not +3.5–4.2%. Either warm batch-12 replay flatters tuned Rust's data-dependent skips, or K's integrated gains include non-solver effects. A batch-2 prepared control would separate them.
2. **Complete the permission transitions.** Define a debit when permission is already held, and an exit holding permission. One bit cannot see a second debit, which is the "spending another row" case.
3. **Fix the budget and the late-load expectation.** The five days exclude the third-author oracle and the paper counterexample. Pre-register the late-load listing's expected classification; its observed failures (x13 window, sites 55, 57, 130, 135) may not be the step 1 obligation.

**Rust comparisons**
- "Original" is a hooked rebuild returning only the final result. No shipping measurement exists, so the −21–22% is context only.
- The binding control is specialized Rust at +12.2–14.7%, measured on tuning-set apps, one host, with unequal effort.

**How K could win with the same guarantees**
- **Boundary:** the solver is a minority of the call, so the win is there. Let the reader consume the wide columns under the checked loan, drop the RegSet conversion and reuse scratch across functions (982 and 765 allocations remain).
- **Solver:** hoist pass one and suppress unchanged stores.
- **Constraints:** keep exact pass prefixes, partial outputs and credit pricing of the actual body, and give Rust each of the same moves.
