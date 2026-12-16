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
| describe | ses_inspect_describe | Inspection writes one description into a loan |
| ask_selection | ses_inspect_answer | Selection owns the mounted node. Inspection accepts a typed result or returns the failure |
| subject | ses_inspect_subject | Inspection resolves the target or holds the current presented identity |
| select, deselect | ses_select, ses_deselect | Inspection validates target and query. Selection publishes on acceptance |
| lookup site | ses_inspect_site | Inspection borrows the selected source or requests the published revision |
| lookup lookup, provenance | ses_lookup, ses_provenance | Inspection parses the place and chooses the carrier or development lookup |
| Inspection, place, component, chain, styles, instance | SesInspection | Inspection retains the map, exposed names and ordered projections until publication |
| inspection | ses_inspect_declaration, ses_inspect_binding | Inspection revalidates the publication and matches the declaration before projecting bindings |
| studio_cli studio | ses_inspect_studio | Inspection validates the verb, arguments, limits and refusal. Studio owns board state |
| studio_cli checkpoint | ses_inspect_checkpoint | Transport retains its checkpoint after the URL read |
| style read_trace | ses_inspect_read | Inspection chooses the trace request from the host and presented subject |
| style read | ses_style_read | Inspection holds the trace and token link text while rendering. The caller publishes only a complete answer |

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
  reads and snapshots, and writes absence, stale and mounted descriptions.
  Rust still constructs PresentedNode and Subject, runs snapshot verification,
  converts host answers, publishes JSON and issues the actual requests.
  The named descriptor and deselect tag have private replay checks.
* Lookup parses addresses, chooses host routes, checks revisions and caller
  identity, folds declaration matches and formats mounted nodes and refusals.
  SesInspection keeps the ordinal and cardinality of a match. Rust owns
  Sources, Contract compilation, linked names, design selection, token
  lookup, component chains, the web fallback and the final JSON map.
* Studio validates verbs, input combinations, wait and bounds, using the
  Studio board defaults and the transport checkpoint reader. The Rust
  client supplies the committed checkpoint, starts or attaches the session,
  reads files, decodes scenarios and converts replies and diagnostics.
* Style checks property names against the engine schema, orders near names,
  checks link ranges before the next read and writes origin and selection
  text. Rust projects typed trace records in preorder, reads files, carries
  host errors and presents the typed origin and chain in JSON.

The caller owns the input loans and grows a scratch output on -1. Other
negative results discard the write. The typed adapter creates the loan,
keeps it live only during the call and drops it on return. The reader
checks lengths and nested tags. The host supplies strings as UTF-8.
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
| `./check.sh` | Verify, compile, compare the stock crate, replay, refuse mutations, link the CLI, run the package and dependent, write evidence.json. A failed integration leaves a nonzero exit. |
| `./check.sh stock` | Run the entire stock package with the same temporary directories, write stock.json and return the original Cargo exit. |
| `./check.sh differential` | Repeat through mutation checks and write only standalone evidence. |
| `./check.sh k-only` | Verify and replay frozen vectors including Wasm without Exact3 Rust sources. |
| `./check.sh replay` | Run the three Laser test builds only. |
| `./check.sh capture` | Deliberately refresh the committed vectors using the pinned Rust tree. |
| `./sweep.sh 6` | Sample six arithmetic, comparison or control changes per implementation file and compare Wasm with the complete replay. Raw results are under the build target. |
| `./check.sh bench` | Write bench.json with timings, checksum and peak resident memory. |

The integration stages session sources and support files under the build
target. A rustc wrapper redirects the session inputs to that copy.
The four assigned test files are compared byte for byte with the original.
The helper and two additional fixtures have hardcoded temporary roots
redirected to scratch. Keep the full package results separate from
individual targets and ignored reruns. Each command records its own log.

For a cross-group check, `./check.sh joined` calls the lead's assembler
and runs only the inspection cases against that full production module
on all targets. The result goes in joined.json. This uses a default Wasm
stack. The root driver separately owns the all-group suite.

The scaffolding includes 551 lines under oracle/adapter and 1,560 lines
in the other Rust, Python, JavaScript and K harness files,
excluding vectors and build products. None contributes to ported lines.
