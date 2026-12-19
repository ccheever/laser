# LLP 0043.043.000, Returning one borrowed window — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewdesign190.txt, SHA-256 b9dd5facdc27079f74b2a444851016cb2e2b16cd353e9c0361c86793a1840b12

**Disposition: proceed, in two separate landings, each with its own stop gate.** Declared `from` plus a forward check is the right shape. The signature is the summary, so checking stays modular (recursion included) and Neon's may-set fixpoint is unnecessary.

## What would invalidate it

1. **Single assignment is a source property, but the check runs on typed IR.** If any slice-typed local has more than one definition site (an `if`/`match` expression temp, an out-argument), forward definite derivation is unsound. Count definitions per slice local and reject ≠1; don't rely on LSR1013 alone.
2. **`loan_ends::schedule` cannot see callees.** It takes only `locals` and `body`, and `first_binding`, `derived` and the backward walk match only `Let`/`SliceTail`/`SliceTake`. The projection index must be carried on `IrStmt::Call`, or a parent can be released early.
3. **Root selection.** The `with` lowering picks `root_id` by positional `i`, and only when the actual is `PureExpr::Local`. Reordered labels or a non-local actual lock the wrong root or none.
4. **A length fact outliving its proof.** If callers drop checks from `ensures` when the callee was unverified, or altered on a warm rebuild, the forced arm is unsound.
5. **Beam rejection breaking existing providers.** Census the corpus first. This also contradicts 0043.043.000's "Do not change Beam guidance", so land it separately as a soundness fix.
6. **Inspection and joined output.** 0043.043.000 required the same evidence there; the revision omits it.

## Tests

- `let v = if c: data else: other; return v` is rejected at IR level.
- The same root in two arguments, and a mutable `m` passed as `data` then `m[0] = 1` while `r` is live, both give LSR1003.
- `r = window(a.tail(4), 0); w = r.tail(1); use(r); a[0] = 0; read(w)` gives LSR1003 under both `let` and `with`.
- A failing `try` call leaks no lock and leaves no visible prefix.
- `offset = 0xFFFF_FFFE`; `take(1)` under `ensures == 2`; a stale certificate after a callee edit.
- A discarded result releases immediately.

## Rust comparison

Keep it, as a value oracle only.

- `&data[o..][..2]` carries no length. The fair peer is `-> &[u8; 2]` via `first_chunk`, which removes downstream checks with no contract.
- Rust inlines, so compare emitted checks and instructions at equal optimisation, not just outputs.
- NLL accepts programs that lexical `with` rejects, so Rust cannot arbitrate loan tests.
- Panic and `requires` differ at invalid offsets.

## Speed, guarantees intact

- Inline after law checking, so codegen equals direct expansion.
- Fuse `tail` and `take` into one widened compare: `u64(offset) + 2 <= len`.
- With a constant `result.len`, pass the pointer only and never materialise the length.
- Prove `ensures` once per callee, keyed by body hash.
- Use a single forward pass with no fixpoint.

## Scope

Private, same-module, one `in Slice[T]` formal, identical element type, read-only result. Gate the K surface on Ibex3 beating the named-local baseline (the earlier nine-obligation saving) at both sites. If it does not, ship only the Beam origin check.
