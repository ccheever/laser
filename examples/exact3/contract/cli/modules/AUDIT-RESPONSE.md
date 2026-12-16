# Independent audit response

## Round 3

The reviewer confirmed the three source rows and both replay rows in
[coverage.csv](coverage.csv). The new cases exercise existing K behaviour.
There was no implementation change. All twelve base files match snapshot
007 byte for byte. The check compares them with the newest snapshot.

### 1. Unsigned limit rounding

On compiler update 7 I removed the low bit from the conversion in
[cli_m_float](bounds.lsrk) in a scratch copy. N2 still passed all
273 tests before the new Rust vectors. At 2^63 the distance to the
next representable double is 2,048. A maximum of 9,223,372,036,854,776,833
is one above the midpoint. Dropping the low bit makes the maximum
round down and rejects the legal value 9,223,372,036,854,777,856.

[The new Rust inputs](oracle/cases.rs) include the reviewer's R01 and
R02 with both neighbouring doubles accepted. They also vary min and
max one integer below, at and one above each midpoint, including the
one just below 2^64. Each comparison tests the neighbouring doubles
and one additional double outward on either side. The two midpoint
ties round in opposite directions. The oracle compares the changed
file and all ordered diagnostics. N2 now fails expand_260 through
expand_262, including the exact R01 example. The other 286 tests
passed with the fault present.

### 2. Empty option name and merge capacity

N5 passed the previous 273 tests. The parser cannot spell an empty
option name, so the new cases construct the syntax tree directly.
A path of `[` is too short to identify a list. A path of `[]` must
visit the empty-named option, rewrite its list and report an error
for a scalar. Both inputs run through Rust desugar and K expansion.
The N5 change fails expand_275 and passes the other 288 tests.

N11 only affects the workspace retry threshold. The private
[order test](oracle/replay.lsrk) now requires success with exactly
four unused words for four pairs, then status 2 with three words.
The stricter guard failed this test even before adding the Rust
vectors. [The fault table](oracle/faults.tsv) permanently seeds all
three changes.

### 3. Checks the reviewer could not complete

The [harness](oracle/check.py) now checks the update 7 Laser JSON
report for each replay. It requires a complete entry for the requested
file, all three arms, exact test names, consistent totals and no
invalidated tests. Every targeted fault must fail a named test.
With LANE_ROOT and RUST_TREE unset, the standalone K build passed all
289 tests on native, ASan/UBSan and Pilot.

The full check also passed all 289 tests on Wasm. Six fresh kmutate
samples for each of bounds.lsrk, rewrite.lsrk and json.lsrk produced
16 named Wasm test failures and two compiler rejections. None survived.
The other twelve files kept their 72 samples from commit 6df33a1156
under compiler 335a4d45. The harness compared the source bytes with
that commit and verified the old vectors were unchanged before it
reused those records. The three equivalent changes are listed in
[mutation-survivors.tsv](mutation-survivors.tsv).

To reproduce the scoped sweep with the original history available, run

```sh
CLI_MODULES_AUDIT_FROM=6df33a115696524acb10bb600548da665a8e99c6 \
CLI_MODULES_RESAMPLE=bounds.lsrk,json.lsrk,rewrite.lsrk ./check.sh
```

An ordinary `./check.sh` runs all fifteen files from the current checkout.

All 41 targeted faults failed named tests. The installed binding
observed operations 0, 2, 3 and 6 in the unfiltered Rust suite. An
additional comparison of records observed operation 4 and matched
stock Rust. The stock and adapted contract suites each failed the same
116 tests outside the group. Both passed all ten assigned tests and all
19 dependent tests. The only failed step was integration. See the
[report](REPORT.md) and [full evidence](evidence.json).

## Round 2

The [ledger](coverage.csv) marked modules.rs and shape_schema.rs partial
while I investigated. Both now have direct K evidence at rung 2.
The formatter and the downstream type checker remain outside these rows.
The [full check](check.sh) uses the compiler and tree from the environment.
All twelve vendored base files match snapshot 006 byte for byte.

### 1. Declaration write-back on duplicate module names

[The Rust fixtures](oracle/cases.rs) reproduce X08 and X09 with two
modules named publish. Only the last one declares the key for items.
When the first substitute is malformed or JSON null, Rust writes a new
object with the following content.

```json
{"declared":{"items":[[{"id":"k","name":"a","v":1.0}]]}}
```

Before the fix, K returned null. Both new expansion cases (241 and 242)
failed in native, ASan/UBSan and Pilot. The same run failed four additional
cases where Rust panicked indexing an array, string, number or boolean
(266 of 272 checks passed). Each panic fixture verifies the Rust message.

