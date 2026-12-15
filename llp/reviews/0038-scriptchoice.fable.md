# LLP 0038, Ordered script selection — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Scripts.Cts1nv/panel/scriptchoice.txt, SHA-256 79974cd28a7ed2cb59448aac8e7116095e34a0b5cdeb7246e04c1a32980e35a8

**Recommendation: revise.** Keep the port experimental behind shipping Rust, but do not land the LLP 0038 text as written. Reading alone (nothing run), I found no parity bug, but the timing evidence shows losses and the Rust bar is set wrong.

**Correctness**
- **Script order:** intersection compacts `active` in the earlier list's order, and `first` is captured before the step.
- **Inherited scripts:** ASCII closers inherit without committing. Script=Inherited marks such as U+0951 go multi with no commit bit. ID 177 is refused.
- **Bounds:** `used ≤ 233` before projection, so `offset + 23 ≤ 256`. `ends ≤ i`, so output never overtakes input. `SCR_BAD` (129) exceeds any `count`, so refusal trips the caller's assert.
- **Checkpoints:** one `due()` plus `due_chunk(n-1)` reproduces per-cell charging only if `uninterrupted()` returns steps-before-wrap. Its source is not in the text.
- **Malformed rows:** the range check admits non-specific IDs and duplicate list entries, as "not provenance" concedes. `id()` guards only with `debug_assert!`.

**Ergonomics, ownership, refusal**
- **Syntax:** the K reads well and needs no syntax change. The packed word, with `rows` doubling as output, carries the complexity.
- **Ownership:** it is sound. Both borrows end inside `scan`, and the job stays at 1488 bytes against prior.
- **Refusal:** it is a panic reached through an implicit sentinel relation. `project` also panics on a 24-entry list, which only a test pins.

**The Rust comparison**
- **Kernel:** K ties aligned and forced within noise, so the kernel is at parity and its checks are cheap.
- **Fused:** the 25–79% section gap to fused measures the packed ABI, not K.
- **Handicap:** fused copies K's closer policy. On late section it is about 40% slower than ship (1.749/1.252).
- **Bar:** use the per-input better of ship and a fused arm free to close inline.
- **Fused's evidence:** its ABI tests still call K, and the text does not say it passed the scalar sweep.
- **Against prior:** there is no resolved win. K is slower on late (+93% section, +40% public) and brackets (+37%).
- **Noise:** the duplicate column swings up to ±40%, so most cells are unresolved.
- **Allocations:** the saving is real, but fused gets it too.

**How K could win**
K cannot out-algorithm a fused loop. It can make cost scale with transitions while keeping certified `no_alloc`/`no_trap` and fuel, which fused has only through panics.
1. **Repeat rows:** skip any row equal to the previous non-zero row, ignoring the commit bit. This is idempotent for every `n`. Intern repeated lists Rust-side so dense-extension windows stop ending on pool exhaustion.
2. **Deferred inherit:** add a row that names the opener and let K resolve it against the ends already emitted. Rust then breaks only when pops need charges. Late currently makes 384 one-cell windows, each zeroing 768 bytes.
3. **Zero-init:** drop it for `rows` and `pool`, since every passed element is written.

**Smallest corrections and tests**
- Add `const _: () = assert!(SCR_BAD > SCR_WINDOW)` and test refusal by name before the range asserts.
- Hoist `due_chunk` out of `assert!`, and make `id()`'s guard an `assert!`.
- Assert per-seed poll counts against ship in the pause test. It now checks only the result and `< 20`, and the 672-case claim is not in the reviewed tests.
- Add raw tests for offset 233 with 23 entries in a 256-byte pool, offset 255, a duplicate list, and a `should_panic` through `scan`.
- Extend the closure test to multi-row calls with nonzero offsets and commit bits.
- Run the scalar sweep and all 256 balances on fused.
- Derive `SCR_LIMIT` at build time.
