# Response to the second canvas audit

The second audit (`AUDIT.md`, revision 03cc7428, compiler 335a4d45)
refuted canvas on F1 alone and listed three unguarded behaviours (F2)
and 31 sites caught only by the supplemental probe (F3). The check now
runs on compiler update 7 (3214567e). Counts below come from the run
recorded in [evidence.json](evidence.json).

## F1. Fields of 2^32 bytes and more

A K slice length is a u32, so a binding given 2^32 bytes returned
`OverflowTrap` and the adapter panicked where Rust answers. The limit
and a reproducer are in the lane's `BLOCKERS.md`.

- `list::draws_text`, `check` and `records`: a list of more than 1 MiB
  goes to K one window at a time (`window.lsrk`, `canvas_window`). K
  keeps the absolute offset as a u64, reports diagnostics with it and
  returns the next record's offset. A record longer than its window is
  checked from its first 72 operand bytes, which hold every fixed-arity
  check, and `canvas_finite_window` scans the rest in 1 MiB parts.
  `Record::len`, `at` and `operands` read the operands in 1 MiB parts.
- `seam::reply` and `base64_decode`: a field over 16 KiB goes to K in
  parts (`stream.lsrk`, `canvas_reply_part`, `canvas_b64_part`). The
  reply reader keeps 12 bytes of lookahead so no escape, surrogate pair
  or keyword is split, and returns events. The adapter keeps fragments
  and decodes each list after its array closes, as Rust parses the whole
  array first.

Checks that cover it:

- `port_contract::four_gib` builds a sparse 2^32-byte buffer and
  compares `draws_text`, `records`, `check` and `reply` on 2^32 zero
  bytes, then a list holding one LineDash record of 2^29 operands
  (count, `len`, last operand, text scan), a FillText record after it,
  and an unknown opcode at byte 4294967312. The expected line comes from
  the stock crate (`check contracts`) in the same run.
  `port_contract::large_bad_digit` decodes 2^32 NUL bytes as base64.
  `port_contract::split_buffers` crosses the 1 MiB and 16 KiB boundaries
  with valid and failing records, stray `=` and late syntax errors.
- The K replay runs the window and part readers on every `scan`, `list`,
  `reply` and `base64` vector: lists in windows of 80 and 96 bytes,
  replies in parts of 12 to 23 bytes and base64 in parts of 1 to 8 bytes.
  New list vectors put records longer than a window (LineDash,
  PutImageData, Font, FillText, Image) before valid, failing and
  unknown records, under a wrong magic number and cut at four places.
- Private tests check the ABI guards of the three entry points.

Still a limit, stated in the rows of `list.rs`, `font.rs` and
`context/text.rs`: a font, family, CSS length, spacing or text string,
and a list given to `describe`, `Writer::op` or `text_operands`, of 2^32
bytes or more. Adapter buffers that double now stop at `u32::MAX` and
panic with "output reaches the 2^32-1 element K slice limit".

## F2. Unguarded behaviours

Each deciding input is now a vector, on both sides of the boundary, and
each audited mutation is a named mutation that must fail a replay test:

| Mutation | Vectors | Replay family |
|---|---|---|
| `n_weight_lo` (`css.lsrk`, weight 1) | `0.999`, `1`, `1.001`, `1000`, `1001` before `10px a` | font |
| `n_hex_plus` (`seam.lsrk`, `+` after the first digit) | `\u+041`, `\u1+23`, `\u12+3`, `\u123+`, `\u1234` | reply |
| `n_list_neg` (`list.lsrk`, ShadowBlur 0) | ShadowBlur -5e-324, -0, 0, 5e-324 | list |

## F3. Sites caught only by the supplemental probe

`oracle/regressions.rs` holds seven groups of observations of the public
API: cause flags and messages, metrics and opcodes, the seal limit, the
image lifecycle, path cloning, split buffers and 4 GiB inputs. The check
runs them on the stock crate (`check contracts`) and, as
`port_contract::*` tests, in the overlaid crate, and compares each group
separately. For the sites the audit found without a value witness, the
seeded bypass no longer returns an ABI error that the adapter's `unwrap`
turns into a panic. It returns a wrong value of the right type after the
call (`oracle/trace.py`), so the failing test shows the value is
compared. The verifier tries the original tests first, then the contract
tests, then the probe. `supplemental_only_sites` in the evidence lists the
sites that only the probe catches.

## Mutation sweep

`kmutate` ran on every fault of `window.lsrk` and `stream.lsrk`, and on
every condition and arithmetic fault of `list.lsrk`, `css.lsrk` and
`seam.lsrk`, with `oracle/mutate.py` as the command (join, then the
replay families of the file plus its private tests, three arms).
[oracle/kmutate.tsv](oracle/kmutate.tsv) records each file's counts with
the compiler pin. Each survivor has a vector or test, or a line in
[mutation-survivors.tsv](mutation-survivors.tsv). Files whose text did
not change keep their earlier sample with its pin.

## Other items from the review list

- Vendored base: every file in `vendor/base` and `vendor/libm` equals
  snapshot 007, the newest. `oracle/snapshot.py` compares contents with
  the newest snapshot directory and fails on any difference; it no longer
  reads the `snapshot` marker. `STALE-BASE.tsv` (04:58) predates the
  refresh.
- `check.sh` takes `LASER`, `RUST_TREE` (or `EXACT3_BASE`),
  `CARGO_TARGET_DIR`, `LASER_CACHE_DIR` and `K_PIN` from the environment
  and names no lane or absolute path. `check.sh build` needs no Rust tree.
- Each `laser test` call names one file, and the check stops on its exit
  status under `set -o pipefail` (update 7 exits 1 on a failed test or an
  entry error).

# Response to the first canvas audit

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
