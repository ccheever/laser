# Response to the publication audit

The audit confirmed three partial source files. It found no incorrect
answer or surviving mutation in M1 through M8. The five Rust test files
remain untouched. The rerun uses K 3214567e49 and Rust fa6a2bcc0b.

## F1. Distinguish a regression from an existing routes failure

The default check runs the unmodified routes dependent on a fresh copy
of the Rust tree and again through the adapter. Each copy has an empty
workspace target directory because two unmodified tests write JSON there
even when Cargo uses a separate build directory. The web suites must pass.
The routes comparison requires the same exit, counts, failing names and
diagnostics, ignoring block order and panic thread numbers. A failing
control must also contain only names in oracle/routes-failures.txt.
Missing output and build failures fail the check.

The comparator in oracle/results.py exercises passing and failing controls
and rejects eight damaged pairs. The full check records both Cargo exits,
normalized diagnostic hashes, mixed suite counts and the integration
status. Matching failures leave rung 3 unearned. The raw logs remain
under the target directory.

## F2. Replace repeated full scans

web_publication_summary validates the packed rows, sorts indices by
borrowed ID using iterative merge sort and counts contiguous runs.
That costs O(n log n) key comparisons and two n-element u32 arrays.
The adapter reserves the output once to avoid sorting again on growth.

The three-arm replay covers identical and distinct IDs, an odd last run,
prefixes, UTF-8, no errors, invalid spans, a short output at every byte
and the exact size. The scale check compares a million summaries.
The default check also compares sorted and reversed distinct keys at
1,000, 10,000 and 40,000 rows. The bench mode measures eleven pairs per
size against a Rust BTreeMap, including K input packing. See research.md.

## F3. Keep evidence out of the checkout

check.sh writes generated artifacts, including failure reports, to
`$CARGO_TARGET_DIR/publication`. Snapshot updates are explicit copies
after review. With a fresh target and LASER set to a failing executable,
the default command exited 1 and left a failure report in scratch.
SHA-256 checks passed for all eight tracked JSON files and six oracle
TSVs. After adding summary-rss.json, another run deliberately pointed
RUST_TREE at an absent directory. It passed both Lean targets and 174
wasm calls, failed during harvesting and preserved all nine JSON and
six TSV checksums. Benchmarking and replay also write only to scratch.

## F4. Regenerate the dependency join

The default check calls the lead assembler, then checks the result with
the pinned compiler. Two runs at ab1df96e59 produced the same 62-source,
11-module result with output for the route sheet. Adoption of the shared
file map at 03cc742837 expanded the graph to 64 sources and 12 modules.
The eight local base files match snapshot 007 byte for byte.

## Further work on partial rows

K now chooses the split or covering rule and assembles the route stylesheet
including fonts and the optional color scheme. The mixed path sends
the actual fields to K. One million generated sheets match the Rust
expression. The new fault changes the covered-and-empty predicate. The
new bypass returns a default result in place of the call. Both fail.

The changed diagnostics and new sheet received fresh kmutate samples.
Unchanged units keep their prior compiler pins in mutations.json.
Of 162 samples, 156 failed automatically, one nonterminating diagnostic
mutant was stopped manually and five are equivalent as explained in
mutation-survivors.tsv. These are samples, not an exhaustive proof.

The former missing-symbol probes now exercise real projection and output
functions with supplied inputs. See NOTES.md for the remaining producers
and the boundary between these checks and a working publisher.
