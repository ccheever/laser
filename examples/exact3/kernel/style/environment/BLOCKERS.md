# Environment integration

## Rust constant evaluation

One missing capability holds the 936-line env.rs row at partial
rung 3. Rust needs a binding it can evaluate in a const fn. The
two affected constructors span 32 source lines, Rect::new at
195–202 and Env::new at 362–385. The three-line [K reproducer](repro/zero.lsrk)
and [Rust caller](repro/zero.rs) isolate this from the crate.

From the directory containing this file, in the lane environment,
run the following.

```bash
mkdir -p "$CARGO_TARGET_DIR/const-probe"
"$LASER" build repro/zero.lsrk --release --lean --emit-abi "$CARGO_TARGET_DIR/const-probe" --static-lib "$CARGO_TARGET_DIR/const-probe/libzero.a" --json
rustc --edition 2021 --crate-type lib repro/zero.rs --out-dir "$CARGO_TARGET_DIR/const-probe"
```

The build succeeded on 3214567e. Rust 1.100.1 rejected the call
with E0015. The host also owns std::sync::Mutex, std::env::var_os,
eprintln! and panic! for session coordination and diagnostics.


The disposable bridge for kernel/style/src/style/env.rs replaces
Rect::new and Env::new with runtime calls. Both Rust constructors
were const fn. The compiler-generated bindings are ordinary functions.
Rust cannot use them in a const context. The same restriction applies
to a single scalar export.

```text
@export_abi
fn ks_env_zero() -> u32:
	return 0
```

The joined library builds successfully. The generated Rust interface
for its real K constructor is

```rust
pub fn ks_env_new(top: u32, right: u32, bottom: u32, left: u32) -> Result<KsEnv, LaserError>
```

For the scalar case, save the K above as zero.lsrk and run
`laser build zero.lsrk --release --lean --emit-abi abi --static-lib abi/libzero.a --json`.
The build succeeds. The generated wrapper is an ordinary function.
Calling even its raw extern directly has the same limitation.

```rust
unsafe extern "C" { fn laser_ks_env_zero(out_ret: *mut u32) -> u32; }
const fn make(dst:*mut u32)->u32 { unsafe {laser_ks_env_zero(dst)} }
```

Running `rustc --edition 2021 --crate-type lib zero.rs` gives

```text
error[E0015]: cannot call non-const function `laser_ks_env_zero` in constant functions
 --> zero.rs:2:44
  |
2 | const fn make(dst:*mut u32)->u32 { unsafe {laser_ks_env_zero(dst)} }
  |                                            ^^^^^^^^^^^^^^^^^^^^^^
```

The reduced four-argument constructor call produced the same error.

```text
error[E0015]: cannot call non-const function `laser_ks_env_new` in constant functions
```

The two runtime calls remain in the adapter. A Rust consumer needing
constant construction would require a constant-capable binding or a
different caller. No matching const call sites were found in the
tested packages. This affects the Rust-facing interface only.

## Group ledger

The lead reconciled the line counts and removed cells.rs from the
waiting lists. The published K callbacks are now linked by the
group. NOTES.md records the remaining aggregate update. At
2eb275736a the parent group loader still expects storage/coverage.csv
to contain the twelve paths now present only in the parent ledger.
The group join materializes them in scratch from the parent file
and applies the original checks. No shared source is changed.

## Friction

Passing a NaN through float casts lost its payload. The generator
measured 0x7ff8000020000000 in Rust and 0x7ff8000000000000 in K.
I wrote `ks_env_widen(bits: u32) -> u64` to move the fraction by
29 bits and set the quiet bit. A payload-preserving conversion
for an explicitly requested IEEE bit result would simplify this.
The same input NaNs can give different results at two optimized
Rust addition sites. That observation is in research.md.

The focused test used `var out: FixedArray[u64,1]=fixed_new()`
and saw ``[LSR0002] expected binding name; found `out` ``.
Renaming the buffer to sample worked. The diagnostic would be
clearer if the first error named the reserved identifier.

The K header must carry offsets instead of slices for regions and
font data. I used `fn ks_env_read(e: KsEnv,words: Slice[u32],kind,edge: u32) -> u64`
and a checked table position. A lifetime-bound read-only view over the
same backing would let a caller pass a single snapshot to the reader.

K helpers returning no result still need an explicit result type.
`fn ks_env_with_segments(edit e: KsEnv,cols,rows: u32):` gave
`K line 1519: expected a function name and return type` in the
focused source. I wrote `-> unit:` and would prefer an omitted
return type to mean unit.

The first browser mutation forcing every byte to start a name made
no progress at delimiters. I added a check for `j<=i` before advancing.
A failed progress guarantee should identify the loop and cursor.
K's current runtime can spend minutes in a broken native test.

## Friction with shared records

An empty rectangle span in a focused K test ran into two errors.

```text
var z: FixedArray[KsRect,0]=fixed_new()
[LSR0102] FixedArray[T, N] requires positive integer length N <= 1048576
a.as_slice().take(0)
[LSR0107] unknown method `take` for this receiver
```

The test passes zero as the count to ks_env_detach and checks the
empty reset separately. The adapter can pass an empty Rust slice.
A zero-length read-only subspan of a typed record slice would let
the K test exercise the outer call directly.

```text
tracks[2].minimum=0xffffffff
K line 2489: use a simple index and bind the new field value before assignment
KsGridTracks(components: 0,lineNames: 0,css: 0,valid: 1,finite: 1)
[LSR0109] expected constructor field `finite`
[LSR0109] expected constructor field `valid`
```

The grid tests use a temporary record, set its field and store it
back. Direct field assignment through a constant index would make
the test clearer. I put the fields in declaration order. Named
arguments in caller order would avoid this failure.

One mixed-width equality in the cell probe also failed with

```text
[LSR0105] binary operands have different integer types: `u64` and `u32`
```

I compared the returned status word with `as_u64(cell)` instead of
the binary32 payload directly. The JSON diagnostic from laser check
gave a source span, which would also help in laser test output.

## Friction with shared projections

The test tried a 257-element KsRowValue array and a 256-element
borrow of it. The compiler reported the following.

```text
[LSR0107] unknown method `take` for this receiver
[LSR1003] local record arrays exceed 4096 bytes in this function (4112 requested, 4096 left)
[LSR1003] aliasing conflict on `mask`: cannot acquire Exclusive access while Shared lock (from 15966..15984) is active (Law 1)
```

I used a 256-entry array, a separate 255-entry test and a distinct
mask for the invalid row. A read-only prefix of a record slice and
a borrow that ends at its last use would support the original form.
