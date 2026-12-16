# Response to the audit of aa4e82d684

The reviewer confirmed the two complete source rows, all three partial
source rows and all three replayed test files at rung 2. All twenty new
independent mutations and the three earlier factory faults were rejected.
The reviewer reported no differing K result. The reproducibility failure,
G1, prevented the later evidence from being verified.

## G1. The joined library omitted private dependencies

The new binding observation reader imports active/walk.lsrk. Active
also calls web_events_put and web_events_copy. Adding events revealed
the next two private dependencies, hooks and controls. The join in
[combined.py](oracle/combined.py) now requests all four groups with
chunks, bindings, sanitize and shapes. Active includes some of the
Markdown port. [markdown.py](oracle/markdown.py) skips a dependency
only if the joiner has consumed those bytes. No sibling changed.

The joined check builds release native and Wasm units with Lean, replays
the Wasm vectors, uses actual factory output in the chunk ratchets,
compares numeric style IDs and printers and checks the bypasses. The
[intermediate diagnostics](oracle/failures/join-aa4e82d684.txt) show
the previously implicit dependencies and the first failed segment case.

## N1. Stock failures and the integration gate

The regression check compares each failing test with unmodified Rust.
It requires a nonempty successful test population, matching failure
counts, names, panic locations and first diagnostics. A build failure
or missing control cannot qualify. Raw suite exit codes and logs stay
in the evidence. The separate integration_passed field requires two
clean suites. A successful comparison alone gives no rung increase.

## N2. Base snapshots

The build takes six modules from web/vendor/base/006. The group also
retains three private copies. check.sh now verifies both directories by
content against the newest published snapshot. All nine matched 007.
No copy in this group was listed as stale.

## N3. The inline JSON tape boundary

[The Rust capture](oracle/column-cases.rs) parses 4,095-byte and
4,096-byte string literals and records the serialized results for op 67.
The Wasm and three-engine replays check both successful results, a
one-byte-short result buffer and the 4,097-byte inline refusal. Native
bridge checks also exercise 4,097 and 32,768 with caller-provided tape.
A short tape and a malformed group retain their supplemental checks.

## N4. A caller must consume the answer

The linked test driver records returns only from the owning files. Its
[answer wrapper](oracle/adapter/answer.rs) records a separate event on
the first comparison, read or transfer into the returned String. Dropping
the answer leaves no read event. The gate rejects a missing read for
each required operation even if every completion is present. The stock
body control also remains in place.

[The substitution test](oracle/adapter/substitute.rs) runs the same
native binary once per operation. Each run calls K for every entry and
substitutes the recorded Rust answer for exactly one of them. The bytes
still match. The test must report the selected operation alone as unread
and exit 3. The ordinary read control must pass. Test instrumentation
does not prove every downstream use of a value after its first read.

## Large output and counts

[The K segment writer](segments.lsrk) pages name lists, closure text and
callback requests. Even a small set of source bytes can generate a very
large parameter list. The host expands only complete references and
retains the returned String. For arms and uses, K joins long lists before
the final framed call. The partial row-entry and JSON writers also gained
large-field handles. See [bridge.rs](oracle/adapter/bridge.rs) and
[the vector controls](oracle/adapter/calls.rs).

The checks compare two-token pages against Rust vectors and exercise
the normal switch above 16,384 tokens. Direct windows around 2^32
exercise the high cursor word without allocating a multi-GiB buffer.
A monolithic metadata slice still has a u32 count. The partial readers
also retain contiguous store limits. See [BLOCKERS.md](BLOCKERS.md).

## Mutation checks

The sweep refreshed segments.lsrk, writer.lsrk and literal_data.lsrk.
It used at most 40 edits and two jobs per file. The fast stage runs the
affected Wasm vectors. Only survivors reach the full Wasm comparison.
The new short-page probe tests both an incomplete handle and a full one.
Removing the early return on a failed write left the length negative
but incorrectly marked the page as complete and ready for another pull.
The probe rejected that edit. The earlier equivalence for the inline
tape guard still holds because the next call performs the same check.

Unchanged samples retain their actual compiler pins. The manifest now
also fingerprints the shared and base inputs and binds the pin to the
record. The plan crate added unrelated records. The imported declarations
and values.lsrk were byte-identical. row/inputs.json retains the previous
dependency hashes as well as the checked current snapshot. Supplemental
tests run on the current compiler. The historical samples do not claim
to have been resampled on it.

