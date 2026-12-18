# LLP 0049.019.003, Inspect whole procedures — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/wholefinal155.txt, SHA-256 622be8d9957c1d474cee6a45425c97acce34f76a1a61221e0e080585ae0f5e1b

**Revise, retain as developmental inspection.** The 263-word reproduction, exhaustive linked mutations and unchanged selection boundary justify keeping the experiment.

One concrete fixed-point defect remains. Insert before `hit`’s ADR:

```asm
cmp w2, #16
b.lo Ldispatch
nop
Ldispatch:
```

The taken edge reaches ADR first with `[8,15]`. Fallthrough subsequently widens that interval to `[8,1048576]`. ADD consequently produces two `Table` facts with identical definitions but different ranges. `Val::join` collapses them to `Unset`, so BR rejects a valid, unchanged dispatch. Merge compatible tables by interval hull, recompute CLZ bounds, and regression-test both predecessor orders.

Target equality also means equality with the **abstract** destination set. Insert `mov w2, #8` before the initial capacity comparison. Nonzero immediates become `Data`, so inspection can retain all 18 targets although only `Lfound` is feasible. Track constants or qualify the exactness claim.

Bounds, termination, refinement and independent schedule invention remain disclosed scope limits.

Matched NEON Rust is credible under this ABI. The 257 integrated advantage merits investigation, but 4096 integrated loses significantly even against identical Rust assembly. No general speed claim follows. Benchmark fused, inlined Rust and K callers, and compute both 12-word totals independently before combining carries. Preserve exact widened acceptance, guarded loads and deferred stores. Keep production Rust.
