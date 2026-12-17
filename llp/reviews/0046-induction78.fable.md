# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/induction78.txt, SHA-256 2e9943435e3101e2720294abcdabc1c863f9c7b03a1730ca8ac6f52df5eeb26f

**Verdict:** the direction is sound for the pass and row loops, but it does not yet reach the handler loop, and the Rust number cannot be attached to this adapter.

**Rust comparison**
- The 2.2–2.4% belongs to the construction-facts build. This adapter adds three per-call traversals (`validate_rows`, `validate_edges`, `scan`), so the figure does not transfer.
- "Equally specialized" is undefined. Does the Rust revalidate per call, verify or zero scratch, cap passes, or index unchecked? Rust proves no time bound, so the guarantees differ.
- A gap this small needs a prefix/pass split, variance and alignment control before it means anything.

**Faster K route (hypothesis, unmeasured)**
- The solver body appears to carry no proof-only instructions; confirm by word diff against `solver.lsrm`. If so, K's cost is all prefix.
- Seal the graph and edges once at construction, so the row and edge validation is paid per graph, not per call.
- Replace `scan` with a clean-scratch token plus a stored uses seed. The seed must be exact, because the returned pass count is observable.
- Per call this leaves O(1): the limit check and the budget product. The checks are the same; only who pays changes.

**Rule gaps**
- **Handler limit:** `w14` is loaded per row, so it is not a stable limit, and its evenness and range live in memory. This needs a sealed-view load fact from the Indices RFC, plus immutability and non-aliasing of graph/edges against the written `incoming`/`after`.
- **Child entrance:** the handler is not entered immediately after `sub x9`. Generalize to one release token per parent debit, consumed at child init.
- **Nesting:** the solver nests pass → row → handler, so the rule must compose over two levels.
- **Proof reuse:** keep `Visit` untouched. Apply the existing theorem per child activation and add one composition lemma, rather than changing `okAt`'s potential check.

**Resource guarantees vs functional evidence**
- **Resource:** the checker theorem over unchanged words, plus entry-only widened arithmetic and no runtime fuel counter.
- **Bound:** limit × rows × edges/2 is loose. The partition that `validate_rows` already checks gives limit × (rows + edges/2).
- **Refusals:** an enforced refusal changes which inputs are accepted, so it is functional behaviour. The RFC should say whether the bound is reported or enforced.
- **Functional:** replay against the portable and guarded builds, comparing pass count, `0`, `-1` and mutation refusals. None of it is speed evidence.
