# Response to the independent canvas audit

Run `bash check.sh` in this directory with the environment in the
[README](README.md). The compiler pin for this run starts with 2f0700f0.
The reference is Exact3 fa6a2bcc. The coordinator owns the follow-up verdict.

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
Each seeded skip must execute and fail the normal call requirement.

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
handle lifecycle, shared color linkage, snapshots and exception formatting.
The recorder test file still has incomplete replay. See [coverage.csv](coverage.csv).
