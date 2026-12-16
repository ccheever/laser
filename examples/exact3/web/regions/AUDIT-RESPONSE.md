# Web regions audit response

The independent review of 7ed7c602a refuted the loader row. The lane
first lowered that row to partial at rung 1 in f3837ece5. The other
seven source rows still depend on Rust. [Coverage](coverage.csv)
identifies those dependencies and the five unchanged Rust test files.
The results below are the lane's rerun. The coordinator's second audit
is outstanding.

## F1. A closing slash can also start a marker

The old search used the position of the unique whole-source match to
split the suffix. Rust counts non-overlapping matches in the complete
source and independently splits the unconsumed text. The two searches
can return different positions. The auditor found 169 mismatches in
one million inputs.

I added all four [Rust cases](oracle/vectors.rs) first. With the old K
body, replay returned 1 with 714 passes and three failures on all three
arms. Cases 104–106 failed and control 107 passed. For data D and kernel K
the first reproducer now yields `D*region.kernel*K`. Turning redirects
on names the missing redirects slot. The third yields
`DK*region.source*S`.

[The hook](loader.lsrk) retains the non-overlapping whole-source
uniqueness check. If the first match precedes the cursor, it searches
again starting at the cursor. The output remains a write-only destination
throughout the search. [The generator](oracle/generate.rs) now includes
marker fragments, line breaks, control bytes, Unicode and deliberate
shared slashes at later slot positions. It compares all successful bytes
and the diagnostic written by K on refusal. A deterministic fault
disables the suffix search and must fail case 104.

## F2. Kernel quote capacity

A zero-byte kernel still needs two quotes. The previous corpus never
forced that lower bound. The empty_kernel test exercises the frozen boot
path. Changing the limit from six times the input length plus two to six
times the length must fail. [The value stream](oracle/values.rs) now
also generates an empty kernel every 4,096 iterations and compares the
entire loader result with the original Rust function.

## F3. Failure branches at the exported interface

[The ownership cases](oracle/ownership.lsrk) supply a non-string key to
the row encoder and an empty detail slice to loader_from. They require
-3 and -1 respectively. The latter must return before writing the first
word. Ordinary Rust values and the adapter's one-word detail buffer
cannot generate these cases. Valid keys and normal detail storage remain
in the positive cases. The count_before_capacity test distinguishes an
impossible declared child count from a short destination. The nested
marker case invokes the selector beyond the depth of the frozen inputs.

[The fault harness](oracle/mutations.py) repeats M1–M12, including the
two changes the audit judged equivalent for its inputs. It requires
a failing execution of a witness that passed unmodified. Build errors,
empty runs and fuel exhaustion do not qualify.

## F4. Exit status, stale probes and shared directories

Each [check](check.sh) creates a new work directory, reference tree
and Cargo target. The default command runs the same broad tests first
on unmodified Rust and then with the partial adapter. It rejects a
missing suite, build error, different counts or changed failing names.
The scoped tests, ignored loading publication and adapter observations
must pass independently. [The comparison tests](oracle/test_gate.py)
include equal counts with different failing names. Matching broad
failures remain visible in both sets of results, keep rung3_passed
false and fail `./check.sh strict`. This comparison cannot establish
equal failure causes or earn rung 3.

Deleting the entire loader section in a scratch copy made the default
command return 1 with `Region bindings missing ['web_regions_loader']`.
The inventory is checked again against the installed source. The runtime
probe changes the compiled K hook, requires the unchanged Rust hook
test to fail with the loader diagnostic and checks the restored control.
[The bypass probe](oracle/bypass.py) returns early from one binding at
a time. Both evidence.json and bypass.json receive that invocation's
results. A standalone verification writes verify.json separately.

## Ownership and limits

The draft name table and probing now run in K using caller-lent bytes,
offsets and cells. Later duplicate names replace earlier ones. K checks
the press target rows. Rust still resolves URLs against compiled patterns
and owns projection and publication. The loader bridge passes existing
serde_json values as tags, number bits and byte ranges. K owns JSON text,
escaping, template selection and diagnostics. There is no serialization
derive in that bridge.

The growth policy now permits a final non-power-of-two capacity up to the
smaller of u32::MAX and the host isize::MAX. It stops at saturation and
reports reservation errors separately from malformed slots. The stream
tests the last growth and exhausted limit arithmetically. I did not
allocate a four-GiB output. Inputs and outputs beyond the slice ABI
remain outside the claim. The loader uses no platform libm functions.

## Additional sampling

