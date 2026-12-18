# LLP 0049.019.003, Inspect whole procedures — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/wholecode155.txt, SHA-256 97f6f74f85dc2e0f697f39ce196fd9ce96b4f4535429efee9339c055bb8e17e0

**1. Typed operands (`flow.rs`, `decode.rs`)**
`State::initial` gives `u32` and `u64` parameters the same `Val::Data`, ignoring undefined upper 32 bits on Darwin arm64 `u32` inputs. Changing `fit.lsrm`’s `add x3, x2, w4, uxtw #2` to `add x3, x2, x4, lsl #2` or `cmp x16, x5` passes silently, violating the RFC’s ban on misleading width aliases. Conversely, `decode.rs` (`0x206800`, `option=011`) rejects `ldr w8, [x0, w7, uxtw #2]` (`option=010`) despite `row()` admitting `uxtw`.
*Fix:* Split `Val::Data` into `Data32` (`u32` params; allow only `W` reads or `uxtw`) and `Data64` (`u64` params, zero-extending 32-bit writes); decode `option=010` indexed loads.

**2. Joins & physical effects (`flow.rs`)**
- *False clobbers:* `analyze()` rejects undeclared writes but never checks that declared clobbers are actually written, missing the RFC’s "refuse false clobbers".
- *Preconditions:* `State::initial` rejects `!f.requires.is_empty()`, blocking explicit K caller preconditions like monotonicity.
- *Joins:* `Val::join` drops `Range(a,b) ⊔ Range(c,d)` to `Data`, losing bounds across acyclic merges.
*Fix:* Reject unused clobbers (`all_writes != plan.clobber`); allow `requires` in inspection and list them in JSON `pending`; join ranges to `[min,max]` on forward edges, widening only on back-edges.

**3. Dispatch (`flow.rs`, `dispatch.lean`)**
`Op::Copy` preserves `Val::Clz` (`Clz.scalar()`), so `clz w6, w2; mov w9, w6; add x10, x10, x9, lsl #4; br x10, ...` passes `flow.rs` but fails Lean’s `Jump.decode` (`c%32 == s/65536%32`).
*Fix:* Degrade `Clz` to `Data64` on `Copy`, or enforce `clz.dst == add.rhs` in `flow.rs`.

**4. Inspection vs selection (`inspect/mod.rs`, `inspect.rs`)**
`Plan::inspect` skips `other.words != words` whenever `Entry::parse` fails (e.g., any `nzcv`, `x16`, or `align`), hiding encoder drift on shared ops. `encode()` also calls unpinned `llvm-mc` from `$PATH` instead of pinned LLVM 22.
*Fix:* Cross-check proof-subset rows individually against `isa::parse`; pin/verify `llvm-mc` like `ELAN_TOOLCHAIN`.

**5. Rust controls & speed**
In `rustneon_fit`, `vpaddq_u64` adds a cross-lane dependency vs `fit.lsrm`’s `add v.2d`, and `local()` relies on hoisting `mask`. *Fix:* Hoist `mask` outside the 24-word loop and use `vaddq_u64(p0, p1)` (identical exact sums). In `rustneon_hit`, `match level` emits a `.rodata` jump-table load (penalizing Rust vs `hit.lsrm`’s load-free `adr+add+br`), and `end > last` simplifies to `b != 0`. Add `debug_assert!` for monotonicity to catch `[2,0,0,0]`.
