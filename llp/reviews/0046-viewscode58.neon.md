# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewscode58.txt, SHA-256 e1d581cf57596e0405e27bff4245eb03684a96a342a3baa4346ec3be716380a2

### Demonstrable Issues & Remedies

1. **Lean ISA decoder (`MachineResult.lean`)**: `vectorStep` decodes `umov xD, vN.d[lane]` (`0x4e083c00`/`0x4e183c00`) without `guard (d < 16)` (unlike `pairStep` and `ldr q`). `step` therefore accepts `x16..x31`—mismodeling `umov xzr` as writing register 31 rather than discarding. Although `machine` indirectly catches this via `p.xWrites`, the standalone decoder is wrong.
   - *Remedy*: Add `guard (d < 16)` to both `umov` branches in `vectorStep` and add a `d = 16` rejection test in `proof_cases.py`.

2. **Negative-control gaps**: `proof_cases.py` omits negative controls for scalar `bic` (`bics` `0xea200000`, shifted `bic`, reversed scalar operands). In `selected_words.rs`, `wide` proves 384-byte coverage across six views but returns only `f0..f7`, leaving `a..e` dataflow untested.
   - *Remedy*: Add scalar `bic` decoder rejections in `proof_cases.py` and combine words from all six views in `wide`.

3. **Disassembly-confirmed K codegen costs**: Linked output shows `_rust_transfer` (104 B) compiles to one combined bounds branch plus auto-vectorized `ldp q`/`bic v`/`orr v`/`stp q`. `_vector_transfer` (156 B) pays four separate bounds branches, five `mov`s plus a stack `ldr` (four fat slices occupy `x0..x7`, spilling `out_ret` and colliding with pinned `x8..x11` inputs), and eight `umov`s crossing SIMD→GP before four scalar `stp`s. `_portable_transfer` (228 B) fails to collapse per-read checks.

4. **Benchmark asymmetry (`transfer.py`, `transfer.rs`)**: `control`, `rustborrow`, and `rustsimd` inline into `compute_liveness` with `&[u64; 4]` (zero bounds checks, no ABI marshalling). K variants link precompiled native `lib*.a` archives, preventing cross-language LTO inlining and adding per-call `.unwrap()` and 64-byte `Transfer` copies across ~9.5k/7.7k transfers.

### Speculation / Pending Checks
- Timings are pending; `rounds = 2` in `pairs.rs` for `live_` may be noisy if isolated liveness takes microseconds.
- Restricting 7–8 output proofs to `WIDE` (`proof.rs`, `prove.py`) is sound but may reject valid commutative kernels.
- Compiler edits for per-view layout, `used` nibble non-carry, `File.load` non-overlap, base invalidation, and `register_block` tied constraints check out against the packet.

### How K Could Beat Rust With the Same Guarantees
- **Remove the ABI/inlining wall**: Build K's C with Clang `-flto` matching `rustc -C linker-plugin-lto`, or hoist the `compute_liveness` inner loop (including `changed` detection) into K.
- **Match Rust's vector store and bounds shape**: Emit one combined bounds branch (or pass fixed-length 4-word views so callers prove length once), align pinned registers with AAPCS64 inputs, and write vector results directly to disjoint output storage (`stp q`) instead of eight `umov`s and four scalar `stp`s.