On compiler 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 I ran
`./oracle/mutate.sh` with seed 41 and up to twelve faults per file.
An intermediate test borrowed an array before writing it. The compiler
rejected that unchanged copy, so I moved the write ahead of the loan
and reran all five interrupted files. The final unchanged copies passed.
[The original samples](oracle/mutation) record 132 changes in eleven
files. templates.lsrk contains only constants and had zero candidates.
The initial results were 92 refusals, 40 survivors, zero timeouts and
exit 1. These counts preserve what kmutate found before adding tests.

Five survivors have [equivalence explanations](mutation-survivors.tsv).
The [refusal table](oracle/refusals.tsv) covers the other 35, including
two alternatives at several lines. Testing each possible column gave
42 concrete mutations. All 42 plus three extra loader faults failed their
focused tests after an unchanged 747-case pass. The check rejects a
missing sample, stale source line or survivor without a disposition.
It tests every listed witness in the full run. This sampling cannot
prove that every possible mutation would fail.

The new tests cover script splices, continuation flags and offsets,
draft selection and covering, malformed graph inputs, arena exhaustion,
literal actions and bindings, candidate merging, non-Boolean guard
results, scalar emission and restricted opcodes. The production graph
walker uses an unlimited arena. Two test-only copies set its budget
to one and four bytes and receive the same mutation as the original.

## Recheck of the refuted row

The first run regenerated 108 Rust vectors and 565 observations. The same
565 results matched through the adapter. All 747 K cases passed in the
three laser test arms and on wasm32, without exhausted fuel. The loader
stream compared 1,000,000 inputs including 200,000 deliberate shared
slashes with zero mismatches. All 97 deterministic mutations were
refused. The isolated build recorded 2,199 approved and 1,029 residual
checks with a 300,703-byte Wasm module. The 25 active unchanged region
tests passed with one ignored. These results restore the loader to
complete at rung 2 within the stated ABI. All 13 Rust paths occur once
across the port's coverage tables. No row claims rung 3 or 4.

The full invocation began at base 006. After the integration merge,
`python3 -B ../../base/refresh.py vendor/base` found all nine files
identical to 007 and copied zero. That run used the isolated
sibling files from b6a8643bd. The six-group build also checked the newer pages
and sanitizer from 549c1a092f. That build passed both Lean targets and
189 embed calls.

## First full exit and correction

The first comparison exited 1 with `exact-static-web differs in suites`
and `exact-static-web differs in passed`. Its parser counted nested
std_site server tests captured in browser_fixture failure messages.
It reported 90 suites and 1,043 passes for stock and 91 and 1,044 for
the adapter. The outer reports agreed on all 43 failed names. The
parser now groups output by Cargo target, checks the final summary
against each target's opening count and requires the full failure list.
Reparsing both logs yielded 88 targets, 1,041 passed, 43 failed and
250 ignored on each side. A regression test also truncates the parent
report to ensure that a nested pass cannot hide an unfinished target.

The first run detected all 63 skipped calls, including the two new draft
entries. It matched the additional ten stock results and three million
typed comparisons. With the parser fixed I copied the new sanitizer
from 549c1a092f, reran the benchmark and started `./check.sh` in another
fresh work directory. No failing suite was removed.

## Update 7 and the matrix diagnostic

The compiler moved from 335a4d45 to 3214567e while the second run was
building the unmodified Rust control. The first Laser invocation read
the new revision. The binary's SHA-256 was unchanged at recheck.
I reran the comparison, combined build and boundary cases on that
compiler. The 747-case standalone replay also passed with RUST_TREE
unset. The full replay had already started from a process with the
older report reader, so I checked its one complete version 2 entry
with [the new validator](oracle/laser_report.py) and removed the
temporary directory prefix from its path. The same validator runs
inside the current command. All 97 fault witnesses executed and the
three typed streams matched a million results each.

The second full command exited 1. Stock web had 1,041 passes, 43
failures and 250 ignored. The adapter had 1,040, 44 and 250.
The new failure was every_mechanism_and_pair_publishes, which had
passed in the first run. Output from the unchanged Rust test included

```
MATRIX mechanisms=73 pairs=2628 accepted=2693/2701 documents=6484 wall_ms=85161
native-select+design-mode
Style(BadColor { style: TextColor })
left: 2700
right: 2701
```

The check rejected the differing passes, failures and names. No
exception was added. The two dependent suites retained matching names
and counts. The matrix finding concerns a color in a generated
publication. Its origin is unresolved.

## Later shared-interface run

The mechanism matrix passed in both stock and adapter executions.
The earlier failure remains unexplained. No test or comparison rule was
removed. [The current report](REPORT.md) supersedes the earlier counts
and links to the latest evidence.