[The declaration pass](declarations.lsrk) now creates an object at the
point it needs to write the key. It replaces the corresponding metadata
ID and serializes the object into that module. A valid object retains its
other fields. Non-null scalars and arrays return malformed status 3
without publishing a root. The adapter rejects that status. The X08, X09
and X21 seeds in [the fault table](oracle/faults.tsv) check each branch.

### 2. Last duplicate on lookup

The X13 and X16 cases exercise repeated option keys under schemaWire
and bounds, with limits in either order. Duplicate declares entries
select different record identifiers and therefore change the expected
diagnostics. The examples include escaped spellings of the same key.
Changing cli_m_keyed to search from the front (R4) now fails six
Rust-derived cases, expand_247 through expand_252.

### 3. Typed schema order

[The K test](oracle/replay.lsrk) test_cli_modules_typed_order calls
operation 6 and reads the directory, pair IDs and byte windows in
published order. It expects properties, required and type. Disabling
the ordering call (R6) fails this test. The additional Rust schema case
has fields z, a and z with different definitions for z.

[The test adapter](oracle/adapter/ordered.rs) now stores object pairs
in a vector. It checks strict ascending order at every level and compares
the pairs one by one with the Rust reference. It cannot reorder keys or
collapse duplicates. The original Rust assertion indexes the same
ordered view. The expected side retains its original serde_json values.

### 4. Calling K and discarding the answer

A call counter cannot prove the adapter consumes the output. After
normal comparisons, [the test binding](oracle/trace.rs) checks that K
wrote the word `word` on a separate query and changes the first byte
in the loan. The caller must receive `!ord`. The installed adapter probe
also exercises the public written path with this change.

[The seeded adapter](oracle/native.py) calls K and then overwrites
the result in place with the original Rust output. It reproduces
all 260 ordinary rows, then both the native probe and verified harness
fail with `discarded K answer for op 3`. The three skip probes and two
pre-call Rust substitutions remain in the check. The challenge only
changes an extra test invocation. Neither the K library nor the ordinary
adapter depends on it.

### 5. Duplicate-key regression coverage

The substitute cases exercise repeated keys before and after ordering,
a nested duplicate, replacement of an existing declared field and
aliases decoded from Unicode escapes. The R1 stability, R2 compaction
and R3 forward-lookup faults are now permanent seeds. The private
one-word-short sort case still tests the free-space boundary. The
new sampled guard in declarations.lsrk is equivalent at the API boundary.
After the empty object reservation fails, fewer than five words remain
and no row can be allocated. Even with that early return removed, status 2
persists and none of the attempted writes is published. See the
[equivalence table](mutation-survivors.tsv).

I also checked this guard separately with release Lean builds of
the original and the line 148 mutant. For expansion rows 241 through
244, I called cli_desugar with all output lengths set to 16,384 except
the u64 loan, which grew from eight words by one word per attempt.
The first successful sizes were 1,313, 1,318, 1,314 and 1,437 words.
Every status and four-word reply matched across 5,354 calls per build.
All 5,350 retries had no published root. Scratch contents differed in
ten retries (1,127 through 1,131 for X08 and 1,132 through 1,136 for
X09). The four successful outputs matched byte for byte. This was an
additional diagnostic outside the regular check.

All 38 targeted mutations failed a named test. Of 90 additional
samples, 79 failed replays, eight were compiler rejections and three
were equivalent at the API boundary.

### 6. Host-dependent integration results

The reviewer observed the same stack overflow in stock and adapted
Rust on Darwin. The [report](REPORT.md) gives the Linux run separately.
No fixed cross-host total is required. The check retains each suite's
exit code, summaries and failed names and requires both suites to pass
for rung 3.

## Round 1


The [ledger](coverage.csv) keeps three complete sources at rung 2, the
dotted keyword fixture at rung 2 and the native shape-cycle replay at
rung 1. No source row depends on a generated Rust table. The vendored
base files match snapshot 006. The full command is `./check.sh`. Its
[record](evidence.json) includes the observed compiler pin, Rust version,
test outputs, mutations and both Cargo suite results.

### 1. Previously accepted faults

[The Rust fixtures](oracle/cases.rs) run the original private functions.
[The K replay](oracle/replay.lsrk) compares results against committed
[rows](oracle/vectors.tsv). Each [targeted fault](oracle/faults.tsv)
must cause a named test failure in `laser test`.

