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
