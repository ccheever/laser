# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/families323.txt, SHA-256 fc5467c1aae58ed359944abda207e568e98432a0a67ad5fece29c6e9288a4d16

**Highest-impact work:** Generalize non-escaping place updates to cover (1) indexed-field assignment (`rows[c.slot].next = expr`, fixing `70-field-value.lsrk`, `70-indexed-field.lsrk`, and `groups.lsrk` writebacks) and (2) editable field arguments (`clear(edit n: c.total)`, fixing `71-edit-field.lsrk`). No new keywords.

**Design comparison:**
- *Copy-modify-writeback* (`LLP 0034.010.001`): trivial Pilot/Lean parity and atomic on trap, but copies whole records (96B) if optimization misses.
- *Scoped `MutPtr` place-pass*: single bounds check and field-width store or `&base->field` C11 `MutPtr`, matching existing codegen.
- *Edit helpers*: verbose; weak ergonomics.
*Direction:* Use copy-back as reference semantics, lowered to in-place `MutPtr` when non-trapping.

**Semantics:**
- *Eval order:* Evaluate `idx` once, bounds-check container, evaluate `rhs`/args before writing; reject container-mutating `idx`/`rhs`.
- *Aliasing:* Keep Law 1 (`LSR1003`) root-level exclusivity first; defer disjoint-field splitting.
- *Traps:* Bounds and `requires:` traps precede mutation. Fallible callees on `edit` fields use copy-back so traps never leave partial writes.
- *Proof identity:* Lean models atomic `set(idx, with_field(at(idx), v))` with no reference types; in-place lowering is a pure refinement.

**Challenging Rust & K speed:** `blocks.rs` is not zero-cost—it pays `RefCell` borrow flags, `Rc` refcounts, `Option` unwraps, and CoW `Leaf` clones. K can beat Rust while preserving guarantees via static Law 1 exclusivity (no `RefCell`), single bounds-check + field-width `MutPtr` stores, and contract-proved bounds elision.

**Defer:** Escaping `&` borrows, `Window<'a>` lifetimes, generic records, and mechanical conditional-writeback rewrites.

**Falsifying controls:** `70-field-value.lsrk`, `70-indexed-field.lsrk`, `71-edit-field.lsrk` pass; `39-edit-and-read.lsrk` fails `LSR1003`; `69-element-reference.lsrk` and `borrow.lsrk` stay rejected; equal-index `buckets[a].by_id`/`buckets[b].by_value` preserves both fields; trapping callee leaves field unchanged; native asm shows one bounds check + field-width store on 96B records.
