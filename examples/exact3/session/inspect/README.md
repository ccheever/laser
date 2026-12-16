# Session inspection

The inspect group covers the eight paths in coverage.csv. This table fixes
the interface before implementation. See the ledger for implemented portions.
Names refer to functions in the joined session module. Selection here means
a CLI operation. History, active publications and transport remain with their
owners in [the session plan](../PLAN.md).

| Rust module and item | K entry or projection | Owner and lifetime |
|---|---|---|
| cli/selection Subject, address, label, selected, file | SesSubject plus a file reference | Inspection holds nonzero references within one publication, through the last read only |
| Subject::named | ses_inspect_named | Request lends the target as address and label |
| Subject::host_read, engine_read | ses_inspect_read | Inspection chooses the operation. Transport owns the client through completion |
| Subject::source, check_source, snapshot | ses_inspect_snapshot | Sources retains the immutable tree. Inspection checks the revision before release |
| describe | ses_inspect_describe | K orders referenced text fields, then copies each page |
| ask_selection | ses_inspect_answer | Selection owns the mounted node. Inspection accepts a typed result or returns the failure |
| subject | ses_inspect_subject, ses_inspect_present | Inspection resolves the target or holds the current presented identity |
| select, deselect | ses_select, ses_deselect | Inspection validates target and query. Selection publishes on acceptance |
| lookup site | ses_inspect_site | Inspection borrows the selected source or requests the published revision |
| lookup lookup, provenance | ses_lookup, ses_provenance, ses_inspect_sites, ses_inspect_debug_page | Inspection parses the place and chooses the carrier or development lookup |
| Inspection, place, component, chain, styles, instance | SesInspection | Inspection retains the map, exposed names and ordered projections until publication |
| inspection | ses_inspect_mount, ses_inspect_binding | Inspection revalidates the publication and matches the declaration before projecting bindings |
| studio_cli studio | ses_inspect_studio, ses_inspect_start, ses_inspect_board_id, ses_inspect_pretty_page | Inspection validates the verb, arguments, limits and refusal. Studio owns board state |
| studio_cli checkpoint | ses_inspect_checkpoint | Transport retains its checkpoint after the URL read |
| style read_trace | ses_inspect_trace_route | Inspection chooses the trace request from the host and presented subject |
| style read | ses_inspect_visit, ses_inspect_link_plan, ses_style_read | Inspection holds the trace and token link text while rendering. The caller publishes only a complete answer |

All offsets and extents are u32 within the current loan. Wide IDs, revision
numbers and byte totals stay u64. Synchronous calls retain no pointers.
A refused or trapped call publishes no scratch bytes. Dropping the request
releases the subject and temporary document. A fresh inspection starts with
a fresh set of references.

Run `./check.sh` with the port environment and RUST_TREE set to the pinned
Exact3 checkout. The named benchmark for `./check.sh bench` is position
parsing on the same borrowed UTF-8 corpus. Alternate the first implementation
over paired rounds, compare every returned coordinate and filename and
record wall time and memory. This measures the parsing boundary only.

## Implemented ownership

The table describes the intended interface. Four source rows remain partial.
The executable entry points are in sources.order.

* Selection validates target combinations, finite coordinates and node IDs.
  It selects named, current and iOS paths, checks eligibility for selected
  reads and snapshots, checks node and key presence, and writes the address,
  fallback label and absence, stale and mounted descriptions.
  Rust still constructs PresentedNode and Subject, runs snapshot verification,
  converts host answers, publishes JSON and issues the actual requests.
  The named descriptor and deselect tag have private replay checks.
* Lookup parses addresses, chooses host routes, checks revisions and caller
  identity, and formats mounted nodes, provenance and refusals. It validates
  the binary development table, searches sorted rows in a K arena,
  selects tied narrowest extents and joins component uses to declarations.
  SesInspection keeps the ordinal and cardinality of a match. Rust owns
  Sources, Contract compilation, linked names, design selection, token
  lookup, component chains, the web fallback and the final JSON map.
* Studio validates verbs, input combinations, wait and bounds, using the
  Studio board defaults and the transport checkpoint loan. K selects start
  or attach, maps refusal codes and indents replies in field order. The Rust
  client supplies the committed checkpoint, starts or attaches the session,
  reads files, decodes scenarios and converts replies and diagnostics.
* Style checks property names against the engine schema, orders near names,
  selects the trace request, schedules deferred links in a K arena,
  checks link ranges before the next read and writes origin and selection
  text. Rust projects typed trace records in preorder, reads files, carries
  host errors and presents the typed origin and chain in JSON.

### Text and memory

The caller lends compact metadata and stores the final byte vector. K
formats the order of literals and text references. Each reference is
NUL plus eight non-whitespace digits encoding a u32 slot. The reader
consumes a literal run or one complete slot. Referenced text never
re-enters the reader, so embedded NULs and lookalike references survive.
The same renderer accepts inline text for the frozen trace vectors.

