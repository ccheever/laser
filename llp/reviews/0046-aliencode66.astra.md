# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/aliencode66.txt, SHA-256 e0f2866239c3aacfe9e5cc52eab96807e7242d6da6a1c7bb589d264762d45030

**High — `guarded()` ignores the access displacement.** A well-typed graph can receive false conditional evidence. Bind `x0 = base(v)`, `w1 = len(v,2)` for a two-element `u64` slice, and `w2` to a scalar index of zero.

```asm
lsr w2, w2, #0
cmp w2, w1
b.hs done
add x3, x0, x2, lsl #4
ldp x4, x5, [x3, #8]
```

The rule accepts scale 16 and width 16. The access covers bytes `[8,24)` of a 16-byte view. Changing the displacement to `#-8` crosses the lower boundary. Replay catches both on execution, but the static report remains unsound. Require a nonnegative displacement and `offset + size <= group_bytes`, or derive tighter two-sided bounds. Add both mutations, including zero-visit cases.

**High — Grouped write scope is ambiguous.** Bind `x0 = at(v,hi)`, `x1 = groups(a,hi,1)` and `x2 = groups(b,hi,1)`. With `a=0`, `b=hi=2`, a nonzero `x1` permits `str x3,[x0,#-8]!` on a `u64` edit. The first candidate certifies `[a,hi)` while `[b,hi)` is empty. Replay accepts the wider interval. The reported inequality is true, but the graph cannot establish which interval governs the edit. Likewise, `guarded()` admits whole-view indexed stores. Require an unambiguous write domain or leave grouped-write compliance open.

**Medium — Evidence reporting overstates coverage.** Guarded producer offsets omit the reaching zero-extension definition. Replay checks concrete access assertions, not every inferred edge relation. `--strict` also succeeds with open spans. Distinguish these outcomes explicitly.

**Rust comparison.** Identical assembly with different callers cannot isolate boundary cost. Compare matched fused safe Rust and K separately against shipping Rust, preserving partitions, checks, ownership and failure behavior. Investigate keeping accumulators live across fused rows and amortizing validated entry work. Charge validation and memory costs in both section and integrated measurements. No performance conclusion follows from instruction visits.
