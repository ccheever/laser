# Web publication

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR
K_PIN, EXACT3_PIN and RUST_TREE (the pinned Exact3 workspace). Run `./check.sh bench` for paired
release timings. The table is the interface plan. See coverage.csv for what
has evidence. Prefix function names below with web_.

| Rust surface | K counterpart | State and transfer |
|---|---|---|
| Build {app, out, development, fragment} | WebBuild {app, destination, development, fragment} | Publication retains input identities for one attempt |
| ColdEntries {Automatic, Full, CompareDeferred} | WebColdEntries tags 0, 1, 2 | Immutable selection per attempt |
| check, build | check, build | Publication collects errors, only build may request output |
| build_unmeasured, build_with_cold_entries, build_with_page_drawer_for_lab | build_unmeasured, build_with_cold_entries, build_with_page_drawer_for_lab | Publication selects raw sizes, cold mode or page transport |
| build_recorded, build_recorded_with_measure | build_recorded, build_recorded_with_measure | Borrow WebRecording, consume WebPrepared once for publication |
| DevSession, Default, build_observed, build_dev | WebDevSession, dev_session, build_observed, build_dev | Session retains compiler and generation, restores assets only after success, reports lookups on refusal |
| build_in_session | build_in_session | Borrow compiler and start with fresh assets |
| valid_custom_element_tag | valid_custom_element_tag | Borrow UTF-8 tag, no retained data |
| build_embed, build_recorded_embed | build_embed, build_recorded_embed | Validate before compilation, force full mode, publish one module |
| Prepared, prepare_recorded, prepare_checked, build_for | WebPrepared, prepare_recorded, prepare_checked, build_for | Publication discards failed trial, reuses router cache, transfers accepted draft to output |
| fragment_document, bundle_module | fragment_document, bundle_module | Publication writes scoped HTML or JS into caller buffers |

Public module declarations and forwarding exports in lib.rs keep their defining owners.

| Rust exports | K owner |
|---|---|
| build_with_agent_manifest, build_recorded_with_agent_manifest, Measure | output, WebMeasure |
| RustBakeEntry, RustBakeRefusal | data |
| build_record, usage, why | records |
| chunk_api, drawing_layout, edit_timing | chunks, draw, session host |
| route_embed, EmbedBuild | embed, WebEmbedBuild |
| sanitize, sdui, witness | sanitize, surfaces, lower |
| check_session, check_source | census |
| Design, SourceEdit, TokenEdit | design |

Projection owns draft pages. Census owns ordered emissions and refusals.
Output owns filesystem staging and the rename. The compiler and sibling
owners must supply real results before a whole build can cross the adapter.

## Publication boundaries

The publication group owns the selection of entry policy, mode and fallback.
The local names below describe the remaining private boundaries.

| Rust item | K interface | State |
|---|---|---|
| unwrap_script, unwrap_shape_json, sanitize_embed_body | web_publication_unwrap, web_publication_shape, web_publication_script | Temporary UTF-8 windows and two private arenas, released on every return |
| prepare_for, prepare_inner | web_publication_finish, web_publication_regions | Publication decides retry and region policy from sibling facts |
| build_cached, build_for_checked | web_build_dev, web_publication_finish, web_publication_publish, web_publication_close | One session generation lends the cache, publication commits or drops it |
| compile_publication, compile_publication_warned | web_publication_layout_warning | Compiler supplies source spans, publication filters and formats warnings |
| ResolveInput, Compiled | WebRequest, WebCompletion and plan and source map handles | Session owns lookups and compiled data |

This is the interface plan. A name in the table does not imply integrated coverage.

## Running and interpreting the checks

* Run `./check.sh` for Lean, native and wasm builds, Rust harvesting,
  differential replay, faults, bypass controls, the lead join and mixed
  integration. Cargo uses the lockfile in offline mode. Give each run
  a dedicated target outside the Rust source tree.
* `./check.sh k` works with RUST_TREE unset. Both modes run 369 cases
  on native-o3, native-asan-ubsan and Pilot and 174 plus 709 wasm calls.
  The full check also runs eight peer probes. See NOTES.md.
