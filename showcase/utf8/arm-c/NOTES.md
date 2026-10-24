# Scalar Laser arm

[observed] `validate.lsr` implements the Unicode Table 3-7 byte ranges,
including the E0, ED, F0 and F4 second-byte restrictions, explicit remaining
length checks, and an ASCII run loop. Source: `validate.lsr`; agreement
results: `../bench/differential-result.json`. It takes a borrowed `[]u8`
view and a `size` length, returns only a boolean, never reads padding, and
allocates no collection. The differential run exercises arbitrary padding
and unaligned starts against Rust and both simdutf APIs.

[observed] Current Laser has neither vector types nor an exported raw-pointer
library ABI in this emitter. Source: `../../../crates/laser-native/src/ir.rs`
and `emit_c.rs` there. `main.lsr` retains the validator through the emitter's
main-reachability selection. `../harness/build.rs` invokes:

```sh
laser build showcase/utf8/arm-c --target native --emitter c --out OUT/laser-native
```

[observed] The CLI emits `main.c` and also compiles a disposable standalone
`main-c` with its built-in `cc -O2` settings. The harness does not link that
binary. Instead `bridge.c` includes the emitted C **without changing it**,
renames its unused `main` through a macro, and exposes `f_validate` via a
borrowed C view (`t0 {ptr, len}`). The build fails if the expected validator
symbol is absent or the C view no longer compiles. Source: `build.rs` and
`bridge.c`; native emission: `crates/laser-native/src/lib.rs` and `emit_c.rs`.

[observed] Each bridge translation unit is compiled by `clang -std=c11
-O3|-O0 -ffp-contract=off -mcpu=native -fPIC -w -c -DUTF8_ENTRY=utf8_laser_o3|utf8_laser_o0`,
then archived separately by `ar crs`. All validator and runtime helper code
uses the selected optimization level. The Rust harness is release-built in
both cases with `RUSTFLAGS="-C target-cpu=native"` (Cargo release uses
`-C opt-level=3`). Source: `../harness/build.rs`. No compiler file was modified.

[observed] Contract limitation: Laser `size` is bounded by `2^53 - 1`,
whereas the abstract contract has no explicit upper length bound. The
validator therefore supports lengths representable by Laser `size`; the
harness and ordinary allocated inputs fit this range. Source:
`crates/laser-native/src/runtime.h`, `LSR_INT(size, ...)`. The bridge is
specific to the current emitted C ABI and macOS toolchain. It allocates
nothing on entry, and its view does not own or free the caller's bytes.

[inferred] No semantic UTF-8 or padding deviation was found in the executed
suite. Exhaustive proof, vectorization, machine-word refinement and parity
with simdutf remain later work. The source's runtime bounds and checked-size
arithmetic are retained at both optimization levels; only the system C
optimizer may eliminate them. These costs are part of the S0 baseline, not
hand-edited away.
