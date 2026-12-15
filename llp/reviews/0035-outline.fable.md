# LLP 0035 outlining dependency handling — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent second design review after screening and before confirmation results.
**Input:** Laser-Hot.oNVwfW/panel/outline.txt, SHA-256 7eb33061a83dca1d955418fafd12ab7a2498b7bfdc60ab40900d4b1f6aaf0e69

**Verdict:** a compiler change is not justified yet.

**Observed**
- Tail vs old clears zero only on insert (−4.40, [−7.34, −1.79]) and the four holds (−5.5 to −6.8). Burst, layouts, retained, large, grid, edges and mixed all span zero.
- Insert is one unique ID, with all 16,384 events "neither". The tail helper runs only in edges and mixed.
- Matched Rust vs shipping (unpaired µs ratios): insert +5.7%, retained +7.5%, burst −28%, dense −33%.
- K old vs matched: retained +0.31 and layouts +1.22 span zero; burst +16.1; dense +125.6.
- Noinline Rust vs matched: burst +1.5, dense +16.8. Tail K still trails matched by +14.5 and +110 there.
- The identical-binary repeat spans ±3–4%, wider than the 1% gates.

**Inferred**
- Insert behaves as a fifth hold, so the stop rule arguably applies already. The 101-round rebuild cannot produce an integrated win.
- K's burst win over shipping (−15 to −17%) belongs to Exact3, not K, because matched Rust gains more. The retained loss to shipping (+7.4 to +7.9%) is also algorithmic and blocks replacement whatever the codegen.
- Retain framing and inlining explain little of the burst and dense gaps. Per-call session checks and the per-hop bounds check with base reload, both visible in the disassembly, are untested candidates.
- Matched comparisons are biased against K by an unmeasured amount, since the Rust adapters skip session checks.

**Answers**
- **Where K wins safely:** nowhere on language merit yet. It matches matched Rust on layout-dominated work and loses on call-dominated paths.
- **Simplest approach, if later warranted:** on top of source refactor B, return private bool/u32 results packed with status instead of through an out-pointer. Clang can then shrink-wrap and tail-call, with no pattern recogniser. This is untested.
- **Next priority:** burst, K vs matched (+14.5%, clear); profile the release path. Separately, explain retained vs shipping.
