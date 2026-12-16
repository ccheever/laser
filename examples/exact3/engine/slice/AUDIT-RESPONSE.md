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

## Third audit

### A-1. Missing Wasm linker

The driver builds the final Wasm suite after generation, integration
and mutation verification. The final link remains mandatory. The
evidence writer runs on failure too. A deliberately failed link in the
Slice driver exited 1 with 1,000,013 comparisons, four stock bypass
refusals and all 42 named fault witnesses still in the report. All
three ordinary checks completed the link and executed every Wasm case.

### A-3. Differential and integration evidence

The pinned generator matched Rust on 1,000,013 documents. The overlay
replayed 290 vectors and passed five crate and 41 worker tests. Four
early returns and four stock substitutions were detected. The audit's
own differential targeted slice_message. Our document count measures
the TOML projection. The fixed response tests cover message formatting
and the field probes now exercise actual multi-window payloads.

### Large fields

The overlay uses field handles for Outcome names, expectations, failure
sites and explanations. Equal single sites share an identity after K
compares bounded byte windows. K selects the status, formats the report
and copies or quotes each piece via slice_part. The TOML input, typed
event graph, packed list of handles and report index still have u32
limits. The engine and typed conversion boundaries remain partial.

oracle/loans.rs checks split scalars, escapes and literal handle-shaped
data. oracle/large.rs exercised 4,294,967,309 input bytes. The complete
payload matched, with the output size and peak RSS in oracle/large.json.
A whole structural frame still has to fit the K ABI.

### Replay and mutation evidence

The full check passed 290 Rust vectors and 21 additional cases on
each of the three arms and all 311 in Wasm. The runtime probe entered
all 37 local implementation functions. The named list refused
42 changes at the current pin. The compiler, joined suite, tests,
scripts and individual refusal witnesses are in oracle/faults.json.
The separate sampled runs retain their original pins and hashes in
oracle/sweep-inputs.json. Only the edited implementations were sampled
again, with a fixed-vector fast stage, two jobs and at most 40 faults.
oracle/rechecks.tsv lists follow-up tests and equivalent changes.
