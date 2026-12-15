# Independent audit response

The [ledger](coverage.csv) keeps three complete sources at rung 2, the
dotted keyword fixture at rung 2 and the native shape-cycle replay at
rung 1. No source row depends on a generated Rust table. The vendored
base files match snapshot 006. The full command is `./check.sh`. Its
[record](evidence.json) includes the observed compiler pin, Rust version,
test outputs, mutations and both Cargo suite results.

## 1. Previously accepted faults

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

## 2. Broader mutation checks

[The audit driver](oracle/audit.py) runs kmutate on each file in
[sources.txt](sources.txt) with seed 1 and six faults per file. Each
copy joins the dependency prelude, copied sources and committed replay,
builds Wasm with Lean and runs the exports through Node. Evidence joins
each mutation to its changed line and observed result, separating
compiler rejections from failed replays. The unchanged copy must pass.
Any survivor outside [the equivalence table](mutation-survivors.tsv)
fails the check. This sampling does not establish exhaustive coverage.
In the final run, 81 of 90 sampled changes failed a replay, seven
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

## 3. Wide objects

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

## 4. Runtime calls and the suite blocker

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

## 5. Wasm linker flags

Both release and mutation builds pass `-z` and `stack-size=1048576`
as separate linker arguments through [the same driver](oracle/native.py).
