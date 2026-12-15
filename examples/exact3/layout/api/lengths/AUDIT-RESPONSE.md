# Lengths audit response

The independent Linux run confirmed K ownership and rung 3 for all five
assigned files. It found two gaps in the check and one documentation
omission. It reported no incorrect K result. The production functions,
seven-word expression layout and shared declarations are unchanged.

## Finding 1 · Generated parser inputs (R11)

The default `./check.sh` now builds [parser.rs](oracle/parser.rs) against
the unmodified release crate and the native binding from this K build.
The generator uses seed `62e0423d71caa915`. It composes signs, empty and
long digit runs, decimal points, zeros, both exponent markers, integer
boundaries, malformed exponents, whitespace, controls and non-ASCII text.
It passes the complete input to `la_lengths_parse` without the packed
fixture's 256-byte temporary. The first discrepancy prints the input,
seed, case number and both results. An unexpected K trap also fails.

The comparison reads all three words of Rust's parsed value, including
the stored exponent. It distinguishes the public error strings
`percentage exponent`, `percentage number` and `percentage precision`.
The output words must be cleared on failure. The sweep also inserts each
possible byte between two digits. The 128 invalid UTF-8 sequences cannot
be Rust strings, so they count only as K rejection checks.

See `rung2.parser` in [evidence.json](evidence.json) for the measured
counts. This check supplements the packed vectors on all three K arms
and Wasm. The million generated strings run on native K.

## Finding 2 · Compiler identity (R3)

[run_lengths.py](oracle/run_lengths.py) now takes the commit from
`K_PIN` or, when absent, `LASER_PIN`. The default check rejects missing
or malformed pins. It never consults the rollout sidecar or the caller's
Git revision. A separate SHA-256 comparison reads the compiler executable
again at the end to detect replacement during the run. The Rust version
comes from `rustc --version`.

A scratch test with a conflicting sidecar and alias selected K_PIN.
Removing K_PIN selected the alias. Removing both raised ValueError.
The clean rerun used a Git archive, fresh build and compiler cache
directories, an explicit RUST_TREE and no LANE_ROOT or KPORT.

## Documentation · NaNs (R4)

The [README](README.md#verification-boundary) now explains comparison by
NaN class. Other floating outputs are checked by bits, including signed
zero. The gate retains both platform and libm results for the four
signed-zero folds.

## Runtime and boundaries (R5, R9, R10, R12)

The check runs [bypass.rs](oracle/bypass.rs) against stock Rust, then
against a separate copy of the real adapter. The intact copy must match.
The negative controls skip `la_lengths_parse` and `la_lengths_probe`
one at a time. Each must reach its injected return and produce a
different public answer. The driver checks the list of binding names so
a new call cannot silently escape this test. The normal adapter and
unmodified Rust suites have no fault hooks. No serde derives, platform
services or Rust implementation of the percentage grammar enter the
adapter. Rust retains API containers, test callbacks and formatting.

The auditor rejected all 21 behavior-changing faults. Its remaining
mutation M17 shortens the host loop by one iteration. Requests 5 and 6
require a definite second axis. Request 8 requires the opposite. Seven
non-terminal replies suffice, and the final call outside the loop can
return the answer. The existing host cases exercise the seven-reply path.
See [mutation-survivors.tsv](mutation-survivors.tsv).

A new kmutate run with seed 3 across all five implementation files found
four more test gaps. The gate now permanently seeds each change.

| Previously accepted change | New check |
|---|---|
| Treat the unsigned magnitude 2^63 as a signed value | Three stock `sum_against` vectors use remainders 2^63 − 1, 2^63 and 2^63 + 1 with denominator 10^19. |
| Drop the 129-node validation guard | `test_la_lengths_binary_limit` checks type error precedence at 129 and malformed input at 130. |
| Propagate NaN only when both operands are NaN | `test_la_lengths_nan_operands` checks each operand separately, both together and two finite inputs for min and max. |
| Mark the value of a missing calculation ID present | `test_la_lengths_bad_id` checks absence and the raw zero payload for both an invalid ID and a short loan. |

## Coverage (R6)

The repository-wide coverage scan found each of the five assigned Rust
paths once. All remain complete at rung 3, totaling 1,342 lines under
the lead's convention. There are no partial or untouched rows. All six
vendored files match base snapshot 005. The lead's aspect-ratio transfer
operation is outside the lengths call graph. This lane claims no
independent-review rung or whole-crate replacement.

## Verified rerun

The first clean run reached the new bypass check and failed because
Python resolved the lead's same-named module. The local package marker
isolates the two adapters. The complete rerun from a fresh archive of
374d95bea exited successfully with compiler 2f0700f0 and rustc 1.100.1
on macOS arm64. The evidence records the full pin and executable hash.

| Check | Observed result |
|---|---|
| Native64 and wasm32 Lean release builds | 1,075 approved and 607 residual per target |
| Stock and traced Rust suites | 112 passed each, 1,277 calls recorded |
| Three-arm replay and Wasm | 2,123 vectors matched, 111 batches and 16 private tests passed on all three arms |
| Parser | 1,000,128 comparisons, zero mismatches, 128 additional malformed byte sequences rejected |
| Selected mutations | 82 vector mismatches and 9 private-test failures, all 91 refused |
| Seed 3 exploration | 190 of 196 refused, including two bounded execution checks. All six survivors equivalent |
| Adapted Rust suites | 112 exact-layout and 67 exact-layout-flex passed, zero ignored |
| Bypass controls | Intact result matched Rust, both early returns detected |

The parser accepted 373,154 strings. It matched Rust's 336,464 exponent,
144,176 number and 146,334 precision errors. Of the comparisons, 160,673
used inputs longer than 256 bytes. A scratch exponent-limit mutation
caused the sweep to print its first difference at case 5. The script's
provenance, the comparison results and the four new mutation witnesses
are in [evidence.json](evidence.json).
