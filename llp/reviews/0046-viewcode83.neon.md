# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewcode83.txt, SHA-256 ef6dbdb3d2cb742a3c05c791b63fdf3e3b70b1cb4386cc7cea4b92757c30f708

### Concrete Blockers & Remedies

1. **Schema/Lifetime Bug (`validated.rs`, `borrowed.rs`):** `borrowed_methods()` permits scalar `validator.params`, violating the slice-only spec. A scalar-only validator emits `CheckedView<'a>` with an unused `'a`, failing `rustc` (`E0392`). **Remedy:** Require every `validator.params` entry to be an immutable `u8|u32|u64` slice.
2. **CLI Dispatch & Boundary Leaks (`main.rs`, `owner_cmd.rs`):** `main.rs` matches `starts_with("--borrowed-view")` while `owner_cmd.rs` checks `== "--borrowed-view"`, so `--borrowed-view=...` silently falls through. `owner_cmd.rs` also fails to reject `--asm`, `--prefix-output`, `--owner`, `--inline-record`, or `--dev`. **Remedy:** Exact-match `--borrowed-view` and reject incompatible flags.
3. **Host-vs-Target Digest (`borrowed.rs`):** The link tag hashes host `std::env::consts::{ARCH, OS}` instead of the target ABI, risking stale cross-compiled links. **Remedy:** Hash target triple/width from `opts`.
4. **ABI & Verification Gaps (`borrowed.rs`, `carry.lsrk`):**
   - `__attribute__((visibility("hidden")))` breaks MSVC; global `@` replacement is brittle.
   - `borrowed_methods()` checks `!f.facets.raw` locally, not transitive `unsafe asm` (`solve` calls `step`); explicitly enforce portable call-graph lowering.
   - Pass `u8` (not `*mut bool`) across C FFI and validate `0|1` in Rust to avoid UB on invalid bit-patterns.

### Challenging Rust Comparisons & How K Beats Rust

Safe Rust can write an identical zero-copy `GraphView<'a>`, so K cannot win on representation alone. Worse, `bridge()` currently runs **21 redundant checks** per `solve`/`quick` call (6 `laser_mul_size_ok` + 15 `laser_ranges_disjoint`, even against stack-local `out_ret`) across a non-inlined FFI boundary—penalizing K on small single-use Ibex3 graphs while Rust inlines and auto-vectorizes.

**How K can beat safe Rust with the same guarantees:**
- **Cross-call proof-carrying BCE:** Safe Rust cannot eliminate inner-loop bounds checks in `solve()`/`pass_limit()` using `new()`'s scan without `unsafe get_unchecked` (weaker guarantees). K's Lean-verified `validated` obligation eliminates them soundly.
- **Use the trusted boundary:** Rust's borrow checker already proves `&`/`&mut` disjointness, `out_ret` isolation, and slice byte-size bounds. Removing redundant C-bridge checks on the private entry and emitting C `restrict` on `edit` slices restores auto-vectorization parity with Rust's `noalias`.

### Recommended Measurements

Measure real single-use Ibex3 and repeated-budget workloads against: (1) safe Rust `GraphView`, (2) `unsafe get_unchecked` Rust (flagged weaker guarantee), (3) by-construction Rust, and (4) ordinary K. Report paired CIs, break-even reuse count, isolated bridge overhead, and code size.