* `./check.sh bench` measures tag, script and diagnostic helpers.
  The paired samples include a Rust repeat. The footprint experiment
  measures fresh processes and compares script bytes on macOS or Linux.
  Run `python3 -B oracle/summary_rss.py` afterward with the same target
  to measure summary peaks separately and generate summary-rss.json.
  Run `python3 -B oracle/file_cost.py` after the default check to compare
  page collection time and peak memory in file-cost.json.
  With the same environment, `python3 -B oracle/handoff_cost.py` uses
  the generated private Rust bodies from the full check and records
  paired page, notes, cache and embed costs in handoff-cost.json.
* Run the individual commands in mutations.json for the sampled sweeps.
  Compare accepted edits with mutation-survivors.tsv. An injected
  nonadvancing loop can reach the mutation runner's timeout.
  The fixed Wasm vectors run first. The three-arm replay runs for
  survivors. Run `python3 -B oracle/file_regressions.py` with TMPDIR
  set to a scratch directory to recheck the three repaired survivors.
  For the four new regressions use `python3 -B oracle/handoff_regressions.py`.
  The default check verifies hashes without running another sweep.
  Historical hashes describe the listed revisions, with the current
  checkout recorded separately. See AUDIT-RESPONSE.md.
* All generated results go under `$CARGO_TARGET_DIR/publication`.
  After a successful run review evidence.json, scale.json, joined.json
  and wasm-policy.json there before copying snapshots. The benchmark
  writes baseline.json and footprint.json. The historical script variant
  in footprint-before.json is described in research.md. The check never
  updates checked-in evidence or vectors.

The lead join uses the original types, embed, history, pages, sanitize
and output groups. History supplies routing_bytes. The isolated build
stages the shared file map, tab emitter, route window and document helpers. The private
Unicode escape predicate is the plan owner's implementation. The check
regenerates its table with the pinned rustc and verifies it byte for byte.

## Scope of the implementation

The build entry functions create a private WebPublication attempt. They
do not run a compiler or renderer. The caller must resolve input handles,
lend an exclusive session and retain its options, recording and manifest
policy for the attempt. A taken cache belongs to the attempt until close.
The publication owner chooses full retry, check completion, refusal or
output. A caller may only cancel before output. Output owns the irreversible
rename. Zero from finish rejects a stale or malformed transition. One
requests full retry, two requests output, three completes a check and four
returns refusal. The caller holds the actual table storage. The model
clears descriptors, it does not free Rust objects.

The byte writers return a signed byte count. A negative result publishes
nothing. The JS module builder gets name and pattern spans from the
history layout and delegates the deployment key to web_window_hash.
The three small module vectors additionally isolate assembly using a
supplied key. The scale comparison and integration adapter exercise the actual deployment key.
The haptic payload is the pinned install text for this call.

The identity writer consumes ordered alternating name and blob ends,
sibling asset frames, optional wasm digest, encoded plan and delivery
bytes. Its 96 bytes are the raw 32-byte router key followed by the
64-byte lowercase input hash. A receiver must reject negative results
before consulting any of those bytes. This API requires one u32-sized
contiguous loan. Integrated Rust retains its streaming digest.

Five build wrappers call K to select the arguments passed to build_for.
The adapter forwards embed validation, policy and byte assembly, fragment
rendering, region and cover policy, fallback and warning selection, refusal
ordering, error summaries and route stylesheet assembly. K issues generation-checked requests for
canonical paths and elapsed time. The host keeps the actual path, I/O
error and Instant in a private synchronous frame. A request is consumed
once. Diagnostic ordering uses a stable merge over three borrowed UTF-8
fields, preserving None before Some("") and retaining the input order
of equal keys. Rust moves the typed diagnostics by the returned indices.
It still uses Rust for compilation, boot, projection, sibling file transforms,
recording, output, envelope construction and compiler and asset storage. The integration fixtures exercise that mixed path.
The standalone Rust bodies remain the authority. The K tests for private
state include stale completion and cache restoration. Rust test counts
in evidence.json describe which suites ran, independently of coverage.csv.

