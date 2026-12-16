# Independent audit response

The audit confirmed both source rows at rung 2 and found a gap in the
evidence for one comparison. It reported no incorrect unmodified answer.
The production K guard already matches the Rust equality test.

## F1 and mutation M9

[observed] The new Rust harvest calls `Hooks::finish_adoption` directly
at mask `0x241e8f8a699`, presses false, with `truee`. Its result is
`controlActivate();` (18 bytes). The mutation `refused.len>=4` selects
the 59-byte cold-model branch. Its new one-case replay exited 1 and
reported a false result on native O3, ASan/UBSan and Pilot. The driver
requires a completed entry and three false results. A build rejection,
trap, timeout or missing test cannot satisfy this check.

The 144 rows in `oracle/adoption.tsv` cover empty, shorter, exact,
equal-length unequal, longer, embedded NUL and multibyte inputs, both
presses values and both retirement outcomes. They supplement the earlier
seven direct retirement rows. `./check.sh differential` regenerates
the rows, checks them on all three arms and Wasm, and seeds M9 on every
run. The native generator also compares both operations in both builds.

## Mutation evidence

[observed] The fresh campaign runs 40 faults against hooks.lsrk.
The sole survivor, changing the invalid-operation guard to include 9,
cannot change an answer because operation 9 already returned. See
`mutation-survivors.tsv`. The placement literal entry there belongs
to the previous compiler's campaign. No historical refusal contributes
to the current count.

Each trial builds from its own joined copy. It runs the committed cases
and private tests and compares early activation, restoration and dispatch
against seeded Rust answers on 8,192 masks. New capacity tests stop a
boot or markup draft at every shorter positive length. The expensive
native generator runs once in the differential, separately from the
mutation trials. The eight unchanged campaigns remain historical per
the compiler update instructions.

## Other audit questions

* The 31 binding controls still short-circuit one entry each. The new
  `oracle/bridge.py` extracts the adapter entry list and builds a second
  family of 32 binaries. Each calls K and substitutes one stock return.
  The fixture first requires the normal result to equal Rust. It then
  changes the K result just after the foreign call and requires the
  adapter result to change. It checks the particular assertion for each
  negative binary. This catches a discarded result despite a valid trace.
* `oracle/adapter/emission.rs` now clamps growth to u32::MAX, checks the
  terminal case and reserves storage fallibly. `oracle/bridge.rs` probes
  both sides of 2 GiB, the final byte, an actual retry and 33 placements
  of a forced window boundary. See the README for limits of packed inputs.
* The parser generator compares ordered expansion, runtime assembly,
  ambiguous anchors, error text, markup, ownership, payload and removal.
  It checks malformed bytes outside the Rust string domain separately.
  The adapter uses no serde decoding. No returned float is compared by
  representation. The owner driver includes NaNs and both signed zeros
  as bytecode operands. The operations under test have no Rust
  overflow-check configuration switch.
* The standalone join checks base text against the newest snapshot by
  content and reports the matching snapshot. It also checks all four
  plan files. The current files matched without a vendor change.
* The full check compares fresh stock and adapter targets, including
  the dependent, by name and counts. It records upstream failures
  separately from the stock comparison. The earlier retry file is
  historical context only.

## Follow-up on both partial tests

The status of all six rows agrees with the audit. A repository-wide
search found one coverage row for each of the six paths.

* `form.rs` still passes five cases. Two release assertions and the
  Chromium wrapper stop at 9,664 script bytes against an 8,909-byte cap.
  The unchanged retained helper still panics at line 205 on both sides.
  It expects a newline where the actual fixture has a colon. A separate
  current-grammar test publishes both 8 and 64 retained values with and
  without the slice helper. All 20 supplemental pages match, including
  the four new ones.
* `control_differential.rs` runs publication, runner replay and rebuild
  on both sides. The supplementary driver now uses the upstream singles,
  pairs, interruption families and six seeded schedules as well as the
  mixed sequences. Its 8,682 synthetic traces yielded 25,856 frames and
  720 unique rebuilds. All 3,837 compared files matched, including eight
  publication refusals. The offline runner cannot start the loopback
  host required by the hourly browser driver. Native event payloads and
  browser frames remain unverified.

The original 13 hook tests, root submit and the publication exchange
passed through the adapter. Both sides accepted 342 of 344 original
publications and matched all 927 files. The new probes supplement the
original tests without editing their sources or changing a byte limit.

## Final comparison

[observed] All phases ran on compiler 3214567e. The fresh stock
comparison passed. All 88 web targets agreed, with 1,038 passes,
46 failures and 250 ignored cases per build. Both dependent runs
had 85 passes, six failures and 21 ignored cases. Rung 3 remains
blocked. See `evidence.json` for the failure names, return codes,
commands, traces, generated counts and linked object digests.
