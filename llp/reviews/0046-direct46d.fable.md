# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46d.txt, SHA-256 cb93d2475c2f3fcfa8790820d35ba3dd26e487e45ffd5bcca4967e387789c963

**Not keepable yet: two blockers.** This is a read-only review of the packet; nothing was run.

**Blockers**
1. **Binding is unevidenced.** Word equality covers the block, not that Clang put arguments in x0–x5 or takes the result from x0, which the call ABI previously guaranteed. `mix` is symmetric in (a,f) and (d,e), so swapped bindings pass differential mode. Require a control asymmetric in all six inputs.
2. **The register rejection rule is undecidable before Clang.** With six inputs, `out_ret` presumably arrives in x6. A block writing x6–x15 forces a spill or callee-saved frame, which is legal but costly. Make it a linked-bridge check: no stack or frame words.

**Keep conditions**
- **Operands:** one `+r` register variable per x0–x5, with the result reusing x0's. Clobbers are `writes` minus operands, plus `memory`. Bind after the reference call, using plain copies.
- **Template:** its alphabet excludes `%` and `$`; any future flag-setting form needs `cc`.
- **Uniqueness:** single-instruction blocks can collide with Clang's own output. Fail closed, and count every copy if the bridge inlines.

**Rust**
- **Wrong baseline:** shipping Rust inlines `swap_bytes` and `count_ones` to equivalent `rev`/`cnt` code with no call.
- **`asm!` is stronger:** it offers `pure, readonly, nostack`, which volatile plus a memory clobber forfeits.
- **Ceiling:** behind a static library, K reaches parity at best.
- **How K wins:** use what its validator proves. Fold and CSE through the total portable body in K IR, hoist one bounds check across batches, and keep the linked-word evidence Rust lacks.
