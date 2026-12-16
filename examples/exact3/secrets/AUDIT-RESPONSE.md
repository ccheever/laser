# Independent audit response

This response records the audit at ab6475a5d3. See research.md and
oracle/sweeps for the subsequent ownership changes and current results.

The audit found no differing answer in the unmodified build. It identified
three surviving mutations, two gaps in the checks and a macOS linker
failure. The current scope remains partial Linux integration. All test
inputs use temporary fixtures.

## F1 through F3

* **F1 and M5**. The slot emitter writes the reviewer's sequence-nine
  map, including the empty pair, NUL, DEL, slash, U+001F, U+2028 and
  emoji. The next write spans bytes 30 through 33. Rust supplies the
  canonical bytes, digest and lookup results. The release generator
  also exercises this range. The gate changes the raw-copy cutoff from
  32 to 31.
* **F2 and M8**. The Android emitter now puts two conflicting domains
  before the path, in both orders, and checks repeated paths too.
  The public Rust verifier supplies the expectations. Generated inputs
  include the same orderings. The gate removes the first-domain guard.
* **F3 and M4**. Both absent/corrupt orders now require the upstream
  corruption reason. Two absent slots still yield an empty store.
  The gate changes the conjunction in sec_latest to a disjunction.

The gate also changes prefix ordering (M1), skips the first byte of a
shrinking copy (M2), accepts a second leading digit after zero (M3),
drops the failed recovery completion (M6), and rejects the final digit
of u64::MAX (M7). The prefix test looks on either side of the stored
key. It shortens the preceding value and checks the shifted bytes.
The slot fixtures keep sequence seven and its zero-prefixed spelling
with the same checksum. Recovery and revision tests exercise both
outcomes. See oracle/mutations.tsv for the exact edits and
evidence.json for the failing test of each fault.

## F4

The list in oracle/adapter/bindings.tsv is independent of the adapter.
Every listed binding must run in a passing test. The guard then tries
both an early error and an altered successful response. For the latter,
the real K call must finish successfully and its answer must change.
Each trial must print the specific marker and fail a named test.
This establishes a witness per binding. It does not prove that all
uses of a binding depend on its answer.

The check also compiles the actual file entry adapter with one regular
file fixture. The unmodified adapter must detect both perturbations.
Replacing the call with a Rust answer leaves no call trace. Keeping
the call and discarding the unwrapped result still detects an early
error, but the changed success passes. The guard must reject each
fault for that specific reason. See rung3.entry_controls.

## F5

Both Unix hosts regenerate the file group from Rust. The check copies
the pinned crate to scratch and appends a test module under file.
This gives the emitter the same private file constructor as upstream's
Unix tests, including on Apple. The output between two sentinels must
match the committed K bytes. A separate public probe checks the
platform-specific constructor. On Linux all seven file vectors matched.
A macOS execution remains unverified.

## E1

The reported SDK stub error arose in Homebrew ld64.lld. On Darwin the
runner locates the active SDK and Apple clang through xcrun. The wrapper
removes the forced LLD option from native test links and preserves the
sanitizer options. Wasm still uses the selected LLVM. Three argument
routing checks passed with local stand-ins on Linux. No Mac was
available to reproduce the native link or the subsequent UBSan hang.
The runner rejects invalidated or incomplete test entries and sets a
one-hour native timeout. E1 still needs a Darwin run.

## Additional discrepancy

Testing two consecutive empty keys with values empty and then
`last` exposed a real mismatch. Both decoded pairs started at the
same offset. Heapsort could choose the older value and reject a valid
checksum. The regression failed on optimized native, ASan/UBSan and
Pilot before the fix. Each pair now consumes a distinct position,
using space already budgeted for the encoded quotes. Key and value
UTF-8 are validated independently. The fixed case, its reverse
mutation and generated comparisons exercise this path.

K now allocates both temporary arenas and calculates the output size.
The adapter allocates the ABI output buffer. The large-input limits,
remaining Rust work and missing platform runs are listed in BLOCKERS.md
and coverage.csv. Base radix and ignore match snapshot 007 byte for byte.

## Mutation follow-up

The four updated suites ran the default 40 kmutate trials apiece on
3214567e49a7c269f30b969994aa3e2fde1541a2. See oracle/kmutate-audit.tsv
for the raw outcomes before the additional tests.

| Module | Refused by kmutate | New regressions | Same result |
|---|---:|---:|---:|
| Android | 36 | 4 | 0 |
| Desktop | 38 | 2 | 0 |
| Memory | 37 | 0 | 3 |
| Slot | 34 | 5 | 1 |

The Android cases isolate every separator, empty and unrelated tags,
short scratch and invalid UTF-8. The desktop cases reach a full target
buffer and publication step 10. The slot cases exercise carriage return,
short control escapes, duplicate fields, a malformed checksum after 64
hex bytes, and bad operation, result length and UTF-8. The batch checks
each distinguishable change again, including all four possible OR
positions in the separator expression. The four equal outcomes have
line-specific explanations in mutation-survivors.tsv.

The raw tool counts a nonzero command exit as a refusal. One of the
37 memory refusals removed the push from the growth loop. With a
nonempty write its length stays zero forever. I observed the optimized
arm still looping just before the native timeout. Treat its 308-second
result as nontermination, excluded from assertion failure counts.

The earlier records in oracle/kmutate-lib.tsv and oracle/kmutate-sample.tsv
used 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039. Keep the 40 lib faults
and two faults apiece for directory, error, fields, file, host, journal,
oauth and owner. The four newer sweeps supersede their older rows.
Types contains declarations only. The lib equality case also appears in
mutation-survivors.tsv. These are samples, separate from the permanent
negative gate.

## Recorded result

On Linux `./check.sh` passed with compiler 3214567e. All 187 cases
passed on each of optimized native, sanitized native, Pilot and Wasm.
The 98 negative tests each had a failing witness. The seeded release
comparison passed 1,000,000 iterations across eight entries. Original
and adapted Cargo runs shared the same 89 passing tests. Three additional
adapted probes passed. Each of the 53 binding skips and 53 altered
answers failed a named test. See evidence.json for the actual commands,
counts, hashes and witnesses. REPORT.md records the separate repository
gate timeout and the checks that passed individually.
