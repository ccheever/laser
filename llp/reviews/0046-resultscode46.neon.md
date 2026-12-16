# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/resultscode46.txt, SHA-256 f04e384ef650b956349ad99bf999c5deb238bdeedae1f5f0ae2d2d8b2e15d17b

**Correctness Review (No Ratification)**

- **Multi-output parser:** `MachineLeaf::parse` handles a field named `words` by scanning `field register` pairs until the first quote, then finding `words` pins. It enforces 2–6 unique fields and distinct `x0`–`x15` outputs; `AsmVariant::parse` ties `outputs` to record returns. Minor diagnostic gap: other scalar returns (`u8`, `bool`) match `record = block && name(ty)` before failing in `validate`.
- **Register constraints:** `register_block` binds each register once: tied/clobbered inputs use `"+&r"`, untouched inputs `"r"`, separate outputs `"=&r"`, and remaining writes go to clobbers with `cc`/`memory`. Distinctness prevents aliasing; an unmodified view base fails `!state.integer[r]`.
- **Code generation:** `render` zero-initializes `result` before binding register variables, snapshots outputs to `saved{r}` immediately after `__asm__ volatile`, and checks every field in differential mode before `*out_ret = result`. Ordering relies on IR canonicalizing `PureExpr::RecordLit.fields` to `row.fields` order.
- **Proof:** `MachineResult.lean` generalizes `portable`/`machine` to `Option (List Value)` under one input assignment, enforcing `p.outputs.Nodup`, arity, `leaf => outputs == [0]`, and defined integer outputs. `prove.py` enforces v1/v2 schema parity and splits list equality in `simp`.
- **Packet and scope:** `verify_cmd/machine.rs` preserves v1 scalar JSON and emits v2 named outputs in declaration order, but uses `module.record(id)` plus `.unwrap()` instead of `RecordDef::resolved`, diverging from `validate` if record aliases exist.
- **Missed failure paths:** Only positive K examples appear; negative tests are missing for malformed/odd `outputs` lists, duplicate fields/registers, 1 or 7 outputs, omitted/extra/non-`u64` fields, imported/non-copy records, non-literal exits, unmodified base outputs, `inline` on `pub`/`@export_abi`, and wrong unused fields under `--check-asm` and `prove.py`.

**Challenging Rust Comparisons & How K Can Beat Rust**

Wrapping three `ubfx` extractions in `__asm__ volatile` will not beat `-O3` LTO Rust: LLVM already lowers shifts/masks to `ubfx` without an optimization barrier, whereas volatile asm hides range facts (`width < 16`, `shape < 16`), blocks sinking/CSE, and pins registers. Stripping `certify no_alloc` and keeping 45 runtime checks further handicaps K against Rust's LLVM-elided checks.

To beat shipping Rust with identical guarantees, K should:
1. Keep Lean-proved check elision on non-local bytecode/table invariants safe Rust cannot prove without `get_unchecked`.
2. Propagate proven portable range facts across verified asm blocks instead of forbidding `ensures`.
3. Reserve multi-output asm for SIMD/wide-load idioms LLVM misses (`ldr q` + lane extraction, batch decode), not scalar `ubfx`.
