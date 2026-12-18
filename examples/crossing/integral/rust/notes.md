# Independent Rust baselines for four-channel summed-area tables

I used the mathematical contract in ../brief.md. The Rust ABI exports
natural_extend, natural_construct, natural_query and the corresponding
tuned_ names. Each slice is a C struct passed by value, pointer then u32
element count. The final pointer receives the function value, u32 for a
row or construction and u64 for a query. The ABI status is always zero.

## Reproduction

I ran these commands on an Apple M5 Ultra, aarch64-apple-darwin, with
rustc 1.97.0 (LLVM 22.1.6) and Apple clang 21.0.0.

```sh
rustc --edition=2024 --crate-type=lib --emit=obj -Copt-level=3 -Ctarget-cpu=native -Cpanic=abort area.rs -o area.o
nm -u area.o
otool -tvV area.o
clang -O3 -mcpu=native check.c area.o -o check
./check
./check wrap
./check bench
```

The object had no undefined symbols. The C program is a separate test
harness. Both implementations passed the scalar checks, including widths
0 through 67, all primary dimensions, shared input overlap, near-overflow
seeds, arbitrary table queries, sentinels, zero and saturated pixels,
unaligned vector addresses, invalid shapes, out-of-order and empty
rectangles, and dimension products exceeding the allowed range. The wrap
run checked every word after constructing saturated 4105 × 4105 and
16,843,011 × 1 images. Both exceed the u32 sum limit. I did not allocate
the largest valid table or exhaust all argument combinations.

## Invariants and boundaries

Pixel (x, y), channel c, is word 4 × (y × w + x) + c. Channels run from
the low byte to the high byte. Output has exactly four u32 words per
pixel. Each update reads only the packed input and any preceding row,
and writes each destination word once. A first row adds zero. Caller
storage costs 4 bytes per source pixel and 16 bytes per table pixel.
Neither implementation allocates, pads, retains the image or uses row
scratch. Both have constant working storage. Query takes at most four
table reads and performs modular inclusion-exclusion.

The caller guarantees live non-null pointers even for zero lengths,
natural element alignment, initialized readable inputs and exclusive
write access to each output independent of all other arguments. Readable
ranges may overlap. The storage being written can be uninitialized.
Shape checks use widened arithmetic before accessing any array. Once
valid, even 4 × w × h fits u32. In natural_construct disjoint chunks
are reinterpreted as initialized arrays only after every lane has been
written. Tuned Rust trusts the AArch64 intrinsics and explicitly bounds
each group and tail. Its query subtracts a horizontal offset only if
x0 > 0 and a vertical offset only if y0 > 0, so every accessed corner
exists. These are manual arguments supported by tests, without a formal
proof or dynamic checking of caller obligations.

## Tuning observations

LLVM vectorized the natural scan. The tuned scan uses four NEON byte
lookups per group of four packed pixels. A group sum fits in 16 bits per
channel because 4 × 255 = 1020. The 16-bit additions affect only these
small terms. All carries, previous rows and corner arithmetic use 32-bit
modular operations. Disassembly shows one loop-carried vector addition
per group. The tail reads one pixel at a time and needs no padding.

A straightforward NEON serial scan took roughly 0.40 and 0.47 ns per
pixel at widths 256 and 1920 in local exploratory runs. Writing pair
sums entirely as u32 allowed LLVM to restore the serial chain. Explicit
assembly for pairs shortened it, but the four-pixel intrinsics solution
also achieved that without assembly. Larger unroll factors and processing
two rows together showed no consistent benefit across sizes. The latter
raised full-HD construction with queries to over 0.7 ns per pixel in
some trials. Those experiments were discarded.

The following local smoke measurements used the fastest of six batches
per column, including each call through the external ABI. Each integrated
iteration builds once and issues 64 queries. The harness prints tuned
then natural, with a digest in the last column. The inputs and digests
matched across implementations. These minima are for tuning only. They
do not estimate uncertainty or establish parity.

| Image | Tuned row ns/pixel | Tuned integrated ns/pixel | Natural row ns/pixel | Natural integrated ns/pixel |
| --- | ---: | ---: | ---: | ---: |
| 17 × 19 | 0.2361 | 0.5967 | 0.4195 | 1.1098 |
| 256 × 128 | 0.2258 | 0.3084 | 0.4412 | 0.4568 |
| 1920 × 1080 | 0.2385 | 0.3245 | 0.4826 | 0.4784 |
