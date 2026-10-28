# TC1 tile IR lane report

## What you built

[observed] Added the zero-dependency `laser-tile` workspace crate and lockfile
entry. Its public API provides `Kernel`, `parse`/`print`, schedule
`Parameters`, checked immutable `Instance` values via `instantiate`, typed
host `Buffer`/`Buffers`, and `interpret`.

[observed] Implemented all four TC1 items: the typed 2-D tile model and
round-tripping text form; the host reference interpreter; a structural
validator; and executable unit tests plus four text kernels under `examples/`
(vector add, tiled row sum, fp16/f32 GEMM with a carried K loop, and q4b32
matrix-vector multiplication with fused dequantization).

[observed] The IR includes explicit schedule constants, typed load/store with
affine origins and derived edge masks, configurable numeric load padding,
splats, elementwise arithmetic, conversions, sum/max along either axis,
matmul with an explicit initial accumulator and accumulator type, q4b32
unpacking, and ordered nested loops with simultaneous multiple tile carries.

[observed] Validation checks types, shapes, lexical scopes, affine indices,
compile-time overflow, all-program/all-iteration bounds, required output
grids, and store ownership. A store must normalize to `pid0*T0, pid1*T1`
with implicit local coordinates. Named schedule parameters determine every
non-unit explicit tile extent. Write buffers cannot be read, and each has
exactly one top-level store. `SEMANTICS.md` defines the full text and numerical
contract, including these restrictions.

[observed] f16/bf16 conversions use bit operations and RNE without external
crates. Arithmetic uses separate Rust f32 multiplication/addition, a fixed
ascending reduction order, and documented NaN/signed-zero behavior. Integer
arithmetic and conversions are specified. q4b32 serialization uses an fp16
little-endian scale followed by 16 nibble bytes in Q4_0 order.

## What was verified and how

[observed] `cargo test -p laser-tile`: 25 tests passed. Deterministic random
inputs and multiple schedules cover all four example kernels against naive
Rust loops, including nondivisible output/K edges and tiles larger than their
buffers. Comparisons require identical f32 bits, rather than a tolerance.

[observed] Conversion tests visit all 65,536 encodings for each of f16 and
bf16. They check exact widening, exact widen/narrow round-trips including NaN
payloads, and RNE at every adjacent positive finite midpoint and its negative
counterpart, plus either side of each tie and overflow boundaries. The IR's
convert operation also widens and narrows every encoding. q4 tests visit all
65,536 scale patterns with all sixteen nibble values in both halves and check
little-endian serialization.

[observed] Further tests cover parser/printer AST equality and canonical text
stability; malformed-input locations; out-of-tile and wrong-axis stores;
unmasked output and reduction edges; shape/type errors; nonaffine indices;
bad grids, parameters, loop states, and scopes; masked negative origins;
max padding; both reduction axes; simultaneous and empty/nested carries;
integer wrapping/division/casts; host binding errors; NaNs and signed zeros;
and a floating product/add counterexample that would differ under FMA.

[observed] `cargo build --workspace` passed (9.32 seconds).
`cargo clippy -p laser-tile --all-targets -- -D warnings` passed.
`cargo fmt -p laser-tile` completed, and `git diff --check` passed.
The largest source file at this checkpoint is 617 lines, below the 1,500-line
cap. No external dependency was added.

[observed] The ordinary `npm run check` passed in 6.25 seconds, including
22/22 caps regression tests and zero LLP reference/metadata errors.
The real Git index could not be updated: `git add` failed because the sandbox
cannot create `/Users/ccheever/projects/laser/.git/worktrees/tc-ir/index.lock`.
The all-files check below uses a disposable index in `/tmp` so caps also scans
the new source files. This does not modify the real index or Git objects.

[observed] `cargo test --workspace` exited successfully: 805 tests passed,
zero failed, and three existing tests were ignored. The suites reported about
116 seconds of test execution in total (run asynchronously, outside the gate).

[observed] `GIT_INDEX_FILE=<temporary index> npm run check` passed in 5.11
seconds. The temporary index included all 15 new files; caps scanned 1,714
source files, including all eight new Rust sources. Its 22 regression tests,
issue formatting, and LLP validation all passed (zero errors/unchecked refs).

[observed] Initial development checks caught an ambiguous integer type in a
test and an excessive-precision test literal. Both were corrected before the
successful final test and clippy runs. The sandbox's real-index staging
failure remains as described above.

## What is open

[observed] No device work belongs to this lane: no MSL emitter, host GPU driver,
GPU envelope validation, pattern checker, schedule search, or Lean proof is
claimed. Those remain TC2–TC5. No commits or pushes were made, and no
sub-agents were used.

[observed] The implemented subset excludes zero-sized buffers, arbitrary
predicates/strides, broadcasting, stores inside loops, multiple stores per
output, and partially populated q4b32 blocks. Empty ordered loops are
supported. Singleton output axes still require their explicit program-id
origin. These boundaries and conservative empty-loop bounds checking are
recorded in `SEMANTICS.md` for emitter/proof consumers.

[inferred] The fixed program decisions need no change for TC1. Cross-schedule
float equality is not promised: tiled reductions can group additions
differently. A future device run must use the reference for the same
instantiation and a declared tolerance envelope, as LLP 0010 §5.3 requires.

[observed] The orchestrator must stage the new crate and workspace changes
outside this sandbox; its actual Git index is unchanged.
