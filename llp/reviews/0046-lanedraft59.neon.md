# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lanedraft59.txt, SHA-256 e3a0ff473bb4770c0d50b95876e802584ca6e8f9bcb2085ba1a7e91d485a1436

**Scope separation.** Keep four layers distinct: **Model** (Lean proves functional equivalence of decoded instructions, register/flag footprints, and store coverage—not aliasing, alignment, or C-bridge fidelity); **Ownership** (exclusive, valid, disjoint `out_ret`, checked in K, assumed at `@export_abi`); **Publication** (writing `*out_ret` only after guards and differential agreement); **Linked ABI** (AAPCS64 fat slices, 9th-arg stack `out_ret`, `status` return, out-of-line bridge).

**0046.034 (Named lanes).** Strong default—already matched 0046.035’s store words in Clang 22.1.8. *Failures:* `register_block` assumes scalar `uint64_t` for 1-output blocks and must match `leaf.writes()` spellings (`v*` vs `q*`) when pruning clobbers; `Lanes.scalar?` only decodes `.word`/`.bic`/`.bor`, rejecting other vector ops; `*out_ret = result` risks a 64B stack copy. *Revisions:* support mixed scalar/vector snapshots, specify Clang vector constraints (`=&w`), and verify zero-copy lowering.

**0046.035 (Explicit stores).** High complexity, marginal gain. *Failures:* `STP` signed `imm7` bugs could write below base; `x31` (`sp`/`xzr`) must be rejected as base/source; suffix-only stores block load/store interleaving; pairing `"=m"` with pinned `"r"` base risks Clang aliasing/spill bugs, especially on `x8` (AAPCS64 indirect-result register). *Revisions:* reject `x31` and negative `imm7`, inspect LLVM asm for `x8` under 9-arg pressure, and require beating 0046.034’s linked code before adopting.

**Together, tests, cost.** Default to 0046.034 unless 0046.035 removes real copies/moves. Test `x8` collision, negative `imm7`, `x31` base, partial vector init, 1-field vector outputs, and traps before store. Measure Lean proof time/size and compile/disk cost of the extra decoder.

**Challenging Rust & beating it.** Shipping and inlined Rust win by eliding calls, fat-slice marshalling (8 regs + stack `out_ret`), 4 bounds checks/row, and 64B copies—not just `stp q`. Row-store tuning alone won’t clear the ≤1.0 95%-CI bar. With identical guarantees, K can beat Rust by: (1) hoisting/batching the transfer loop inside proved K to amortize calls and bounds checks; (2) using fixed-array thin-pointer ABIs (`&[u64; 4]`); (3) LTO-inlining proved blocks; (4) accumulating live sets in vector registers across edges without materializing 64B records.
