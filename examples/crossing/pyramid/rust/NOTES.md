# Four-level Rust controls

`pyramid.rs` is the entire release implementation. The C ABI passes
`Read` and `Write` by value with a pointer and a u32 element count.
All four calls return status zero and put their result in a separate
caller-supplied word. Each implementation uses adjacent row-major levels
1 through 4, in that order. In units of `w*h/256` words their starts are
0, 64, 80 and 84. Their sizes are 64, 16, 4 and 1.

## Build and check on Darwin arm64

```sh
rustc --edition=2024 --crate-type=lib --emit=obj -Copt-level=3 -Ctarget-cpu=native -Cpanic=abort pyramid.rs -o rust.o
nm -u rust.o
clang -std=c17 -O3 -Wall -Wextra -Werror check.c rust.o -o check
./check
otool -tvV check | sed -n '/^_tuned_make:/,/^_tuned_read:/p'
```

On M5 Ultra with rustc 1.97.0 and LLVM 22.1.6 the object had no
unresolved symbols. In the linked test executable each eight-pixel
group of the tuned loop used two paired vector loads, four TBL,
two UADDLP, two UADALP, RSHRN, RSHRN2 and one vector store, plus
address and loop control. The tuned function had no stack frame.

## Safety argument

The ABI requires readable initialized input, disjoint writable storage
and a separate result, all aligned for their element types. No output
initialization, padding or 16-byte alignment is needed. Before touching
the arrays, checked multiplication rejects overflow, and dimension,
nonzero product and length checks enforce the exact shape. The largest
permitted group count is 16,777,215. Multiplying it by 85 fits in u32.
The reader validates level before shifting and coordinates before
indexing. It subtracts the suffix length from the total to locate each
level in constant time. The last valid word is at most store.len - 1.

The natural version uses checked slices of byte arrays, u16 sums and
`MaybeUninit` for fresh output. Only even widths and heights enter any
pass. Every pair of rows fills one full row in the output, so the next
pass can read the completed level and write the remaining disjoint
suffix. The tuned version uses raw pointers and NEON. It processes
groups of eight pixels from each row and then exactly the remaining
four and/or two. Byte permutation pairs adjacent pixels by channel.
Widened pair sums across the two rows are at most 1020. Rounded
narrowing computes (sum + 2) / 4 once in each level. All four levels
together write exactly the required storage with no scratch allocation.

## Validation and limits

The test-only C oracle checks all output words and every valid read,
including after releasing the caller's input, on 70 small rectangles
and both larger workloads. It repeats these with four data patterns
and offsets, checks fresh and poisoned output, verifies adjacent
canaries and exercises invalid dimensions, overflowing products,
incorrect lengths, coordinates and levels. Both versions passed the
release test and an additional build with overflow and debug checks.
Separate arithmetic tests covered 65,536 near-limit cases without
allocating their buffers, and all 1,021 possible sums through the
four-, two- and one-output vector paths. These are finite tests and
manual reasoning. The raw pointer accesses have no formal proof.

## Tuning observations

Exploratory make-only tests alternated candidate order with shared
inputs across the three workload sizes, including a four-byte offset.
The table permutation and pairwise widening loop beat deinterleaving
loads, explicit even/odd shuffles and four-way channel loads in that
screen. The packed scalar alternative used four spaced u16 fields in
a u64. It was slower than NEON, so the readable per-byte computation
remains the natural control. Fusing levels increased large-image cost.
Strip mining, more unrolling and alternate read checks showed no
consistent win. System load varied. Use the common harness for paired
make-plus-64-read and make-only measurements against other solutions.
