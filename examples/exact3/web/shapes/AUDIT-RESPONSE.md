# Response to the independent web shapes audit

The audit examined 7ed7c602af on compiler 91ed8193. The revision uses
335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 and the same Exact3 reference.
The audit confirmed all eight rows. No row moves above rung 2.

## F1 through F3, accepted factory mutations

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

## F4, original bodies passing the linked tests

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

## Limits and adversarial inputs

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

## N1 and N2

The unfiltered web and dependent suites remain mandatory. A matching
stock failure still fails the command. The base check reads vendor/base
without --write and requires a byte match to snapshot 006. The stale
list has no shapes entry. RUST_TREE selects the reference checkout.
The replay command requires no Rust source or generated Rust tables.

## Update 6 checks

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

## Additional mutation sampling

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

## Final integration check

The fresh full run passed all 17 assigned cases. Web recorded
1,041 passed, 43 failed and 250 ignored. The route dependent recorded
86 passed, 5 failed and 21 ignored. A stock-only retry reproduced the
same 48 failing test names, locations and initial diagnostic lines.
The full linked build reached all eleven operations, with 75 returns
from op 20. The separate audit completed successfully and
`python3 -B oracle/gates.py` rejected integration. See
[the driver output](oracle/failures/driver-335a4d45.txt) and
[the report](REPORT.md). All coverage remains at rung 2.
