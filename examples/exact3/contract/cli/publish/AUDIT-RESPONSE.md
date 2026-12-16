# Publish audit response

## Second review, aa4e82d684

The review confirmed three partial source rows and two unreplayed
integration files. [Coverage](coverage.csv) keeps those ratings. The
[report](REPORT.md) gives counts for the new run.

### F1. A final component that only ends in Cargo.toml

The original classifier was correct but its tests accepted m6.
`test_cli_publish_whole_cargo` admits Cargo.toml and rejects both
MyCargo.toml and xCargo.toml at a newer timestamp. The generated
timestamp comparison starts with logic/MyCargo.toml and also varies
both suffixes alongside the whole name. The `cargo_suffix` control
changes the equality to a suffix test and requires this named failure.
With the mutation, 302 of 303 passed and precisely that test failed
under optimized native, sanitizer and Pilot.

### F2. Parent components in lock order

Before changing K I ran `test_cli_publish_parent_lock_order` on the
old implementation. All three arms failed the new case, the only
failure among 303 tests. Inserting /w/-b after /w/../a now returns
2 and keeps offset zero first. The ordering function compares the
RootDir, CurDir, ParentDir and Normal variants at component boundaries.
It compares the bytes of ordinary names, including ..x, within a
component. Inputs are directory entries or keys normalized by Rust's
components().collect(). Repeated separators and embedded current
directories are removed by the adapter.

The generated comparison sorts a table with Rust Path, searches it and
checks every offset, length and byte after insertion. The key sample
includes parents, parent prefixes, hyphenated names and duplicates.
The observed mismatch was real at the K entry. The inferred route
through an edited journal has an earlier guard in the pinned
publication.rs. Lines 296–300 reject noncanonical paths in
read_journal before lines 71–72 extend the lock set.

### F3. Returned answers and transport errors

The previous adapter returned a Rust map after repeated -1 replies.
The new assertion first failed with “exhausted K retries silently
returned Rust maps”. Only the initial size check can select a Rust
declaration reader or shape check now. Binding errors, failed reserves,
invalid status, inconsistent lengths, malformed rows and exhausted
retries become projection errors. The warning-only keys API maps errors
to its required empty map. Its trace rejects a transport failure.
The loan test injects failed reservations and binding errors, tests
exact and short loans, retry success and failure, and both sides of
the size check. The Unix mapping test still exercises 2^32 bytes.

Each observation requires a completed binding and delivery of its
result in the same call. An oversized fallback or invalid transport
vetoes the observation. The two pre-call Rust replacements remain.
Eight more controls run K, assert completion, and return the pinned
Rust answer instead. For publication and manifest attachment they
stop at the first K request so only Rust performs effects. For each
control the value assertions pass and the trace misses the targeted
entry. None of these replacements is in the unmodified test runs.

### F4. Mutation provenance

I discarded the five results from 335a4d45. All five sweeps ran on
3214567e with a per-file fast replay, at most 40 faults and two jobs.
The fast stage selects fixed tests that transitively call the module.
Survivors run the whole joined replay. Changed surface vectors exercise
root versus relative paths, one and two tape words, and an unterminated
array. The original seams and store campaigns were already on 3214567e.
I verified their scripts, fixtures, K and imported providers byte for
byte against c2a4af5552 and f357a33260 respectively before retaining them.
The check compares the current pin and every replay input hash, including
vendored sources, before reuse. An unexplained survivor fails the check.
[Mutation notes](mutation-survivors.tsv) include the reviewer's m8 and
m9. The former only moves the first probe. The latter removes an EOF
branch after an earlier syntax failure on the same pull stream.

### F5. Reproduction and remaining scope

The reviewer stopped during stock Cargo under load. The [evidence](evidence.json)
lists the fresh stock and adapted runs, their named differences, loan
and mapping tests and all replacement controls. When the checkout and
build directory use different filesystems, the harness stages the exact
shared inputs on the target device before linking them into scratch.
The eight base sources match snapshot 007.

The new Plan editor refused 39 of 40 mutations. The initial view flag
is overwritten before any read. The shared Plan provider now owns the hatch, module substitute and tool
face edits. The K replay checks complete images against pinned Rust
edits. The adapter still supplies compiler objects, auth and native
callbacks, the final app ID and conversion to the caller's Rust Plan.
The [blocker list](BLOCKERS.md) records the remaining dependencies.

## First review and historical results

The independent audit covered five files. The three source rows have
rung 2 evidence. All three are partial. The two compiler integration
files remain at rung 0. [Coverage](coverage.csv) names the host work.

### F1. Detect the right answer from the wrong implementation

