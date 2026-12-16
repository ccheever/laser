# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/fielduse46.txt, SHA-256 7596098daee281169deb1c5f09889eb7ac4bbbda1845adb5068e05cde50df41c

**Advisory only, from the packet alone:** fix the experiment before advancing the field-membership RFC.

**Context problems**
- The evidence doesn't line up. The consumer uses `r.op in (...)`, which the shown expander rejects, and imports only `decode_inst`, yet the build JSON says ok.
- `lean_approved` is 37 of 72 with 35 checks emitted, unexplained. "Same guarantees" needs the loop's residual checks listed.
- `test_use` only uses wire byte `0x81`, absent from the list. The wire→op mapping isn't shown, and the seven ops aren't individually covered.
- The hard-coded opcode list duplicates the spec. Shipping verification relies on distinctness, so a stale list is a soundness bug.
- If `width` can be 0, the fuel loop returns status 0 with `pc<code.len`. `pc:u32` against `code.len` is unguarded.

**RFC**
- It reverses 0045.000.000 ("bare name", "no repeated field load", Keep: bind a local) from under a research number. Make it a revision there, and say whether `lo<r.x<hi` follows.
- Expansion is pre-type tokens, so it can't tell a plain local field from a checked read. The "decline if a checked read duplicates" test is unenforceable at that stage.
- The existing `row.i` and `a.i` rejection tests must flip.
- The motivation is one site costing one `let`. Alternative: `decode_inst` returns a spec-derived `ic` flag, removing both the list and the need.
- Split out the private-record diagnostic fix.

**Comparisons**
- The shipping check runs over already-decoded rows. If the initializer needs rows anyway, K's pass is an extra decode, so measure marginal cost in situ.
- A merged temporary copy hides the cross-module call and record return. Measure the two-module artifact.
- Equivalent Rust should be a fused loop with `match` on op, a last-byte read and the same error precedence.

**Beating Rust**
- Add `ensures status==0 ==> 1<=width and pc+width<=code.len` to `decode_inst`. That proves `code[pc-1]` and termination, and drops counter `i`.
- Use a 4×u64 bitmap in registers with a sticky `dup |= bit`, avoiding the 256-byte clear and the branch.
- Fuse into the row-writing pass: one pass against Rust's two plus the `Vec` and spec walk.
