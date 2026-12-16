# Clips audit response

## Independent audit at aa4e82d684

**F1, Jacobi sign.** The [rotation oracle](oracle/rotations.rs) now
blends [1, 0, 0, 0] and [-1, 0, 0, 0] at equal unit weights. Rust returned
`3f7fffff 80000000 80000000 80000000`. The `theta_sign` mutation replaces
the sign-bit check with a comparison against zero. It fails the rotations
group because the last three words become positive zero.

**F2, packed search.** The [stock reader](oracle/packed.rs) supplies
eight samples of a 300,000-key linear channel. Tick i times seven has
value i. At position one the four words are `36124925 00000000 00000000
00000000`. [Native](oracle/generated.rs) and [Wasm](oracle/packed.mjs)
both pass the full buffer to gcx_curve_sample. A named word reader also
runs the same loop in [K replay](oracle/replay.lsrk) without a large local
array. The `request_cap` edit from 34 to 20 fails packed_large. Both audit
mutations failed their own groups under optimized native, ASan/UBSan
and Pilot, after both unmodified groups passed.

**F3, internal calls.** [The source gate](oracle/adapter/dispatch.py)
requires an empty interpolation module, no macro invocation in clip.rs
and direct forwarding from value_at, value_from and blend. Restoring
the Rust readers in a separate copy must fail. A second, independent
[probe](oracle/adapter/probe.rs) samples a named channel through Cursor.
The bypass check requires that exact test to pass, record the interpolation
call and then fail on a skipped gcx_interpolate. A public curves test can
no longer stand in for the internal reader. See `reader_control` and
`bypass` in [evidence](evidence.json).

**Stock failures and dependencies.** [The control](oracle/controls.py)
compares each suite against an untouched reference, including the Bun
diagnostic and both sides of Belfry's load report. Both required packages
must pass outright for rung 3. The two additional dependency failures
remain visible with their original Cargo codes. Data types and codec
and the two shader sources were refreshed from the merged providers.
The three base files match snapshot 007. Rust still owns the coordinate
spill buffer, the Data derive for motion and typed diagnostics.

## Earlier reviews

The [ledger](coverage.csv) still counts
only curves and interpolation as complete. Motion remains partial
because the integrated build retains Rust Data reflection, field
serialization and conversion of the selected error to a Fragment.

### Rotation mean

- **F1 / A2** — The old rotations did not distinguish a cross-term cutoff
  of 1e-6 from 1e-12. The replay now tests the adjacent binary64 words
  below, at and above 1e-12 with unit trace, checking the matrix change.
  The public reader also blends 128 seeded triples of unit quaternions.
  The check seeds both the widened cutoff and a strict comparison.
- **F2 / M2 / M13 / P1** — The first record uses the review's three
  decimal inputs, normalized using the pinned Rust Quat. It stores all
  input and output words. The two- and three-sweep edits must each fail
  the rotations group. After the unchanged Rust tests, a supplemental
  test runs the public adapter against the recorded answers and repeats
  with an actual two-sweep K archive. The latter must fail.
- **F3 / M15 / P2** — The rotation group includes the reported near tie
  with components 0x3f7ffffb and 0x3a449ba6, an exact tie and inputs
  bracketing the relative 0.001 cutoff. Widening it to 0.002 must fail.
  Both readers return 3f34f30d 00000000 00000000 3f3516d7 on the
  reported pair.

On this host the printed three-rotation input gives 3f625b63 3ec29e62
be08163d be7262b5 in both unmodified Rust and K. Each component differs
by one last bit from the words in the Linux report. The report does
not include the normalized input bits. The check uses the locally
regenerated Rust answer and requires exact equality, with no tolerance.
See [inputs](oracle/rotations.rs) and [replay](oracle/replay.lsrk).

## Spring boundaries

**F5 / A7 / A9 / A11** — The check extracts the exact series, fract and
turned functions from Rust for the oracle only. [Motion cases](oracle/motion_edges.rs)
compare both series in binary64 through the predecessor of 0.5, and
turn reduction at exponents 946 through 949 with full-width ticks.
Truncating the series or delaying the wide product must fail. The public
spring replay tests both signs of a one-tick phase difference and the
adjacent binary32 values at a distance of 2^54 ticks. Folding a unit
phase into that rounded clock loses the fractional turn and fails the
test. These checks avoid relying on the last binary32 conversion to
expose every intermediate change.

## Additional checks

The [generated spring reader](oracle/generated.rs) compares record
admission and every round-tripped byte, including NaN payloads. The
[indexed reader check](oracle/indexed_generated.rs) compares admission
of a mutated one-node model with the Rust asset reader at zero frames.
The indexed example still uses a separate join. The independent indexed
crate is outside this ledger. Both generated runs use one million inputs.
The public sample table remains an independent digest over the complete
Rust word stream.

The updated base files match snapshot 007. The check records the compiler
pin from the environment. The [evidence](evidence.json) separates original
test results from the early-return experiments and the supplemental sweep
test. The [survivor table](mutation-survivors.tsv) explains every accepted
edit in the per-file samples.