| Fault | Regression |
|---|---|
| M1, M2 and M10 | The original byte-length boundary, signed comparison direction and exclusive upper bound for signed input also remain seeded |
| M3 | Signed schema limits at and above the i64 boundary, including the unsigned limit Rust skips |
| M4 | Repeated state in one package and a collision across packages |
| M5 and M6 | The full reserved vocabulary including incarnation and the last word error, plus unreserved spellings |
| M7 | Multiple list violations with distinct spans and the first offending item in the diagnostic |
| M8 | Empty and nonempty string rows ending at the byte limit, overhanging it or starting past it |
| M9 | One event and two same-named events, including the handler slot on the last declaration |
| Missing string kind | Missing, non-string and recognized wire kinds |
| Both constant bool substitutions | Conflicting declarations with false followed by true and the reverse order |

The reviewer also noted a missing-scope risk. I reproduced it before
changing the pass. Rust indexed a nonexistent scope and panicked. K
ignored the attribute, failing the new test on all three arms (242/243).
K now rejects the invalid projection with status 3. The adapter rejects
that status. Two fixtures check the Rust panic and K refusal. The second
also checks that a short loan at an earlier valid attribute returns 2
before the invalid lookup. That distinction lets the host retry.

### 2. Broader mutation checks

[The audit driver](oracle/audit.py) runs kmutate on each file in
[sources.txt](sources.txt) with seed 1 and six faults per file. Each
copy joins the dependency prelude, copied sources and committed replay,
builds Wasm with Lean and runs the exports through Node. Evidence joins
each mutation to its changed line and observed result, separating
compiler rejections from failed replays. The unchanged copy must pass.
Any survivor outside [the equivalence table](mutation-survivors.tsv)
fails the check. This sampling does not establish exhaustive coverage.
In the first round, 81 of 90 sampled changes failed a replay, seven
broke compilation and two were equivalent. The nested-view mutation
failed on test_cli_modules_bind_240. All 30 separate targeted faults
failed named tests on the three-arm replay.
A ten-second watchdog around a single mutated Wasm export reports the
test name on nontermination.

The new sample initially accepted a switch from first to last duplicate
platform word, adding a null declaration, skipping an event retry check
and skipping event children of component uses. The new Rust cases cover
a repeated word with different types, literal null and non-null values,
a missing scope after a valid event, and nested attributes with distinct
spans in component uses, let, both branches of a conditional, style
blocks, sections and both match arms. A short-loan check distinguishes
two simultaneous failures. The table explains the two equivalent
changes to a list capacity check and a unique platform lookup.

### 3. Wide objects

[JSON object construction](json.lsrk) appends pairs. Ordered reads use
a stable bottom-up merge sort in the free portion of the cell loan.
Compaction keeps the last value for equal decoded keys. Lookups before
sorting search from the end. There are O(n log n) key comparisons and
O(n) temporary cells. A short loan requests a retry.

`./verified wide` times stock desugar and the K adapter on descending
keys with a duplicate and a declaration that forces serialization.
It compares the rewritten files. One paired run on each implementation
gave these elapsed times in milliseconds.

| Keys | Rust before | K before | Rust after | K after |
|---:|---:|---:|---:|---:|
| 10,000 | 22.17 | 1,743.98 | 21.44 | 20.35 |
| 20,000 | 45.91 | 6,456.10 | 45.90 | 42.54 |
| 40,000 | 85.20 | 27,275.65 | 92.53 | 87.65 |

The full check repeats the comparison and records raw nanoseconds in
the wide entry. Timing varies on this shared host. Equality is required
at every size. A private test also checks an empty key, duplicates,
sorted output and insufficient sort space.

### 4. Runtime calls and the suite blocker

[The test binding](oracle/trace.rs) counts completed K answers after
the FFI returns on the calling thread. Retries do not count.
The native comparison requires all seven operations. The probe checks
desugar, bind and written. The check seeds each existing early return
and also replaces written with Rust's original function. That fault
still prints every expected row. Both harnesses now reject it with
`no K call for op 3`.

The isolated integration tree checks each adapter return against the
thread's counter. Fresh per-run files record which operations actually
completed in the suite processes. The suite exercises desugar,
outer names, written and typed schema. It did not call records.
[An additional probe](oracle/records.rs) compiles beside the original
source and then beside the installed adapter. It compares all generated
shapes and requires an independent receipt for operation 4. Standalone bind and
schema text have independent native and K replays. The ordinary adapter
requires no trace library or file access.

[The suite comparison](oracle/suites.py) records added and removed
failures, separating time-budget assertions from other differences.
Both Cargo runs must still succeed. The stock failures outside this
group block rung 3. [The report](REPORT.md) records the current counts.

### 5. Wasm linker flags

Both release and mutation builds pass `-z` and `stack-size=1048576`
as separate linker arguments through [the same driver](oracle/native.py).
