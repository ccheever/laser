# LLP 0047.010, Laser K from first principles — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/principlesrev101.txt, SHA-256 b226ac731393a7076ca8d6af85ea1ea4323778e83d6e85420202d06a86ae0a13

**Verdict:** run both tests after one correction; I see no other material blocker.

**Comparison**
- The only like-for-like result is dense K against matched Rust: 3.2–4.3% saved. K loads `inc[a]` and `inc[b]` unchecked on the writer's invariant, while safe Rust bounds-checks them. Part of that saving may come from a larger trusted boundary.
- The 32–34% deficit to tuned Rust is algorithmic. The skip listing borrows Rust's idea, so a win shows expressibility, not independent authorship.
- The table has no shipping row. Specialized Rust leads K by 13–15%, and tuned Rust on the same writer itself trails specialized by about 10% (1.14/1.04). A K solve that matches tuned Rust inherits that gap, so it sits at the boundary.

**Checker and speed**
Nothing shows the checker limits speed. If the frozen checker admits the skip listing unedited, checker design has no bearing on the measured gap, and the tests earn their cost in diagnostics and trust only. Record that admission first. A refusal would be the first contrary evidence: the listing moves the `defs`/`uses` loads below a four-edge join.

**Discrimination and stops**
- Step 1 is finite-state: one permission bit per program point. Any sound dataflow decides it exactly, so four hand-picked cases will likely tie, and the tie-break already favours the cheap change.
- Stops are one-sided. A checker that refuses everything survives as "unsupported".
- Independence is undefined if the challenger reads compiler-decoded edges.

**Single correction**
Replace the hand-picked cases with every single-edge retarget and block permutation of the linked words. Score both directions: a false accept stops the candidate, and a false refusal of a legal reorder fails it. Take expected answers from a product-automaton oracle written by someone building neither prototype, and have the challenger decode edges from the words.

**How K could beat Rust**
- Carry dirtiness in control flow with separate clean-scan and propagate loops. The listing pays two `umov`s and a pass test per row.
- Have the writer emit run lengths as a checked fact, so a clean run skips in one step. Rust can use it too; K gains only by skipping revalidation.
- Propagate on incoming change; converge on after change.
- Remove conversion and the entry zero scan with a fresh-scratch fact.
