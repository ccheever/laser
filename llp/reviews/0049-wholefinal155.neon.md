# LLP 0049.019.003, Inspect whole procedures — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/wholefinal155.txt, SHA-256 622be8d9957c1d474cee6a45425c97acce34f76a1a61221e0e080585ae0f5e1b

**Verdict: Keep** (as developmental inspection only; keep selection strictly proof-gated).

**Defects vs. scope limits:**
The revision fixes the prior defects—separating `nzcv` from `x19`, deferring dispatch-target equality to fixed point, tracking dirty `u32` upper halves, enforcing exact clobbers, and dropping conflicting permissions at joins. Sharing `Body` parsing and `linked()` while cross-checking proof-subset encodings prevents dialect drift; `build --prove-asm` still refuses unproved bodies.

No concrete soundness defect remains in the flow analysis or Lean dispatch replay (only a minor laxity: `decode.rs` omits bit 22 = 0 on extended `Arith`, benign behind trusted `llvm-mc`). Remaining gaps are explicit **scope limits**, honestly flagged (`proved:false, selectable:false`): `llvm-mc`, Rust flow, and dispatch range premises stay trusted; memory bounds, termination, the cross-call monotone invariant, and equivalence to `line.lsrk` remain open; disclosed replay proves expressibility and byte-identity, not independent authoring.

**Challenging matched Rust & speed:**
`rustneon` is not safe Rust—it uses `unsafe` pointers, `unreachable_unchecked()`, and NEON intrinsics—yet matches `fit` (0.994–1.011) while trailing ~2–5% on `17`/`257 both` because `match level` adds jump-table overhead versus fixed-stride `adr+add+br`. To gain speed without weakening guarantees, evaluate verified caller fusion/inlining (eliminating ABI/out-pointer overhead) and lower structured SIMD plus branchless search from K, discharging `Prefix.lean` obligations.