The adapter transfers text in 64 KiB pages and submits one style row
at a time. K validates a source link before the next read. It selects
the token span, handles conditional names and orders the referenced
pieces. Lookup IDs are escaped one Unicode page at a time. Studio and
provenance carry depth, quote and escape state across compact JSON
pages. K publishes the new cursor only after a successful page. The
tests force small splits, including inside a scalar on raw copy, between
a backslash and its escape, and across empty JSON containers.

A short scratch loan doubles up to u32::MAX. A binding failure or an
oversized metadata plan returns an error. In callers whose signature
requires a string, a binding error becomes diagnostic text. No failed
page is published. A single row's structural metadata, the lookup
node list without text, the binary XST and the individual parser inputs
still need to fit their ABI slices. The page tests use small limits
and multi-page strings. The separate limits probe in research.md also
streams one JSON string beyond four GiB with bounded storage.

The schema sources are unchanged under vendor. The two production prefixes
in schema/ are compared to those originals on every replay. Their two test
bodies are included in the portable suite under the group prefix.

## Reproduction

Run from this directory with the environment specified in PORTING.md.
All Cargo invocations use the pinned toolchain offline with the lockfile.
The full run needs the Rust tree, Node, rustc, Cargo and nm. The K-only
run needs the K toolchain, Python and Node.

| Command | Result |
|---|---|
| `./check.sh` | Verify, compile, compare the stock crate, replay, refuse mutations, link the CLI, run the package and dependent, write evidence.json. A mismatch with stock, a compiler failure or an empty suite fails the check. |
| `./check.sh stock` | Run the entire stock package with the same temporary directories, write stock.json and return the original Cargo exit. |
| `./check.sh differential` | Repeat through mutation checks and write only standalone evidence. |
| `./check.sh k-only` | Verify and replay frozen vectors including Wasm without Exact3 Rust sources. |
| `./check.sh replay` | Run the three Laser test builds only. |
| `./check.sh capture` | Deliberately refresh the committed vectors using the pinned Rust tree. |
| `./sweep.sh 40 lookup` | Run the two-job sweep on a changed file. Omit the name only if shared inputs changed. Raw results go to `$CARGO_TARGET_DIR/inspect_sweep`. |
| `./check.sh bench` | Write bench.json with timings, checksum and peak resident memory. |

Each sweep first runs the file's cases on a development Wasm build.
It runs the shared corpus and that file's extra boundary tests for any
survivor. Both stages must first pass on unchanged code. After reviewing
the TSV, copy it to oracle/mutations and run
`python3 oracle/fingerprint.py lookup` for that file. The full check
rejects stale fingerprints, missing files, timeouts and unexplained
survivors. The separate fixed faults each require a named failing test.

The package, dependent, same-length edit and default and ignored CLI
runs compare totals and failed test names in both builds. Equal failures
are recorded as failures. Matching stock is insufficient for rung 3.

The Rust adapter check enumerates functions that directly call K and
includes the helpers for Studio requests and trace traversal. It type
checks individual negative variants using Cargo's exact rustc arguments.
One variant restores each Rust body, the other calls the adapter first
and discards its answer. The reviewed body digest in
oracle/adapter/entries.json rejects those substitutions even if the
returned values are equal. This is a source integrity check. The
separate runtime omission tests in oracle/reference.py perturb the
generated bindings used by the differential program.

The runtime control builds a third CLI with two K edits. It requires a
new compiler record from the current overlay, the expected symbols and
the current test path in the failure diagnostic. It runs the
unchanged shared-declaration test and requires a failure naming the
altered address and the source-place diagnostic. The same test must
pass on stock and on the ordinary linked CLI. An independent live
inspection also checks the altered missing-selection text. These two
runtime paths complement the body checks on all adapter entries.

The integration stages session sources and support files under the build
target. A rustc wrapper redirects the session inputs to that copy.
The four assigned test files are compared byte for byte with the original.
The helper and two additional fixtures have hardcoded temporary roots
redirected to scratch. Keep the full package results separate from
individual targets and ignored reruns. Each command records its own log.

### Cross-group checks

`./check.sh joined` calls the lead assembler with all available groups.
`./check.sh joined providers` limits the assembly to the ten groups
through Selection plus inspection. Both stop on a stale Checks dependency
at revision 31a620780c. The standalone command does not need that copy.

`./check.sh joined providers refreshed` stages current Contract and Forma
files in scratch, uses one copy of identical declarations and qualifies
inspection's private schema names. Only the 212 inspection cases run.
The report in providers.json identifies these substitutions. The separate
`./check.sh joined refreshed` also qualifies Hosting's duplicate offer and
link names. Its report in joined.json preserves the remaining cross-group
errors. See NOTES.md for the exact integration requests. No sibling source
is edited by either command.

The scaffolding includes 929 source lines under oracle/adapter and
2,945 lines in the other Rust, Python, JavaScript and K harness files,
excluding vectors and build products. None contributes to ported lines.
