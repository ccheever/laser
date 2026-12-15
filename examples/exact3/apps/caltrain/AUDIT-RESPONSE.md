# Caltrain audit response

## C6 · empty revisions

A revision request returns an acknowledgment request only when a revision exists. The adapter suite already caught an acknowledgment after an empty result. The new `test_cal_revision_completion` exercises results 0, 1 and 2 and checks the next state. The full check now seeds the broadened success condition in K.

## G2 · selective fallback

The generated harness compares each valid input through the actual platform adapter with the Rust platform and checks the number of completed K calls for that measurement. Raw K oracle calls occur outside the observation. The negative control serves the MinContent branch from Rust. Equality must pass and the missing call must fail. Skipping an entire entry remains a separate check.

## Long text and limits

The audit inferred that joining runs into one ABI slice could overflow its 32-bit length. Rust now lends each run in UTF-8 regions of at most 64 KiB. K carries the widest line, completed lines and column in three 64-bit words. The adapter keeps the first run's style, including an empty first run. The new tests cover a split near a four-byte character, three loans for one run, line wraps across loans, invalid continuation bytes, undersized state and arithmetic limits. `test_cal_wide_counts` starts at 2³² − 1 and advances both width and completed lines through 2³². It uses synthetic state. No 4 GiB string was allocated.

[The generator](oracle/generated.rs) checks both measurement entries against the same seeded corpus. It checks refusals and compares NaNs by class and other metrics by bits. [Coverage](coverage.csv) stays at rung 2 because no dependent exists. The source constant has no mutation sites. See the [implementation sample](oracle/kmutate.tsv).
