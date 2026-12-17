# LLP 0047.010.003, Register placements — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/placecode105.txt, SHA-256 426b49001efb30392f5b7d11947c6e7c8a1374f40ec8fb45e0dd87142af53f86

### Independent Code Review (No Ratification)

**Operand resolution & binding**
- *Multi-word `use` misattribution*: `Places::resolve` keys `lines` by source line, not PC. In `Places::check`, every word expanded from a `use` inherits those tags; a helper's internal raw scratch access to a placed register is silently tagged as the named cell.
- *Range/implicit operands*: `operand` resolves only the first register per comma-separated token, breaking vector-range syntax (`{v.a.16b-v.b.16b}`) and leaving implicit slice-base reads in `rowaddr` untagged (failing if the base is placed).
- *Binding order*: `bind` before `place` fails; `place` + `bind` of an unused name silently passes `used`.

**Shape & physical dependencies**
- *Single-lane load clobber*: `deps` models `.single` loads as `(0, reg d)` (full write, no read). `ld1 {v.lower.d}[0], [x0]` preserves other lanes, so a prior raw/foreign value survives undetected under `lower`.
- *Vector tuple wraparound*: `(2^count - 1) * reg d` overflows bit 47 at `v31`, missing `v0` wraparound.
- *Scalar `effects` decoding*: `bits w 24 1 == 0` misclassifies `ldur` and register-offset `ldr` as base writeback (and misses `Rm` reads); `0xf1000000` (`subs xzr`/`cmp`) emits `bit 31` (`v15`!), colliding scalar `xzr` with the vector bank; `LDNP`/`STNP` are misclassified as writeback.

**Lean theorem (`RegionPlacement.lean`)**
- *Unbound ABI boundary*: Neither `valid`, `shape`, nor `follows` equates `regs p.initial` or `regs p.results` to the region's actual ABI `inputs`/`outputs`. A certificate with `p.results = []` skips all `ret` checks; forged `p.initial` entries bypass entry binding.

**Performance & beating Rust**
- *Comparison challenge*: Register renaming makes `x2→x9` or `v0/v1→v24/v25` performance-neutral on OoO Arm64, while `decide +kernel` adds proof cost. Shipping `rustc -O` (LLVM unrolling/NEON intrinsics) will tie or beat both `unfold` and `solve` as written.
- *How K can beat Rust with equal guarantees*: Use K's proof layer to hoist per-edge bounds/alignment checks (`cmp/tbnz` in `handler`) out of hot loops via verified graph invariants—eliminating branches Rust needs unless it drops to `unsafe`—and specialize cross-region register ABIs to avoid spills.
