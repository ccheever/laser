# LLP 0049.017.014, Machine control across Laser languages — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-20
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/convention279b.txt, SHA-256 058181690e92a5f3bdcb6cdd4f27c5c4306e43f92efb07be7cf8b26d9c39adbc

**Blockers & Missing Controls**
1. **Public/private coupling (`flow.rs`)**: `State::initial` still requires `@export_abi pub fn` even when `convention.is_some()`. Forcing a private-register target to carry `@export_abi` risks accidental public symbol exposure if the K module is built normally. Private conventions should require a distinct non-public or explicitly private-ABI attribute.
2. **Untested guardrails**: `Plan::variant` rejects `registers` combined with `placements`, and `Plan::obligations` rejects `m.has_errors()`, but neither path has a test. `Body::parse_in` correctly blocks `build` and `--compose`, yet there is no negative test for `--compose`.

**Semantics & Dataflow**
- **Same-module enforcement**: `Plan::obligations` enforces `std::ptr::eq(bound, m)` and `!m.has_errors()`, preventing silent module substitution (covered by `no_module_substitution_for_a_private_call`).
- **Overlapping registers & `UMADDL`**: `Convention::parse` enforces distinct input GPRs (`w0..w17`/`x0..x17`) while allowing `result` to alias an input. `decode.rs` accurately masks `UMADDL` (`0xffe08000 == 0x9ba00000`). In `flow.rs`, `upper()` correctly flags a dirty accumulator even when it aliases a `W` multiplicand, clears `dirty` on the 64-bit destination, and checks `c.result.wide` at `Op::Ret`. Minor hygiene: `touches & (1 << acc)` shifts by `31` for `xzr` (valid in `u32`, but guarding `acc < 18` is clearer).

**More General Solution & Concrete Tests**
Unify public and private ABIs into one physical-convention descriptor (register map, width/upper-bit contract, clobbers) shared by standalone inspection and `--compose` call graphs. Add tests for: `registers` + `placements` rejection, `m.has_errors()` rejection, `--compose` rejection, and `UMADDL` with `d == acc` aliasing a dirty multiplicand.

**Challenging Rust & How K Can Beat It**
Shipping Rust (`-O2`) already gets custom internal register assignment via LLVM inlining/IPO, so a standalone private-register stub does not beat Rust—especially while `access_bounds`, `caller_binding`, and `equivalence` remain unproved. K can beat Rust with equal guarantees by combining verified interprocedural private calling conventions (zero veneers/spills) with proved bounds-check elimination beyond LLVM's local range analysis.
