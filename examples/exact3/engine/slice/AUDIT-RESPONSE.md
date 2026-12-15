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
without a high-word error length, so the test now uses both. The last three
rows in oracle/mutations.tsv apply S3, S5 and S6 directly.

## Remaining scope

The outcome tests reach the real worker through the overlay. The source
row stays partial. Rust still materializes the typed step, runs parts of
the generic engine loop and owns the external capabilities. A known
noncapturing K function cannot represent an arbitrary Engine implementation
and its associated type. Loan sizes and the error boundary are in README.md.
