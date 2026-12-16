# Web pages blockers

## Three source files remain partial

Each top-level K example under [repro](repro) runs the production K decision with
two possible responses to the same request. Run
`PYTHONPATH=oracle python3 -B repro/run.py` from pages with the lane
environment. The compiler returned
`"ok":true,"passed":3,"failed":0,"pilot_fuel":5000000,"fuel_exhausted":0,"arms":["native-o3","native-asan-ubsan","pilot"],"failures":[]`
(elapsed time omitted). These are missing data providers at the web
interface. There is no compiler rejection. The shares below count the
inclusive source intervals directly affected at the Rust pin. Other
Rust transport and ownership work remains outside those intervals.

| Rust path | Essential missing capability | Directly affected Rust lines |
|---|---|---|
| web/src/head.rs | Boot an indexed document and enumerate effective view roots and children with activity and Href properties | 244–263, 20/517 (3.9%) |
| web/src/native_route.rs | Execute a lowered navigation action against the settled evaluator Scope with slot, derive, route, send and command operations | 472–536 and 720–751, 97/902 (10.8%) |
| web/src/static_pages.rs | Materialize site content or its deferred diagnostic from a plan, settled text and row bake | 98–146, 49/327 (15.0%) |

* [Head boot](repro/head.lsrk) shows why a missing boot cannot be
  acknowledged with an empty batch. The facts group's plan still needs
  engine boot and snapshot.rs has no K implementation in its ledger.
  Rust boots, walks the view and validates addresses. K advances the
  queue, orders targets, commits admissions and composes the row prefix.
  K edits and publishes routes.json through WebFile. Rust retains typed
  documents, converts the manifest Value and supplies the wrong-root
  Vec visitor error. The adapter now sends only routes.json, batches
  document prefixes, quotes long fields in pieces and ranks keys across
  fragments. Large JSON carriers still need host Value decoding and
  reassembly. The final rank table and its row count must fit K slices.
  Forced small budgets exercise fragmentation. Physical multi-gigabyte
  storage and exhaustion of the proof arena remain unverified.
* [Probe](repro/native_route.lsrk) requests lowering then evaluation.
  Reading a handler body cannot determine which effects occurred.
  Rust supplies the snapshot, opcode facts, source locations and Scope
  execution. K owns the frame stack, cycle marks, target order, effect checks,
  shell association and last-write selection. A K arena of WebRouteRecord
  holds the settlement map. K writes all reason objects. Rust retains
  the engine’s proof payloads and phase scheduling, materializes the
  final BTreeMap required by build_entry and converts the K packet
  into a serde_json::Value. No reason type derives Serialize in the adapter.
* [Content](repro/static_pages.lsrk) separates content failure from a
  deferred row refusal. The shapes group supplies K presentation and
  row decisions, while its URL lowering, syntax cache and Value projection
  remain partial. Rust still obtains content, applies census changes,
  evaluates route guards and supplies writable slots. K decodes the
  binary list of page segments, owns the ordering and merge tables and
  serializes the route table, constructs route requests and composes
  diagnostics through records. Rust projects plan fields, converts JSON
  rows and retains the external projection-error conversion. When
  the combined request may exceed the router's single-slice input,
  Rust calls the original typed router. A streamed route provider is
  still needed to eliminate that fallback.

## Integration gate

All five assigned test files reach K. Four active pages.rs cases do so
through the separate K location overlay. The ignored publication runs
explicitly through pages. root-static.rs line 251 reports
`index.html.brotli=3055/3054` in the stock and linked runs. The full stock web and
dependent suites fail on missing bin/esbuild, local server startup
under network denial, differing recorded keys, size and script
assertions and other fixtures. The offline rule includes loopback.
No fixtures, ceilings or tests were relaxed. See [assertion excerpts](oracle/failures).
Matching failures still prevent rung 3. The comparison fails on a new
test failure or a missing target even when stock also fails. The earlier
stock mechanism matrix failure passed on an isolated rerun. On Update 7
the linked matrix failed in both full runs with two BadColor diagnostics
per run. The binaries agreed on all 2,701 matrix records in one isolated
pair. A second pair with normal capture failed on stock alone. The
variation remains unexplained. Both stock and linked failed the matrix
on the unchanged ownership baseline. The gate still rejects new linked failures. See the [historical stock log](oracle/stock-matrix-repeat.txt)
and [paired retries](research.md#update-7-matrix-variation).

## Friction

* Calling `table.as_slice()` on Arena[WebRouteRecord] reported LSR0107.
  Passing the arena to a Slice[WebRouteRecord] parameter reported LSR0105.
  The sorted walk borrows `table: Arena[WebRouteRecord]` directly. A
  read-only record prefix loan would let it accept contiguous rows from
  either storage owner.

* Rust KnownUrls::insert couples set membership and credit. The shared
  ABI provides synchronous scalar and slice calls. The implementation
  uses `web_pages_admit(url:, edit bytes:, edit ends:, edit state:, edit index:)`
  with an uncommitted last offset. A fallible owned UTF-8 table with
  atomic append and a retained handle across boots would replace the
  host vectors. This is an interface and ownership gap.
* K named arguments must follow declaration order. The attempted call
  `web_pages_candidate(selected: true, router: true, build: true, pattern: b"/", pages: b"")`
  produced `[LSR0109] named argument \`selected:\` does not match parameter \`router\` of \`web_pages_candidate\` (possible swapped arguments!)`.
  Reordering router before selected works. Accepting reordered labels
  would let the replay follow the Rust observer's field order.
* I used offsets, two ordinal arrays, stable merge and a first-conflict
  scan for BTreeSet and HashSet insertion. A fallible shared ordered set
  over WebSpan rows with an insert result would simplify both the
  publication and known-URL paths.
* The nested timer frontier was slow to verify. Moving the gate and key
  read checks to web_pages_timer_reachable kept the same fixed point
  and reduced time spent on the combined verification run.
* The first native test link reported `ld64.lld: error: could not load
  TAPI file .../libSystem.tbd: malformed file` followed by
  `error: unknown target` for arm64e.x1-macos. Selecting installed SDK
  26 only for the test linker works without changing K. This was a host
  tool mismatch. A bare library search path also allowed Cargo to reuse
  an old bridge. A local path dependency now tracks four archives. Reusing
  the build script across two scratch workspaces still selected an old
  path and led to `Undefined symbols for architecture arm64`, including
  `_laser_web_pages_answer`. The temporary package version now includes
  a digest of its directory and libraries. The build script reads
  CARGO_MANIFEST_DIR at execution.
* For a route table I wanted a borrowed typed plan and a K list of text
  spans. The implemented wire reader passes data and an edit slice of
  u64 offset/length pairs. Pinned exact-plan checks both malformed input
  and every returned span. The full table still crosses as JSON.

* I tried to borrow `Arena[u32]` with `let parts=buf.as_mut_slice()`.
  Run `laser check repro/arena/loan.lsrk` for that separate compiler
  example. The output under Update 6 was

      [LSR0107] Error line 5:2 (173..201): unknown Arena method `as_mut_slice`
      [LSR0107] Error line 6:2 (203..218): unknown method `at` for this receiver

  The merge writes directly to `ids[i]` and `tmp[k]` instead. Passing
  a mutable numeric arena into a helper works. A borrowed mutable
  numeric prefix, like the existing byte view, would simplify reuse.
