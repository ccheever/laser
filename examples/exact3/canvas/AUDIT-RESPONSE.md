# Response to the independent canvas audit

Run `bash check.sh` as described in the [README](README.md).
The current check uses compiler update 5 and Exact3 fa6a2bcc.
[evidence.json](evidence.json) records both pins.

## F1. Require a failing test for each bypass

The old verifier accepted a missing trace after an early return.
The new verifier records all tests that reached each site during a
successful run. It reruns them individually with the skip enabled.
A witness must execute the fault, fail by name in the Rust test harness,
produce a failed test summary and exit unsuccessfully. Missing calls in
the unmodified run still fail the manifest check. If all reached tests
pass with the skip, the check stops with `UNDETECTED BYPASS`.

## F2. Separate original and supplemental tests

The verifier tries original witnesses first. For every site,
`rungs.3.bypass_faults` in [the evidence](evidence.json) records the
failed test, origin and exit status. The full list of sites that need
a supplemental comparison is in `supplemental_only_sites`. Only
`original_passed` counts original tests alone. The probes compare
answers against the pinned Rust code. They do not change any original
test file or extend what those original tests assert.

All 95 skips produced a named failure and exit 101. Original tests
caught 67. The other 28 include the 27 sites identified in F2 and the
new Path2D error formatter. The clean runs passed 26 original crate
tests, one supplemental comparison and 32 dependent tests.

## F3. Check the three surviving mutations

- `a1_move_count` changes the move threshold. The outline replay now
  reads the result of a move after one, two and three points.
- `a6_formfeed` drops form feed from whitespace. Replay includes all
  three reported positions and the adjacent invalid vertical tab.
  The seeded reply generator exercises both bytes too.
- `a7_descent` changes the estimated descent factor. Twelve
  `estimate_raw` vectors compare every raw field of the Rust estimator,
  including descent, at four sizes with empty, ASCII and Unicode text.

Each named mutation has to fail a replay test in `check.sh`.

The additional sampler exposed an unchecked detached paint operand.
`test_canvas_private_detached_paint` checks the operation, operand
count and rule bits for fill and clip, and the empty stroke operands.
The `path-rule` mutation drops the rule. Repeating the sample after
adding this test rejected all 12 Path2D mutations.

## F4. Refresh the color dependency

The color and numeric sources in `vendor/color` match the selected files
in the merged color port at 49a000de2. This includes transfer NaN guards
and the right-hand tie rule. Both color readers have generated comparisons.
The K source takes the same tie rule on every host. The Linux run cannot
establish the signed-zero behavior of the macOS Rust implementation.

## Further work on partial rows

`canvas_path_error` formats Path2D exception names and messages in K.
Replay checks short and exact buffers. The overlay checks public errors.
The two named path-error mutations change the radius slot and the count.

## Current mutation sample

The [file-by-file sampler](oracle/kmutate.tsv) tried 248 faults across
25 files. It refused 240 with zero timeouts. The 8 surviving changes
have [equivalence explanations](mutation-survivors.tsv). The sample
spanned compiler updates 4 and 5. The full check, including the named
faults and Rust comparison, ran on update 5.

# Earlier audit

The following describes the earlier fixes and measurements.
The F1 and F2 checks above supersede the old skip checks.

## C1. Public font sizes

The old serializer assumed that a font came from the CSS parser, although
callers can set any binary64 size. The Rust vectors landed first in
4d87bc195. The combined font and spacing replay failed two of three tests
on all native arms. `canvas_size_string` now calls `num_js` on the size
bits, matching the original public serializer. The seven `public_font`
vectors cover −10, NaN, negative infinity, negative zero, positive infinity,
the negative maximum finite value and the least negative subnormal by
magnitude. The overlay probe compares the three reported cases directly.

## C2. Spacing longer than 64 bytes

The unit suffix can include exponent digits. The adapter now reserves
the input length plus 32 bytes for the canonical number. The same initial
failing replay included the reported `1e` followed by 65 zeros and `px`.
`oracle/fonts.rs` also generates 64, 65 and 512 byte cases. The corrected
focused suite passed 16 of 16. The integration probe reads the public
getter after setting the reported value. The generated check starts
with a nondefault value so a rejected setter must leave it intact.

## C3. Shared math and the reference

Removed the two private math files under `vendor/color`. The color entry
points in `color.lsrk` call snapshot 006 implementations for power,
exponential, logarithm, cube root, atan2 and paired sine and cosine.
`oracle/snapshot.py` compares every vendored base and libm source byte
for byte with the published files in both build modes.

The pinned Rust exact-color already calls `libm` 0.2.16 directly.
`oracle/workspace.py` checks its dependency and both source modules for
platform calls. The platform substitutions cover the recorder, geometry
and path modules. Evidence groups platform differences by operation over
the vector harvest and generated checks. K is compared with the libm
reference. Color parsing also runs in both ordinary and exact-alpha modes.

## C4. Adapter bypass

`oracle/probe.rs` compares the original API and the overlay on cause
membership, the list sizes after 26,216 rectangles, invalid and valid
repetition, base64, seam replies and the font cases above. It also
exercises image drawing, pattern transforms, path append, list diagnostics
and text measurement. The original test files stay unchanged.

`oracle/trace.py` requires successful K calls at all 94 pinned sites in
`oracle/entries.txt`. It reruns a real test for each with an early return
at that site. This covers `canvas_causes_has`, `canvas_seal_before`,
`canvas_repetition` and both seam entries. Restoring the Rust seam leaves
two missing sites even if the values agree. The trace is test-only.
F1 now requires an actual failed test for each executed skip.

## C5. Wrapped object ID

`test_canvas_private_pattern_id` checks the last two u32 inputs, including
the widened 4294967296 result. The named `c_wrap` mutation must fail a
test. The private suite also tests the sixth pattern coefficient.
The separate sampler covered 25 local implementation and data files.
It seeded 248 faults, with 239 refusals and nine equivalent survivors.
See [the samples](oracle/kmutate.tsv) and [the reasons](mutation-survivors.tsv).
The final runs include new payload, pattern, draw arity, signed zero
and pixel destination tests.

## C6. Generated inputs

`oracle/grammar.rs` runs a million seeded cases each for base64, seam
replies, length, spacing, font parsing, both color parsers, SVG path data,
record indexing, list validation and text detection. It checks refusal
messages, ID updates and serialized bytes as applicable. The original
4,096 text scans still run. See [evidence.json](evidence.json) for the
measured counts. Sampling does not establish equivalence on all inputs.

## Remaining ownership

The font and text rows return to complete at rung 3. The context, image,
library and path rows remain partial for Rust live state, provider and
handle lifecycle, shared color linkage, and snapshots.
The recorder test file still has incomplete replay. See [coverage.csv](coverage.csv).
