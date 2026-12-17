# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/writercode88.txt, SHA-256 a256649eb628b1f28a9fdc7c18046101690ab75b08650e63ebe21d457425fef7

**Implementation & Benchmark Validity Issues**

1. **`live_rust` and `build_writer` do not use the new writer (`authored.py`, `authored_pairs.rs`).**
   `include_trial` only copies `write_graph`..`fixtures` into `mod authored`. `written_rust`, `written`, and `prepared_only` resolve via `use super::*` to `writer_pairs.rs`, which uses the outer `super::hinted::CheckedWriter` *without* `writer::trial`'s lane checks. Thus `live_rust` breaks the same-producer requirement and `build_writer` never measures the added checks.
   *Fix:* Instantiate `written_rust` and `build_writer` inside `mod authored` using `authored::hinted::CheckedWriter`.

2. **Timed K path pays harness and duplicate-check overhead (`caller_bench.c`, `borrowed.rs`).**
   Every timed `View::enter` call writes `roots[]`/`lengths[]`/`budget`/`called` into globals in `measure()`, runs `emit_export_disjointness_checks` in `LASER_WRITER_METHOD`, and then re-checks all six roots, lengths, alignment, overflow, and edit overlap in `laser_inner` before `check_local` and `physical`. `prepared_rust` pays none of this. Also, `emit_writer_trial` omits `force_all_checks: true` from `EmitOptions` (unlike `emit_field_caller`), and `rows()` vs `finished()` should be verified for identical scratch/loop structure.
   *Fix:* Gate `roots[]`/`lengths[]`/`called` checks behind `observe`, deduplicate bridge/`laser_inner` overlap checks, and align `EmitOptions`.

3. **Over-specialized `writer::trial` (`writer.rs`).**
   `plan.inputs[&fields.slot]` can panic if missing, and `writer::trial` hardcodes `u32::MAX` sentinel and self-indexing (`self.n{j}`) without verifying that `columns::Plan` specifies a self-referential `u32` table with that sentinel. This breaks for a second algorithm with cross-table indices or non-sentinel lanes (e.g., handler targets).
   *Fix:* Use `plan.inputs.get(&fields.slot).ok_or(...)` and validate target table, element width, and sentinel policy from `Plan`.

**Challenging Optimized & Shipping Rust Comparisons**

Even after fixing `live_rust`, `live_specialized` and `live_original` are structurally advantaged: Rust inlines across producer and solver with no C trampoline, no runtime disjointness checks (already guaranteed by `&`/`&mut`), and no separate `check_local` call. Rebuilt harness Rust also diverges from shipping binaries (different LTO/inlining/PGO), so neither proves a shipping delta.

**How K Can Beat Rust With the Same Guarantees**

1. **Drop the C trampoline and redundant alias checks:** Rust's `&`/`&mut` on `CheckedView` and scratch slices already proves disjointness, alignment, and bounds; call the Arm64 leaf directly through a thin ABI shim.
2. **Inline admission:** Fold `check_local` into a minimal Arm64 prologue check instead of a separate C call.
3. **Co-design the verified layout:** Emit denser, cache-friendly schedules from `CheckedWriter` (e.g., RPO order, narrow bitsets for small register counts instead of fixed 4×u64 rows, pre-scaled byte offsets) while retaining identical K validation guarantees.
