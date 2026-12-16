# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/families323.txt, SHA-256 fc5467c1aae58ed359944abda207e568e98432a0a67ad5fece29c6e9288a4d16

Not a ratification.

**Pick:** widen 0034.010.001's field store before any loan. Both request-70 inputs appear to fail its simple-index/simple-operand gate, not aliasing.

```text
rows[c.slot].next=c.slot+1
flexes[start.item].target=gd_track_max(a: flexes[start.item].target, b: c.max_content)
clear(edit n: c.total)
```

**Designs**
- **Direct store (best):** call-free index path once, RHS once, then one bounds check and the field write, nothing between. Reject an RHS passing the root as `edit`.
- **Field argument:** lock the whole root exclusively for the call, as 39 does; lower to a field pointer, not copy-in/copy-out.
- **Lexical loan or update operation:** defer; `items.push` before `tail.next` in groups.lsrk shows the freeze rule needed.

**Traps and proofs:** one trap at the statement, before any write. This reorders bounds-versus-RHS traps against the `var old` form; pin it. Keep `at`/`set` as reference semantics; sugared and hand-written forms must give identical IR hashes and Lean verdicts.

**Rust challenge:** `get_mut` pays `RefCell`, `Rc::get_mut`, a reserve loop and counters, and writes a column, not a row. Benchmark plain `Vec<Row>` field assignment separately. Rust also accepts the stale whole-record overwrite.

**K faster:** field-width stores instead of 12/96-byte traffic; one bounds check across same-index stores with no length change between; no `_ca_` copy without `requires`.

**Falsifiers**
- Equal `a` and `b` keep both fields.
- Out-of-range index with a trapping RHS: defined trap, row unchanged.
- `bump(edit n: c.total, by: c.total)` is rejected.
- A failing callee leaves `c.total` as it would a local.
- The stale whole-record control still loses a write.
- Conditional candidates are not rewritten.

**Defer:** `edit n: rows[i].total`, `+=`, owned fields, 69 and borrow.lsrk, generic records.
