# LLP 0049.012.005, Fixed views — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/extentcode126.txt, SHA-256 2e1a897bc651208617b1c3619671a0d225ed5bf3a8095904ab558c5b6bf6f1c7

### Code Review (No Ratification)

No Lean soundness break appears in the staged diff (`fixed.total` genuinely proves typed-IR totality and fuel-independence at width `N`), but five concrete issues remain:

1. **Premature `change` (`caller/fixed.lean.in`):** `change` equates `@ENTRY@ ... 0 xs` and `@ENTRY@ ... f xs` *before* `rcases xs` and `simp`. Reproducer: `if xs.length == 4 { fast(xs) } else { loop_fn(xs) }` with `--fixed-view m.f=4` fails defeq even though `f` is dead at length 4.
2. **Inlining/interposition hazard (`fixed_view.rs`):** `fixed_{n}_{fn}` calls external `{prefix}value_{fn}` rather than `static` `{prefix}k_local_result_{fn}`. On ELF with semantic interposition or larger bodies, the compiler can skip inlining, retaining the length check and `__builtin_trap()`.
3. **Unscoped symbols (`fixed_view.rs`, `native.rs`):** `fixed_{width}_{function}` omits the module. Reproducer: `--fixed-view a.f=4,b.f=4` collides in `parse()` and `exports`.
4. **Misattributed errors (`graph.rs`):** `_ if !settings.views.is_empty()` shadows `Some(pairs)`, misreporting `--require-model-eq` failures as `--fixed-view` failures.
5. **No codegen proof leverage:** `_fast_fixed_4_cleared` elides the trap purely via C constant-folding of `4u`, not Lean. `@FIXED@.consume` is trivial `Option.map` functoriality (`rw [total]; rfl`), proving nothing about consumer correctness.

### Rust Controls & How K Can Beat Rust

`_fast_fixed_4_cleared` is already optimal 8-instruction Arm64, so leaf tweaks cannot win:
- **Control flaws:** The no-inline C-ABI Rust control only confirms leaf parity while masking the real `extern "C"` tax—`bl`/`ret`, caller-saved clobbers, and lost `cmp`/`cset`→`cbz`/`cbnz` branch fusion that shipping/inline Rust gets for free.
- **Beating Rust with equal guarantees:**
  1. **Cross-language ThinLTO** (`-flto=thin` + `-Clinker-plugin-lto`) to inline proved K leaves into Rust and fuse branches.
  2. **Widen the K boundary to the consumer/emitter loop**, amortizing FFI cost and using proved invariants to drop multi-step bounds/status checks Rust still emits dynamically.
  3. **Proved Arm64 NEON lowering** for wider extents (`N=4..16`), beating LLVM auto-vectorization with machine-checked equivalence.
