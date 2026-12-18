# Opal • Four-channel summed-area table

## Selection and replay

I wrote area.lsrk independently against the supplied brief, frozen K examples and compiler. Build from this directory with a fresh output name. The included native/ is the selected build. The harness and oracle are outside the implementation.

```sh
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH"
export LASER_LEAN_CHECK="$PWD/../laser-lean-check" LASER_CACHE_DIR="$PWD/cache"
../laser build area.lsrk --release --emit-abi fresh --static-lib fresh/lib.a --symbol-prefix opal_
sh test.sh fresh
llvm-objdump -d fresh/lib.a
```

The normal C status is zero. Read success from the out pointer. Table word 4*(y*w+x)+c is the inclusive prefix through pixel (x,y) for channel c, where c=0 is bits 0..7. Storage is exactly 16 bytes per pixel at u32 alignment. No heap, extra row or scratch. The previous row and source may overlap in extend.

## Reasoning and evidence

The row length guard makes 4*len exact. Both cursors start at zero and j=4*i survives each increment. The four-wide loop writes the complete groups. The tail covers exactly 0..3 remaining pixels. After reading i pixels, sum[c] is the modular sum of their channel c bytes by induction on lane. Adding the previous word once gives the required output for arbitrary seeds.

Two u32 dimensions multiply exactly in u64. Positive dimensions, a product below 2^30 and both exact lengths are checked before any mutation. The first row uses only running sums. For y from 1 through h-1, w <= y*w <= w*h-w. Multiplying by four shows both sides of the table split contain at least one complete row. Consequently the internal size guards cannot fail after the initial shape checks. The last row of the prefix is read-only at extend and the next row is written whole. The vertical recurrence adds precisely the previously missing row. Every output word is initialized. Query uses zero-based inclusive predecessors of the half-open ends, subtracting a width or height difference only for a nonzero lower coordinate. Each used index is in the table. Inclusion-exclusion takes place in u32 before zero-extension, including on arbitrary table contents.

The compiler approved all 142 CheckIr sites with Lean and accepted no_alloc and no_trap on every function. The checked bounds use explicit guards in both index units. The induction, functional result, impossibility of late failures and termination are my reasoning above. The checker did not prove these as postconditions. I trust the ABI contract, loans, lowering, compiler, generated native code and toolchain. Disassembly of native/lib.a shows the four-pixel body keeping the running vector in v3 and adding four separate q loads to the successive prefixes. The lane helper disappears. Register choice, loop branches and this instruction schedule on the selected path are observations only.

## Rejected trials

The first direct nested implementation in v1 retained 24 residual checks. Explicit disjoint row cuts let construct reuse extend. Loading four previous words before stores helped LLVM see four lanes. Separate cursors plus two checked bounds removed hot residuals. I tried unroll factors 2, 3, 4, 5 and 8 and moved reads ahead of stores. Four was a good compromise for widths 17, 256 and 1920. A four-field record helper in helpers lost the hot four-lane adds. The scalar lane helper kept them.

```sh
../laser query machine machine.lsrk widen
../laser build packed_area.lsrk --release --prove-asm --emit-abi probe --static-lib probe/lib.a --symbol-prefix opal_
clang -O3 -I native check.c probe/lib.a -o probe/check
probe/check
llvm-objdump -d probe/lib.a
```

The FMOV/USHLL widening probe was refused as unsupported fixed instruction, operands or memory access. Frozen machine input_type in crates/laser-emit-c/src/machine.rs accepts fixed views of u8 or u64, whereas the row is Slice[u32]. I did not retype its storage. The full machine alternative in packed_area.lsrk uses two u64 halves for four u32s. The machine build refused explicit no_trap certificates, so I retained no_alloc and the same guards. Lean checked add_pair and selected the requested word 0x4ea18400. The compiled loop uses v0 as the carry and v1 for the increment. Repacking each pixel into D halves costs extra shifts and masks. The machine variant also uses a single-pixel loop, so the difference cannot be attributed to packing alone.

## Local screening

Run sh compare.sh from here with the retained builds. check.c checks all words, tails through width 36, saturated bytes and high seeds, offsets off vector alignment, overlapping shared views, shape rejection, zero rows, arbitrary-table queries and all three primary sizes. trial.txt records four runs in alternating order. The medians below are approximate ns/pixel, row then construction with 64 queries. The short runs vary considerably. They guide selection only. I had no external reference timings or implementations.

| Build | 17 × 19 | 256 × 128 | 1920 × 1080 |
| --- | --- | --- | --- |
| Selected | 0.423 / 0.957 | 0.569 / 0.578 | 0.473 / 0.487 |
| Machine | 0.687 / 1.207 | 0.660 / 0.665 | 0.550 / 0.561 |
| Record helper | 0.922 / 1.384 | 0.727 / 0.683 | 0.749 / 0.877 |
| Initial | 1.046 / 2.758 | 1.131 / 1.563 | 0.849 / 1.461 |