## Live publication decisions

All five functions below share the K definitions in the lead join.
`handoff.lsrk` imports the frozen WebBuild, WebDevSession, WebCensus,
WebEmbedBuild and WebSpan records. No shared declaration changed.

| Rust site | K function | What crosses the boundary |
|---|---|---|
| build_dev and build_observed | web_publication_cached | K takes one generation and selects the compiler observation and measurement mode. |
| build_cached return | web_publication_release_cache | The exit code and asset presence determine the next loan. Stale or repeated completions cannot restore a cache. |
| build_for_checked | web_publication_notes | K indexes borrowed diagnostic strings with WebSpan rows, filters the skipped TypeScript ID and interleaves control and layout messages. |
| prepare_inner | web_publication_page | Viewport and markup have adjacent spans. K merges their offsets, checks the launch split and selects the document, fragment or module writer. |
| build_recorded_embed | web_publication_embed_request | One call transfers a successful embed to the census or writes the usage text. On short output the host retries with more space. |

The page frame and notes must each fit a u32 byte loan. The cache slot
names an Arc in the current host session. The u32 generation cannot
wrap, so a single session cannot make more than 4,294,967,295 loans.
None of the new entry points accepts floating-point arguments.

## Publication files

Each operation borrows flat input and returns a fresh ordered result.
The shared file_map module owns the row definition and map functions.
Each publication root owns the descriptor index. Bodies stay in their
borrowed input until the final write. Unsorted spans use stable merges.
The scripted-name map appends strictly ascending keys.
No loan survives a call. The host uses shared/adapter/file_map.rs for
conversion at Rust boundaries. The mixed Prepared still holds the
result between sibling calls. See NOTES.md for the remaining handoffs.

| Rust operation in lib.rs | K export | Result |
|---|---|---|
| Insert assets, table, snapshot and emitted pages | web_publication_collect | Files and document names. Last value wins, snapshot keys use UTF-8 byte order. |
| Finish split documents | web_publication_seal | Files and names that received a keyboard script. Fragments omit the HTML ending. |
| Insert the missing page if vacant | web_publication_missing | Existing 404.html bytes are preserved. Edit-only and embedded builds skip insertion. |
| Attach development provenance | web_publication_provenance | K forms URL and path keys, sorts and deduplicates ranges, encodes the versioned JSON and replaces provenance.json. |

The two results of collect and seal are concatenated flat maps. The
single u32 cut is written on success. The second map contains empty
values. On any negative return discard both loans. Codes −1 through −5
mean short output, bad text, rejected frame or row, storage failure and
missing published document. The last code reproduces the Rust invariant
panic in the adapter. Paths are UTF-8 and file bodies may contain any byte.

## Scaffolding

The Python, Rust, shell and JavaScript in oracle/ plus check.sh total
3717 lines. This includes 568 lines under oracle/adapter. Fixed K test
sources in oracle/ add 660 lines and the eight probes in repro/ add 111.
These counts exclude data fixtures, generated bindings and vendor files.
None of the scaffolding receives port credit. The linked suites run the library,
Caltrain, LLP 1184, multi-window and the routes dependent. Their original
ignore attributes remain in effect. The shared Node preload redirects the
LLP 1184 temporary directory into the requested scratch directory.

The routes suite runs twice on disposable copies. The default check
requires a passing web run and exact agreement with the live Rust control
on routes, including counts and normalized per-test diagnostics. Only the
five previously observed failures in oracle/routes-failures.txt can be
matched. The actual failures remain in evidence.json. A successful check
of this partial adapter conveys no rung 3 credit. See AUDIT-RESPONSE.md.
The scale check covers 34 bindings. It skips each one, perturbs its
successful result, then separately replaces the observed result with
the independent Rust answer. See AUDIT-RESPONSE.md for the controls. Empty trailing columns in TSV files are significant.
