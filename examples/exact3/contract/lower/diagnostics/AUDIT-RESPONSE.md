# Independent audit response

The full `./check.sh` passed on Linux x86-64 at integration base
`aa4e82d684` with compiler `3214567e`. The [receipt](evidence.json)
records 84 tests across four arms, 34 targeted fault rejections,
205 lowerer tests passed with 3 ignored and 25 dependent tests passed.
A separate warm-target integration rerun also passed.

The assigned files remain at rung 3. The two production rows cover 2,375
Rust lines. The test row replays 193 lines. The [coverage ledger](coverage.csv)
gives the individual counts. The reviewer found no different answer from
the unmodified implementation. The missed mutations exposed missing
witnesses and an adapter condition that could never change a result.

## F1. Reproduce the build at integration

I reproduced the broken join after merging the integration branch.
[The dependency list](oracle/deps.txt) now selects individual sibling
files. The parameter helpers end at literals. The content visitor gets
the shared occurrence, scope, inference, checked-type and syntax modules
it uses. This removes the dependency on the changing contents of sibling
manifests. The locally generated ABI and staged Rust sources stay in the
build directory. `env -u RUST_TREE ./check.sh combined` builds the same
release library as the full check.

## F2. Check outcomes and provenance

The [sweep verifier](oracle/sweep.py) checks the result digest, the
individual outcomes and the six trials per file. The old check inspected
only the changed line and a result label. The new manifest also binds the
compiler pin, entire joined probe source, private vendor files, shared
types, production files, tests, vectors, probe scripts and equivalence
list. Changing any input invalidates the sweep. `./check.sh mutate`
runs kmutate on copies of all ten implementations with unmodified
controls. It also reproduces the six audit changes. Per the coordinator's
mutation cost guidance, `./check.sh` verifies this record for unchanged
inputs. The receipt distinguishes recorded outcomes from the live
targeted faults. `./check.sh sweep` runs the verification in isolation. I checked the negative path in an
archive by changing the K source, vectors, tests, probe, vendor file,
shared types and result label independently. Each change failed the
gate. Restoring the inputs passed it.

[The test runner](oracle/report.py) checks the exit code, version 2 JSON,
requested path, completion status, test names, verdicts and native and
Pilot results. Every targeted negative test must fail with a false result
on all three arms. A timeout, fuel exhaustion or entry error fails the gate.
All 84 tests passed on optimized native, ASan/UBSan, Pilot and Wasm.
On Darwin the checker makes a private `ld64.lld` alias for the active
SDK linker located by `xcrun --find ld`. The reviewer verified this
workaround on arm64. I could exercise the updated script only on Linux.

A warm Cargo target reproduced the intermittent build script failure
`tags.rs: fn tag has no match name`. The cached binary still read
`src/tags.rs` while the staged script named `src/patterns.txt`.
Both stages now keep the original build script and identical vocabulary
data at both paths. In the replacement stage an explicit module path
compiles the adapter from `src/tags/mod.rs`. The original vocabulary
source remains outside the compiled module graph.

## F3. Cover the accepted mutations

Each row below failed replay after the new tests. The
[reproduction](oracle/audit.py) requires a passing control, compilation
and linking, followed by a failed vector batch. `./check.sh audit`
runs these six edits independently.

| Change | Witnesses |
|---|---|
| m02, decrement only above depth one | Single and nested `calc` closing parentheses, internal semicolons, missing and extra closing parentheses |
| m03, omit match expressions | Both match arms retained, one retained in each position, both removed, and a bound variable |
| m04, ignore the view mode | The same populated package catalogue with views disabled and enabled, in all-component and unused-component lint |
| m06, stop before rank 3 | Web-only and multi-platform symbol messages, both phrasings and ranked prefixes below and above the cap |
| m09, remove decimal saturation | 65,534 through 65,536, values around u32 maximum, 20 nines and 400 nines |
| m14, discard a one-byte Back name | Empty, one byte, two bytes, a longer name and a multibyte character, with both warning entry points |

The first broader sweep also accepted a removed allocation check in
`cl_diagnostics_swatches`. The colour scanner now takes an arena byte
budget. The public calls retain zero for unbounded allocation.
`test_cl_diagnostics_colour_capacity` gives it two bytes and then three
for the same three-byte colour. The changed guard now fails this test.
The [new sweep](oracle/sweep.json) refused all 60 changes, six per
production module with seed 2401. There were no timeouts or survivors.

## F4. Verify the integrated entry points

The unchanged suites still have their original scope. The additional
[entry test](oracle/adapter/entries.rs) runs against original Rust and
after replacement. It checks an inset conflict, all four lint modes, a
colour warning and an ordered, deduplicated list with a web-only warning.
The integrated test must fail separately for each skipped operation in
8–12, 20–23 and 25. The main reference comparison also skips each of the
27 operations in turn and, separately, discards the reply after K runs.

## F5. Make the views decision observable

The adapter supplies declaration lookup from a catalogue independently
of the active mode. K decides whether the declaration exempts the
attribute. The native refusal service still receives the active context.
`view_catalog` compares the same populated catalogue in both modes with
original Rust. Dropping the K mode check now changes the answer.

## F6. Generate structured comparisons

[The generator](oracle/generated.rs) varies authored values and spans,
package views, checked root attributes, navigation IDs, colours, existing
warnings and their order. It rotates through all four lint modes and both
warning entry points. Each result is compared to the whole ordered Rust
list. These are variations of parsed or checked templates. They do not
sample every grammar production. The fixed harvest separately records
1,029 Rust answers and 621 additional intermediate protocol observations.
The latter are checked through their final results.

## F7. Exercise limits

The separate `./check.sh stress` test compared a reverse-ordered
1,024-edge component chain, 4,096 valid literals followed by 21 invalid
ones and 96 nested ternaries against Rust. The error counts were 0, 20
and 0 respectively. The generated limit tests compare 70,000 nested parentheses, 3,000
declarations and 4,096 distinct diagnostics. Length arithmetic is tested
at the u32 maximum and beyond it where usize is wider. Reply growth stops
before the two reserved result codes. A single projected request still
has to fit in a u32 slice. The largest representable reply is 4,294,967,293
bytes. Exceeding these bounds panics in the adapter. No physical 4 GiB
allocation was attempted. This remains a transport limitation.

## F8. Check single-precision rounding

The opacity scale and product are both explicitly f32. New Rust vectors
straddle the first alpha byte rounding threshold, including equal-colour
pairs. The results are classifications and messages. The public boundary
returns no NaN payload. The byte checks also include deliberately wrong
same-length replies.

## F9. Verify vendor selection

The standalone colour snapshot is intentionally kept under the lead's
[reviewed aliases](../oracle/vendor-aliases.tsv). The parent uses its
common module. The only differing branch is conditional on
`COLOR_RIGHT_TIE`, which is false in both copies. The parent
`groups.assemble()` succeeds. The check compares the base modules it
uses byte for byte with snapshot 007. The stale-base list has no entry
for diagnostics. `python3 -B oracle/colour_check.py` verified the alias
hashes and replayed all 1,650 rows with each copy under both tie
settings. All four combinations passed on Linux.
