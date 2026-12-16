# Slice audit response

## S-1. Snapshot and parser

The check now verifies the vendored reader and all four other base files
against snapshot 007. The event layout is still 16 words. The Rust
differential in oracle/generated.rs exercises both signs of overflowing
float literals, signed zero, NaNs, and conflicting dotted and header
extensions. The pinned toml crate accepts explicit inf but
refuses decimal 1e400. An initial generator assumed both parsed. The
corrected comparison requires the refusal in that case. Only NaN sign and payload are ignored at a known float slot.
The K-only command builds the committed sources with no reference tree.

## S-2. Integration under load

The copied workspace runs the original slice and worker tests with
one test thread. This removes competition between tests in the worker
binary. Neither the worker deadline nor its assertion changed. There is
no retry on failure. A busy system can still miss a wall-clock deadline.
The bypass checks in oracle/adapter/integrate.py also exercise the
worker and report paths with individual K calls disabled.

## S-3. Report and refusal guards

The stock Report has 100 outcomes with failures at 9, 10, 99 and 100.
The committed vectors compare each prefixed message byte for byte. The
private test test_slice_bad_pair_headers rejects truncated length words
in either position and invalid and incomplete UTF-8 in the failure name.
An initial check let the audit's greater-than mutation survive with an
invalid lead alone. An incomplete sequence returns the valid prefix length
without a high-word error length, so the test now uses both. The
rows in oracle/mutations.tsv include S3, S5 and S6 directly.

## Remaining scope

The outcome tests reach the real worker through the overlay. The source
row stays partial. Rust still materializes the typed step, runs parts of
the generic engine loop and owns the external capabilities. A known
noncapturing K function cannot represent an arbitrary Engine implementation
and its associated type. Loan sizes and the error boundary are in README.md.

## S-4. Decimal boundary

The first divisor in slice_message is 1,000,000,000. The new private
case test_slice_ten_digit_steps checks the complete step prefix at
999,999,999, 1,000,000,000 and u32::MAX. The SM4 mutation changes that
divisor to 100,000,000. The prefix check can exercise those values
without constructing a report with a billion outcomes.

## Integration controls

The clean driver now runs the worker before the long mutation phase.
The original skip checks remain. A separate control build includes
a stock driver and the original outcome bodies. Each of four entries
must detect a damaged K result. Substituting the corresponding Rust
body must make that detection fail. The control checks that the selected
body actually ran. These stock bodies never appear in the measured
overlay. Worker tests use one thread in the control build too.

## Replaying the evidence

The full command checks the compiler identity and the path, completion
status, test names and counts in the version 2 report. A timeout or
entry error cannot count as a rejected mutant. Each adapter caps
estimates and geometric growth at u32::MAX before borrowing storage.
The public bridge still needs each packed loan to fit a u32 length.

oracle/sweep-inputs.json records two historical inputs. Each key is the
compiler revision. The replay digest is SHA-256 over the compact JSON
array of the revision and the path-to-SHA-256 map, with sorted keys.
The map covers the implementations, vendors, vectors, tests and replay
code. The other map gives the SHA-256 of each raw sample. The earlier
inputs are in commit cdea6a9d7c. The new samples used the K and replay
inputs in 22c45d9e45. Later tests of remaining changes are identified
in oracle/rechecks.tsv. The check never uses cached samples to skip
its own mutation list.

## Results

All 310 cases passed on each arm and Wasm. The 42 listed faults were
refused, including SM4. The document comparison matched on 1,000,013
inputs. The unchanged slice and worker suites passed 5 and 41 tests,
and all four early returns and four stock-body substitutions were
detected. The fresh outcome sweep rejected all 40 sampled mutations.
