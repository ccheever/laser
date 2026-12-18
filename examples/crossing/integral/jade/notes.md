# Jade on the frozen compiler

## Run from the Jade directory

Use a fresh output directory for a rebuild. Existing reports are in
`native/build.log`, `native/listing.txt`, `final.json` and `integrated.json`.

```sh
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH"
export LASER_LEAN_CHECK="$PWD/../laser-lean-check" LASER_CACHE_DIR="$PWD/cache"
../laser build area.lsrk --release --symbol-prefix jade_ --emit-abi native --static-lib native/lib.a --json
llvm-objdump -d native/lib.a
clang -O3 test.c -Inative native/lib.a -o native/test
native/test
python3 fixture.py
../laser query region area.lsrk scan.lsrm --strict --json
../laser test-region area.lsrk scan.lsrm --replay cases --exact-body --caller extend --json
../laser test-region area.lsrk scan.lsrm --replay images --exact-body --caller construct --json
```

## Portable library

Each word at 4*(y*w+x)+c is the inclusive rectangular prefix of
byte c (least significant byte first), modulo 2^32. The first row
needs no prior value. Each following row reuses extend by splitting
the edit at the row boundary, reading the previous row and editing
the next. The product of two u32 inputs fits u64 exactly. After the
size guard all flattened word indices fit u32. A query subtracts
its vertical and horizontal edges, adding back their overlap.
No per-call heap use, extra row, scratch or input retention.

[observed] The checked portable release in native/lib.a generated
NEON four-lane additions and Q stores in the four-pixel loop. The
initial direct nested-loop version generated scalar accesses and
several branches per pixel. Adjacent bindings, two induction variables
and explicit remaining lengths put the accesses within the checker’s
reach. Splitting rows allowed reuse instead of rechecking arbitrary
flattened indices on every pixel. One-, two- and four-pixel variants
were tried. I chose four with both input and output length guards
for coverage and throughput. Quick local runs varied, especially on
short rows. The final program took about 0.5–0.7 ns/pixel for rows
in two smoke runs. These tests used overlapping reads and repeated
query coordinates for timing. They establish no competitive result.

[observed] native/build.log records Lean 79/92 CheckIr sites under
entry assumptions. Residual checks stay in the program. Rebuilding
to confirm/lib.a gave an identical archive. The ABI tests independently
check rows, every table word, random queries by direct pixel summation,
arbitrary wrapping table values, invalid shapes, empty ranges, canaries,
shared overlap and non-vector alignment. Widths 0 through 35 plus
17x19, 256x128 and 1920x1080 passed. Test code is external to the library.

## Explicit machine trial

[observed] scan.lsrm binds row, prev, dst to x0–x2, length and pair
count to w3–w4 and result to w0. v0 holds four 32-bit prefix lanes.
v1 starts zero, v2 expands two pixels and v4/v5 carry the previous
words. A single post-indexed pair load and store cover two pixels.
An odd tail uses a four-byte scalar load. The count mask and explicit
countdown loop replaced an initial bit-test tail, which failed the
static streaming budget on an empty row.

[observed] A direct vector ADD in this region was rejected as
`invalid register v4.4s` (add.log). UADDW adds the low 16 bits of each
prefix into a full previous word. REV32 exchanges its halfwords.
A second UADDW adds the high 16 bits to the exchanged low half.
TRN1 keeps only the original low half and the updated high half,
discarding any unwanted carry. This costs extra instructions but
handles arbitrary seeds and width beyond 257 saturated pixels.

[observed] The same 45 machine words passed strict analysis and both
exact caller trials. Extend had 62 calls in 64 cases. Construct had
38 calls in 10 cases. The exact direct leaf digest was
`cac0736e9374a0952b771325b9f91469fd3496725f017c38725d93edb875ca42`.
The checker reports direct_site_checked, numeric credit evidence
and linked identity on the trials. It reports test_only=true,
selectable=false and proved=false. The value proof needs a plain
u64 result without contracts. The object-leaf demand with portable
blocks requires a checked K import graph. The normal library therefore
uses the compiler’s own scheduling and register allocation. Exact
region execution remains separate. Neither path proves universal
arithmetic equivalence, native correctness or host disjointness.
Trust includes K lowering, CheckIr serialization, native emission,
toolchain, ABI adapters, valid slices and caller-owned disjoint edits.
