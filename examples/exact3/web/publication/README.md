# Web publication

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR
and RUST_TREE (the pinned Exact3 workspace). Run `./check.sh bench` for paired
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

* Run `./check.sh` for the pinned oracle, Lean verification, native release
  archive, wasm build and execution, three-arm replay, seeded faults and
  partial integration. The same command also checks the direct dependency
  join (joined.json) and the native scale comparisons (scale.json).
  `RUST_TREE` points at the unmodified Rust checkout.
  Cargo uses the lockfile and offline mode. The integration run uses a
  private copy under the supplied target directory. Start with an empty
  target directory when changing Rust revisions.
* `./check.sh k` verifies and replays the committed vectors without Rust
  source. Both replay modes check 174 tag and byte results and another
  693 wasm32 calls in wasm-policy.json. The latter include actual
  record arguments for the two overlay state transitions.
  `./check.sh bench` measures the optimized tag and script helpers.
  The raw samples and paired quartiles are in baseline.json.
  footprint.json records fresh-process script timings, peak resident
  bytes and Rust repeats on both small and large inputs. Each pair
  compares the full script output. Run bench on macOS or Linux.
* Run `LIMIT=40 oracle/mutations.sh tag`, then
  `oracle/mutations.sh fragment script bundle` and
  `oracle/mutations.sh entry effects refusal` and
  `LIMIT=4 oracle/mutations.sh admission diagnostics preparation identity`.
  kmutate reports the three equivalent changes in mutation-survivors.tsv
  as survivors. Compare the actual survivors to that list.
* The web join uses the paths in order, the original types.lsrk, the
  lead's embed module and the history, pages and sanitize groups. History brings routing_bytes. The
  isolated stage keeps the history byte helpers and route window writer
  together and drops imports belonging exclusively to other history files.
  The private Unicode escape predicate is the plan owner's unmodified
  implementation. The check regenerates its table with the pinned rustc.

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

The adapter forwards embed validation, policy and byte assembly, fragment
rendering, region and cover policy, fallback and warning selection, refusal
ordering and error summaries. K issues generation-checked requests for
canonical paths and elapsed time. The host keeps the actual path, I/O
error and Instant in a private synchronous frame. A request is consumed
once. Diagnostic ordering uses a stable merge over three borrowed UTF-8
fields, preserving None before Some("") and retaining the input order
of equal keys. Rust moves the typed diagnostics by the returned indices.
It still uses Rust for compilation, boot, projection, page and asset maps,
recording, output, envelope construction, warning attachment and actual
session storage. The integration fixtures exercise that mixed path.
The standalone Rust bodies remain the authority. The K tests for private
state include stale completion and cache restoration. Rust test counts
in evidence.json describe which suites ran, independently of coverage.csv.

## Scaffolding

The oracle and check script contain 2073 lines of source. The adapter
directory contains 325 lines, including the Rust forwarding code,
compiler wrapper, private module comparison and installation script.
These totals exclude data vectors, generated bindings and vendored code.
Neither total counts as K coverage. The linked suites run the library,
Caltrain, LLP 1184, multi-window and the routes dependent. Their original
ignore attributes remain in effect. The shared Node preload redirects the
LLP 1184 temporary directory into the requested scratch directory.

At the recorded pin the default check exits nonzero on the routes
dependent. See evidence.json for all five suite results and
oracle/routes-failures.txt for failure output. Fresh runs preserve Cargo
logs under the publication scratch directory. The full check extracts Cargo results from both passing and failing suites.
The scale check skips each native forwarding call in turn and requires
a failed comparison after the corresponding control passed. See scale.json
and the separate tag control in evidence.json. Keep the empty trailing
fields in TSV vectors. They are part of Rust's output.