## Verification from a fresh checkout

I reran `./check.sh check` in a fresh local sparse checkout of
1c46758e21, which contains the fix on the audited integration.
It exited 0. [The clean run](oracle/clean-check.json) records the
revision, source hash, compiler and stock comparisons. The joined unit
replayed 4,533 Wasm vectors. The 17 assigned cases passed in the full
suite. The web run recorded 409,022 returns and 409,022 first reads
across the eleven required operations. Deleting reads individually
failed the check for all eleven. The routes run recorded 8,449 of each.

The two Cargo jobs exited 101. Stock reproduced the same 43 web and five
routes failures, including each panic site and first diagnostic line.
No comparison changed the integration result or raised a rung.

## Checking the updated Markdown dependency

After merging 9103dc16d5 I added the field exports required by the new
Markdown adapter and used the ordering in GROUPS.tsv. The joined source
hash changed from 304eb3f0 to 1968e66b. The updated check again matched
the Rust harvest byte for byte. Both joined replays passed 4,533 Wasm
vectors, 90 ratchets and 906 printer comparisons for 302 style IDs.
The focused callers recorded 3,962 returns and 3,962 first reads.
The restored Rust bodies passed the same 17 cases with zero qualifying
K returns and failed the ownership gate.

Across both units, 742 sampled edits failed directly and 27 failed a
supplemental check. The latter include four original timeouts, each
independently refused. The other 21 edits have documented equivalences.
Every one of the 57 operations rejected the bypass, substituted Rust
answer and early return. All three earlier factory faults failed.

The full rerun with the new exports also exited 0. All 17 assigned
tests passed. The evidence at f225b6fc17 records 409,412 returns
and first reads in web, 8,449 in routes and the same 48 failures
reproduced on stock. The dependencies.json at that revision
identifies this second build. The clean run is preserved separately.
The first read check verifies consumption at the caller boundary only.
See [REPORT.md](REPORT.md) for the subsequent ownership changes.

## Previous audit of 7ed7c602af

The audit examined 7ed7c602af on compiler 91ed8193. The revision uses
335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 and the same Exact3 reference.
The audit confirmed all eight rows. No row moves above rung 2.

### F1 through F3, accepted factory mutations

I reproduced all three survivors on the original 4,044 rows before changing
the replay data. The differential check now rebuilds each reported edit in
a separate Wasm library. It requires an assertion at that operation.
A build failure or an assertion in another operation does not qualify.
See [the fault definitions](oracle/seeds.py) and
[the Rust edge probes](oracle/edges.rs).

| Finding | Coverage added | First observed mutant difference |
|---|---|---|
| F1, m07 | Forwarded calls with fewer, equal and more curried values than parameters. The reported arity 1 with a, b, c now checks all three arguments forwarded to $f[0]. | Op 21 returned 28 bytes where the first failing Rust case required 30. |
| F2, m09 | Def 0 with the only slot at index 0, later matches, no match and empty slot lists. The reference calls the pinned def_has_slot predicate. | Op 24 returned D0000 in place of D0010. Length alone would miss this. |
| F3, m17 | Numeric LoadDerive at the first instruction, later, absent and nonnumeric, including the left/x Px example. The printer and the preliminary guard are checked separately. | Op 20 returned zero bytes where Rust wrote 34. |

### F4, original bodies passing the linked tests

The capture trace and linked execution now have different evidence. Only
a successful native return through the linked bridge counts. The trace
checks the Rust caller's file for each operation, records a byte under a
mutex and starts empty for each Cargo job. The nine library tests must
exercise both view stages and the application factory operations.
The report includes zero counts for unused operations. The dedicated
printer vectors exercise numeric CSS independently of app coverage.
The control copies both original Rust bodies back, verifies their bytes,
runs the same nine library and eight markup cases, and requires that
the runtime gate reject the result even when Cargo succeeds. See
[the gate](oracle/live.py) and [the linked trace](oracle/adapter/live_calls.rs).

### Limits and adversarial inputs

* The first wide arm vector failed against the old writer with -3
  instead of the 206 bytes returned by Rust. The probe seeds an existing
  vector length in the pinned Rust method and retains its string formatting.
  The next serial, increments and decimal formatting now use u64. Both
  the arm and slot writer carry high bits beside an existing boolean.
  Inputs straddle the u32 boundary and include a 45-bit shift.
