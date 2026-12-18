# Fern texture pyramid

Use pyramid.lsrk for the ordinary build. The exports are fern_make and
fern_read. All levels are contiguous, row-major u32 arrays in increasing
order. In units of w*h/256 words their lengths are 64,16,4,1 and their
starts are 0,64,80,84. Read computes that offset by subtracting a shifted
85 from 85. Failed dimensions or lengths return before the first write.
The u64 shape product is exact for u32 factors. Coordinate checks in read
also exclude zero dimensions.

Each shrink step consumes two rows and writes one. The bounds imply a
positive output width below 2^27, so four times this width fits. At
each level the previous slice has exactly four times the next length.
The advancing cut splits consecutive disjoint levels. No heap or workspace
is needed. The linked make in my C test had a 144-byte stack frame.

For each channel let r be the sum of its four two-bit residues. It ranges
from 0 to 12, so all four residue sums plus a bottom bias of two fit in
separate bytes. Adding four whole-word right shifts keeps the quotients
and leaves each upper r scaled by 64 in the preceding byte. Adding
(r&2)-(r&1) at that scale changes r to 4*floor((r+2)/4), by its four
residues modulo four. For the lowest byte the shifts discarded r entirely,
so add (r+2)>>2 there. The final sum of per-channel averages fits u32
even if a partial subtraction wraps. Every level performs this separately.

## Reproduce from this directory

Use a fresh output directory name for each build. build.sh supplies the
frozen binaries, private cache and temporary directory, release, ABI,
library and prefix flags. test.sh compiles only the independent C harness
and links the archive. These commands also work with "native" in place
of "repeat" when the destination is fresh.

    export TMPDIR=$PWD LASER_CACHE_DIR=$PWD/cache
    export LASER_LEAN_CHECK=$PWD/../freeze/laser-lean-check
    K=$PWD/../freeze/laser
    sh build.sh repeat
    sh test.sh repeat 3
    "$K" verify pyramid.lsrk --explain
    python3 cases.py > cases
    for m in row row8; do
      "$K" query region pyramid.lsrk "$m.lsrm" --value-input > "$m.question.lean"
      "$K" test-region pyramid.lsrk "$m.lsrm" --replay cases --exact-body
    done

## Evidence and limits

- build.log, verify.log and test.log cover the final release. Lean approved
  22/32 CheckIr sites. Ten residual sites include slice bounds and private
  call preconditions outside the row. All four no_alloc checks passed.
  The row had all ten checks deleted. There is no universal proof of
  numerical equivalence, termination, ABI, hardware or native lowering.
- test.c compared all pixels and direct storage against bytewise arithmetic
  across random, extremal, patterned and low-bit inputs, shifted buffers,
  odd final widths, all timed sizes, invalid dimensions including overflow,
  length mismatches, out-of-range reads, canaries and no-write rejections.
  Local timings are exploratory only. Each pair is make then make plus
  64 precomputed reads in ns, in brief order. No Rust was inspected or timed.
- native/linked.s shows the ordinary make inlined all four levels, each
  with two LD2.4S streams and USRA.4S accumulation. Four- and eight-output
  direct NEON alternatives row.lsrm and row8.lsrm are test-only. Both
  passed 84 independent cases with 31 and 41 body words respectively
  unchanged at the test link. See row.log and row8.log. Neither gets
  selected by this release. Value queries emit proof questions only.
- Separate 16-bit accumulators, explicit bytes and manual source unrolls
  cost more in local trials. A nested blocks loop failed the Lean cutpoint
  gate. A private row with two advancing indices passed and vectorized.
  Keeping the pixel calculation in a helper blocked the edit value query.
  Inlining it fixed that. The whole shrink caller remains outside the
  direct guarded-caller query. A 4/2/1 mixed tail in mixed-rejected.lsrm
  failed exact execution admission on hardware case 4. The retained
  schedules have a single-pixel tail.
