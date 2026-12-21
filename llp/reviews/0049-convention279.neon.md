# LLP 0049.017.014, Machine control across Laser languages — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-20
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/convention279.txt, SHA-256 f082cf64af920f64abd88da35de5ed58cbf0c06a9bcabb59a0ffe244c4ddb9b3

**Blockers & Missing Controls**
1. **IP0/IP1 (`x16`/`x17`) hazard:** `registers.rs` allows `w16..w17`/`x16..x17` (and tests `w16 -> w16`). Under AAPCS64, linker veneers may clobber `x16`/`x17` on branches; either forbid `16..=17` or emit an explicit no-veneer link obligation.
2. **Dropped layout-choice reporting:** In `prove_asm/entry/inspect.rs`, `if let Some(registers) = plan.registers()` overwrites `placed`, silently discarding `layout_choices` if a private-register plan uses choices without placements.
3. **Guard symmetry:** `report()` blocks `--proof-input` on private registers, relying indirectly on `Plan::obligations` to block `--refine-bits`. Checking `proof || bits.is_some()` directly (matching placements) is safer.

**Dataflow & Public Selection**
- `Body::parse_in` rejects `registers`, preventing accidental public selection via `build --machine-entry` or `link/graph.rs`.
- `UMADDL` decoding (`0xffe08000 == 0x9ba00000`) and `upper()` dirty-bit handling (checking `acc` while ignoring W-width multiplicands) are sound. `Op::Ret` properly rejects dirty upper bits on `u64` returns while permitting them on `u32` returns.

**More General Solution**
Replace `Option<Convention>` with a unified `CallingConvention` enum (`Public` vs `Private`) constructed once in `Plan::variant`. `Slots` and `Op::Ret` then execute one uniform path instead of ad-hoc `Option` branches.

**Concrete Tests**
- `umaddl` with `xzr` accumulator (`umull` alias) and `d == acc` aliasing a dirty factor.
- Zero-input private convention (`registers -> x0`) and private convention with layout choices.
- End-to-end linked test against the K reference with `pin == 0`, 64-bit `umaddl` index overflow, and garbage in upper 32 bits of all `w*` inputs.

**Challenging Rust**
Shipping Rust (`-O2`) inlines small slice readers like `read_word`, achieving arbitrary register allocation without a custom ABI. To beat optimized Rust with identical guarantees, K must use its proof layer to elide redundant bounds and incarnation checks across hot loops and prove alignment/non-aliasing facts that LLVM cannot infer.