* The JS bridge for the two complete rows sends large fields by index.
  K writes the template and decides the field order, quoting, declaration
  boundaries and callbacks. The bridge copies the referenced text after
  splitting a frame. Replacements are never scanned for further handles.
  Quoted names use K fragments with a two-byte lookbehind extended to a
  scalar boundary. Each applicable vector also takes this path with
  four-byte chunks. A second test sends over 16 MiB through the real switch. The length checks exercise both sides of 2^32 and
  the ten-digit frame ceiling without allocating a four-GiB test result.
  Raw ABI slices, the number of field handles and the unexpanded template
  must still fit u32. Large aggregate payloads in the three partial rows
  remain a separate limit. No multi-GiB allocation was measured.
* The independent finite-name distribution is now part of the generated
  comparison. It uses seed 0x5eeda17100000001, C0 controls, script escapes,
  Unicode separators, non-ASCII text, empty values and internal names.
  The expected bytes use crate::resource::quote. The original document,
  path, activation and invalid UTF-8 comparisons continue to run.

### N1 and N2

The unfiltered web and dependent suites remain mandatory. A matching
stock failure still fails the command. The base check reads vendor/base
without --write and requires a byte match to snapshot 006. The stale
list has no shapes entry. RUST_TREE selects the reference checkout.
The replay command requires no Rust source or generated Rust tables.

### Update 6 checks

The regenerated corpus contains 4,307 Rust vectors. I replayed the
committed corpus with RUST_TREE, LANE_ROOT and EXACT3_BASE unset using
a separate work directory. Optimized native, sanitizer native and Pilot
passed all 4,449 checks. A first dispatch mutation removed the only
specialization of the cache comparator and failed to compile. The
revised mutation inserts the early return before the call. The Wasm
control now executes op 63 and fails on its bytes.

The unmodified linked cases recorded 3,955 completions in the library
job and seven in the markup job. Ops 10 and 11 each ran 11 times,
21 ran twice, 22 and 23 each ran 477 times and 25 ran 190 times.
The two original files restored byte for byte passed all 17 Cargo
cases with zero completions. The gate rejected them. See
[the linked recording](dependencies.json) and stock_body_fault in
[evidence.json](evidence.json).

The focused gate now also requires op 25. The full web gate requires
op 20 as well. All eleven operations completed in the full library job,
including 25 numeric CSS outputs. The library target passed 455 tests
with 117 ignored. The other web targets and the dependent determine
the integration result.

### Additional mutation sampling

The coordinator revised Update 6 while the sweep ran. I stopped the
all-file driver after the arm sample, with bake already in flight, and
ran the remaining changed files separately. The original driver exit
therefore reports an interrupted sweep. The checked results come from
the completed samples and a separate `python3 -B oracle/audit.py` run.
For the eight unchanged files I checked each source, operation vectors,
refusals and sample against 3c82ac05f. Only the diagnostic assertion
labels changed in the Wasm driver. The ledger records the compiler
of each sample and fingerprints the files needed to reuse it.

| Sample | Files | Edits |
|---|---:|---:|
| Fresh on 335a4d45 | 8 | 310 |
| Retained on 91ed8193 | 8 | 320 |

Of 630 edits, 595 failed replay, 15 failed the supplemental tests and
20 were equivalent. See [the raw samples](oracle/kmutate/inputs.json),
[the results](audit.json) and [the equivalences](mutation-survivors.tsv).
There are no unexplained survivors. All 13 supplemental checks passed
on unmodified code. Four binary-search and shift edits timed out in
Wasm. They each failed an independent test on the edited loop with
a progress assertion. The timeout itself earns no refusal. Other new
tests cover denied and empty links, each incorrect HTTP prefix byte,
the end of a search, arena capacity and the site budget on either
side of the largest representable allocation.

### Final integration check

The fresh full run passed all 17 assigned cases. Web recorded
1,041 passed, 43 failed and 250 ignored. The route dependent recorded
86 passed, 5 failed and 21 ignored. A stock-only retry reproduced the
same 48 failing test names, locations and initial diagnostic lines.
The full linked build reached all eleven operations, with 75 returns
from op 20. The separate audit completed successfully and
`python3 -B oracle/gates.py` rejected integration. See
[the driver output](oracle/failures/driver-335a4d45.txt) and
[the report](REPORT.md). All coverage remains at rung 2.