The scratch installer adds a guard inside each of eight handwritten
functions. Its thread-local counter advances only after the corresponding
native call returns successfully through the generated binding. Reader
counters distinguish arguments from keys and exclude path requests.
The two forwarding functions have their own scopes around the delegated
calls. A missed call leaves a separate marker even when other invocations
of that function reached K. Each suite uses a fresh directory.

[Suite checks](oracle/adapter/suite.py) record the observed entries and
refuse missing calls. Both focused suites require six entries, covering
arguments, both scan wrappers, both publication wrappers and manifest
attachment. The full suite also requires shape. The pin's shortcut
warning check returns before calling keys when the fixture lacks a keys
file. The separate observation test writes that file and requires all
eight entries. Two [negative controls](oracle/adapter/entries.py) run
the pinned arguments and keys bodies in turn. Each returned map passes
the value test and the proof identifies exactly the missing call. The
default-return controls still run independently on each binding and
handwritten entry. Stock and adapted Cargo suites use the original tests.

### F2. Bound storage retries

[The K reader](surface.lsrk) reserves −1 for capacity and returns −4
for an invalid projected stream or an unexpected decoder status.
The host checks the input extent, uses fallible reservations and grows
only up to the smaller of the ABI maximum and eight input lengths plus
256. The budget limits retries while preserving larger inputs.
An explicit internal failure stops immediately. A transport shortage at
the ceiling takes the compatibility path described under F5.

The K projection test covers malformed input, one missing row cell and
an exact fit. [The adapter test](oracle/adapter/boundaries.rs) injects
persistent −1 and terminal −4, checks two attempts and one respectively,
and verifies the result after exhaustion. The Plan diagnostic loans also
have bounded growth and a preflight check on the packed table size.

### F3. Multiline error positions and mutation coverage

The auditor's column change passed all 290 earlier replay cases.
The pinned reader gave line 2 column 5 for the supplied malformed
document. I added that document, a valid multiline declaration and
a nested invalid key array to both readers. The six new observations
left all prior answers unchanged. With these vectors the same change
fails test_cli_publish_args_28. The check repeats the mutation under
`shift_column` and requires a named arguments failure.

The depth comparison in m9 is equivalent. An array may open only at
depth three, so a close can be observed only at depth two. Valid, shallow
and nested arrays exercise that restriction. See the
[equivalence table](mutation-survivors.tsv) and the audit entries in
[evidence](evidence.json). The five kmutate runs use replay cases in
the copied module. The separate generated comparisons do not contribute
to mutation refusal counts. The first run on Update 6 exposed nine more
test gaps. New checks cover a short keys path, a short canvas detail
buffer, an invalid publication kind, invalid lock extents, scalar journal
entries, an empty purchase object, door loop termination, door tags and
the distinction between parameter and return diagnostics.

### F4. Separate regressions from stock failures

The default check compares named outcomes with multiplicity, ignored
tests, resumed aborts, package counts, assigned cases and process exits.
A missing or changed result, failed dependent, missing call proof or
failed focused test fails the check. Synthetic comparisons exercise
missing, new and changed results. The raw Cargo exits, failing names,
aborted tests and comparison remain visible in evidence. Matching red
suites leave `rung3_passed` false. Use `./check.sh --strict` to require
green full suites as well. Its exit code for a matching red baseline
is 2. A clean differential alone earns no rung 3 credit.

### F5. Avoid the 32-bit length trap

The adapter checks the full host length before choosing a K loan.
When a declaration cannot fit, the Rust reader handles the same bytes
without reopening the file. An oversized Plan uses the pinned shape
function. These paths retain serde and Plan logic, so the surface row
has been lowered to partial. Normal declarations and Plan checks still
run in K. The test checks both sides of the actual 32-bit boundary by
length and uses a reduced transport limit to compare valid declarations,
invalid schemas, malformed JSON and both map types. A separate [64-bit Unix test](oracle/adapter/wide.rs) maps exactly
4,294,967,296 zero bytes read-only. Only the first page needs to be
touched. It observes OverflowTrap directly from the generated binding
and checks the adapter's diagnostic and empty keys map against Rust.

### Final check

On compiler 335a4d45 the differential check exited 0. All 301 replays
passed on the three native arms and Wasm. The 17 million generated
comparisons matched. Of 200 seeded changes, 195 were rejected and
five were equivalent. None timed out. Both Cargo runs exited 101
with the same 116 failures and stack abort. No rung 3 credit is claimed.
The [report](REPORT.md) and [evidence](evidence.json) give the counts,
individual failures and observed call sets.

### Additional implementation work

K now inserts sorted lock records into borrowed storage and searches
projected tool names through a private comparator parameter. Separate
controls exercise both new bindings. The generated oracle compares
the full data and offset loans after insertion or duplicate rejection
and the first matching tool index, including duplicates and empty names.
The checked-in K join builds with the Rust tree unset. All eight vendored
base files match snapshot 006 and the five Plan files match the checkout.
