# Response to the independent observation audit

## Second audit on Laser 9d7587d8

### Gap D. Replay boundaries

The one-field record now has zero, one and two values on both read
paths. The enum cases include shorter and longer spellings, including
the empty prefix. These reject O2 and O9. The private decimal reader
must leave its cursor at zero for `-:`, so O6 fails even though a later
check also rejects that input.

The replay rejected eight of nine reviewer edits. The only survivor,
O1, cannot change the result. The temporary first hex digit is zero.
The other three digits produce at most 4095 or the error value 65536.
The independent kmutate sample rejected 85 of 86 changes across three
files. Its survivor replaces true with true. See `oracle/audit2-mutations.tsv`,
`oracle/kmutate.tsv` and `mutation-survivors.tsv`.

### Gap E. Stock comparison

The full check now runs the two unmodified Rust suites in the reference
tree and checks their counts, failed names and assertion values against
the overlay. It records both runs before enforcing the integration gate.
All three observation tests and three extra refusal probes passed on
both sides. Each contract-difftest run passed 98, failed the same three
module fixture tests and one Caltrain test, and ignored ten. The gate
still exits 1. The source stays at rung 2.

The new run matched 142 vectors and passed 152 tests on optimized
native, ASan/UBSan, Pilot and wasm32. All 11 targeted seeds failed.
The three generated readers matched one million inputs each including
refusals. The no-call substitute failed in every comparison group.
The snapshot check matched base 006.

# Prior audit on Laser 2f0700f0

The following results describe the earlier revision.

## F4. Four surviving mutations

The Rust replay now includes form feed before and after a string and a
number. A list with maximum two has one, two and three element cases in
both decode modes. The K depth test walks an option chain starting at
every level from 0 through 33. A separate check calls the same value
guard as the reader at 65,535, 65,536 and 65,537 values. The generated
driver also passes actual 65,534 through 65,537 element lists to both
readers. The root consumes one visit.

All four reported edits now have entries in `seeds`. All 11 targeted
mutations failed. The three implementation files had 85 refusals in
86 kmutate trials. The other edit replaces true with true.

## F6. Generated inputs

`oracle/generated.rs` compares one million inputs each for decode,
decode_observed and decode_string. The grammar combines numeric forms,
strings, raw bytes, whitespace, escapes, lists, options and positional
records. It checks examined offsets and refusals, normalizes NaN bits
only, and preserves signed zero. The input counter includes invalid
UTF-8 for byte APIs. Observed input is a Rust string.

## F7. Shared code

The vendor files now equal snapshot 006, including digest and the
transitive imports of the strict hexadecimal reader. The join converts
two-space indentation in the digest to tabs in scratch. The check
compares the original files byte for byte against the published
snapshots before joining and requires the newest version.

## F8. Execution evidence

Scratch bindings count completed K calls. Each comparison rejects a
substitute returning the Rust answer with no call. The runner records
the observed counts and compares the two panic-test runs. The driver
uses the environment compiler pin and the running rustc version.

The full gate passed 139 three-arm tests, 139 wasm tests, three crate
tests and three supplemental refusal probes on each side. The dependent
reported 98 passes, four failures and ten ignores. Stock Rust failed the
same three module-fixture tests and one Caltrain test. The command
returns nonzero and the row stays at rung 2.

The separate rerun of the seven reviewer edits is recorded in
`oracle/audit-mutations.tsv` with current source lines and the first
failing test for each refusal.
