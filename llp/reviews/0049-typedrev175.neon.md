# LLP 0049.017.010.001, Typed edit equations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/typedrev175.txt, SHA-256 2a7e1e027a31643cf5f7ab9ea425c959ccc536ac535f14746b251cf4a817601c

**Soundness limits.** Reusing `Laser.Edit.K` fixes the value-passing regression, but four limits remain. First, the exporter is an unverified bridge from typed IR to Lean: it does not certify source-to-IR lowering, physical `Boundary` ABI (padding, field packing, register/stack return), or Arm64 machine execution, and no selected graph exists. Second, `Bytes` and `Heap` are separate abstract maps; `separate` is an external arithmetic precondition that must be generalized to every byte slice in multi-input callers like `retry`, and cannot establish lexical loan lifetimes. Third, `counted` omits Pilot’s fuel limit, `K.start` zero-initializes locals rather than enforcing definite assignment, and `invoke` drops child `events`, hiding callee internal access order. Fourth, proving `closed1` (`last_pc`) agrees with `closed2` (`advancing_last`) across distinct tables (`table0_7` vs `table2_7`) on return value and all memory still only certifies the K model, not `decode_pcs`’s error precedence or linked codegen.

**Discriminator.** The reverse-ordered `events` list cleanly discriminates saved-load from delayed-load controls even when a failing retry writes identical bits or nothing: `closed3` universally binds `.read (base + count - 1)` strictly between `.returned 1` and `.returned 2`, alongside the saved scalar and full post-heap (including untouched suffix).

**Challenge Rust.** Keep Rust in production. `advancing_last` still loses to both inlined and separate-object `walk::limited` by 12–15% with matched guards and status branches. Challenge Rust by isolating `u32` versus `usize` indexing and ARM64 loop scheduling—not by relaxing verification or claiming parity with `decode_all`.
