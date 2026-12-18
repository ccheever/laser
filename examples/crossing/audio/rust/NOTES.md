# Rust controls

Both implementations store raw signed sample bits in a direct circular array. There is no allocation or persistent state beyond the caller's history. The natural implementation uses safe slices, iterator zips, signed min/max and checked slice splitting after ABI conversion. The tuned implementation uses a separately written four-vector NEON loop for each contiguous span. It handles wrap with a second span and computes peek with one conditional subtraction.

All six exports use the requested C ABI. Slice fields are pointer followed by u32 length. Clear and push have a final `*mut u32` result argument. Peek has a final `*mut u64` result argument. Status is always zero. Invalid logical arguments produce the maximum logical result and leave history untouched.

## Build and test

```sh
rustc --edition=2024 --crate-type=lib --emit=obj -Copt-level=3 -Ctarget-cpu=native -Cpanic=abort history.rs -o rust.o
rustc --edition=2024 -Copt-level=3 -Ctarget-cpu=native -Cpanic=abort -Clink-arg=rust.o test.rs -o test
./test
nm -g rust.o
rustc --edition=2024 --crate-type=lib --emit=asm -Copt-level=3 -Ctarget-cpu=native -Cpanic=abort history.rs -o history.s
```

Tested with rustc 1.97.0 (2d8144b78 2026-07-07). The test links the actual object through external C declarations. It checks full history state and every age after clipping operations, capacities 32, 64, 96, 512, 4096 and 65536, block lengths including 96, 480 and 16384, no-wrap and wrap starts, zero and maximum limits, signed extremes and pseudorandom input, invalid capacities, invalid block lengths, invalid cursors and invalid limits. It verifies input preservation and history preservation on errors. Both controls pass.

The object defines only the six requested public symbols. Its only unresolved import is standard `bzero`, allowed by the later fairness correction. No custom C runtime symbols are defined. Both clear implementations lower to `bzero`. Natural push autovectorizes to four-vector signed min/max loops with compiler-generated remainder paths. Tuned push emits four-vector signed min/max loops without scalar sample processing. Peek is constant time. Assembly is saved in `history.s` for inspection.

## Safety argument

The caller supplies live, disjoint, 16-byte aligned buffers of their stated lengths and a writable result pointer with suitable alignment. Logical checks occur before constructing slices or accessing sample/history memory. A valid capacity is at most 65536 words, so all pointer offsets fit within the specified buffers. The first push span is the minimum of block length and capacity minus cursor. Both span lengths are multiples of 32 and each vector iteration accesses exactly 16 words inside its span. Empty second spans perform no loads or stores. Signed limit negation is safe after the limit check. Cursor plus block length is at most 131040, and one subtraction gives the valid new cursor. Peek's branch computes an index in zero through capacity minus one. Safe natural code checks its slice operations as well. Borrowed inputs are consumed entirely before return.

No timing claims are made here. The controls are ready for the parent experiment's matched harness. There are no running jobs.
