# Static web pages

This is the pages group of the [web plan](../PLAN.md). All three
production rows are partial. The linked experiment replaces selected
Rust bodies with live K calls. See [coverage](coverage.csv) for the
evidence level of each file and [research](research.md) for limits.

## Interface and ownership

All public production items have crate visibility. K names in the table
omit the common `web_pages_` prefix unless they start with `web_` or
`WEB_`. The tables describe the linked implementation.

| Rust item in static_pages | K operation | State and outstanding work |
|---|---|---|
| valid_root | valid_root | Borrowed fragment id, no retained state |
| literal_escape_redirect_row | redirect, row | K writes escaped pattern and complete 308 object. Rust converts it to Value. |
| parse_exact_paths | host | Rust lends the manifest field. K chooses the capability or refusal. |
| is_scalar_session, live_route_arms | scalar, arms | K selects eligibility. Regions evaluates guards. |
| project_node_markup, live_node_markup | markup | K selects content, deferred refusal or omission. Rust calls markup and census. |
| is_static_pages_route, has_static_pages | static, any | Rust supplies route rows without decoding arguments. K tests the flags. |
| expand_route_documents | segments, route_table, request, route_run, answer, web_static_pages_read | K validates the list of string arguments, encodes path requests, runs the vendored router and decodes its replies. K serializes exact_route::Table from projected fields. Rust iterates spans, owns the output vector and handles oversized route requests. |
| push_static_documents | push, row | K owns the sort tables, locates the first collision and writes JSON. Rust commits the accepted prefix. |
| enumerated_urls | enumerate | K sorts and deduplicates. Rust takes ownership of the selected strings. |
| check_url_continuity | literal, continuity, removed | K selects literal routes, matches redirects, counts dropped URLs and writes both messages. Rust packs the tables and selects the fallback name. |
| refuse_external_pages | issue, external, web_records_diagnostic | K emits the reason and records builds the diagnostic. Rust transports the typed value. |

| Rust item in head | K operation | State and outstanding work |
|---|---|---|
| field, enabled | field, enabled | K selects the head property tag or presence over immutable plan facts. |
| helper, patch_end, simple_patch | web_head_emit, patch_end, patch | K holds the helper bytes, chooses the patch and requires one hook. Rust supplies the resource-quoted title and maps the static patch string. |
| DEFAULT_LIMIT, MAX_LIMIT, parse_closure_limit | WEB_PAGES_DEFAULT, WEB_PAGES_MAX, limit | K validates and narrows. Rust retains constants for the crate interface. |
| KnownUrls, new, with_limit | known, entry, admit, overflow | Rust allocates bytes and offsets and supplies initial exclusion flags. K checks membership and credit and commits the bytes, sentinel and concrete count together. |
| populate_cold_urls, entry_documents, cold_documents | entries, routes, populate, query_free, frontier, cold, enumerate, admit, file, path_head, row, prepend | K schedules boots and admissions, checks dependencies, strips fragments, orders targets and writes the reverse prefix directly from URL spans. Rust performs boots, traverses views, validates addresses and owns typed documents. |
| apply_statuses | apply, json_error | K imports WebFile, looks up routes.json, edits direct rows, skips redirects, handles the 404 entry and serializes with base JSON. The host isolates routes.json and converts wide JSON to rows for K status lookup. |

| Rust item in native_route | K operation | State and outstanding work |
|---|---|---|
| Proof (Static, NotCandidate, Refused), is_static | candidate, is_static, settle | Rust holds the enum. K consumes declaration-order tags, with 3 for absent. |
| NodeLocation (node, file, line, column) | name and the location-presence input of web_native_route_prove | Rust projects the source map. K emits the node and any present fields. |
| SlotReason (Owner, Persist), LinkEffect (Request, Command) | web_native_route_prove, probe | K distinguishes the causes. Rust attaches typed payloads. |
| Reason (Resource, Mutation, Slot, Timer, PendingRequest, StateBinding, UrlInputBinding, Handler, LinkEffect, LinkSlotWrite, LinkFailed, BootFailed, UnmappedNode, MissingOwner, Unproved) | web_native_route_prove, timer, pending, affected, handler, probe, resolve, reason_json | K selects proof stops and emits all 15 tagged objects, including flattened locations. Rust supplies engine outcomes and converts the K packet to the caller’s Value. |
| SplitOutcome (shells, stripped, scripted, verified_template_modules) | split | K determines script retention. Regions owns the collections and template verification. |
| RouteRecord, new | record | K calculates skip and script bits. Rust holds the URL, file, proof and flags. |
| prove, settle_reasons | closure, written, visible, web_native_route_prove, navigate, probe, resolve | K owns the proof stack and cycle flags, orders navigation probes, propagates effects, walks initializers and selects the last assignment per filename. Rust walks views, evaluates actions in Scope and converts the final K rows to the required BTreeMap. |

[Integration notes](NOTES.md) specify the packed inputs. Each call borrows
UTF-8 and fixed-width slices for its duration. Writers return the written
prefix size or a negative status, typically -1 for capacity, -2 for text
and -3 for a bad tag or shape. Only publish on success. Discard all
scratch after a trap. The cold owner keeps its committed prefix across
a rejected admission. No K loan survives a call.

## Checks

Source the lane environment and run `./check.sh` here. In other checkouts
supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN,
EXACT3_PIN, RUST_TREE and the pinned Rust toolchain. The harness needs
Python 3, Cargo, Node and kmutate. It uses Cargo’s JSON artifact stream
to link the pinned exact-plan, exact-route and serde_json. Build products go under
scratch.
On macOS the Laser test linker uses the installed SDK 26 if SDKROOT is
unset. Full Cargo runs disable networking, including loopback.

* `./check.sh` verifies and builds native and Wasm, compares Rust vectors,
  runs one fault per export and 40 kmutate seeds per edited K file,
  then runs the reference and linked crate and dependent. The mutation
  gate keeps the literal SURVIVED status for equivalent changes listed in
  [the ledger](mutation-survivors.tsv). Other survivors fail the check.
  It writes [evidence.json](evidence.json) even on failure. The integration
  comparison rejects new failures, missing tests, missing traces or changed
  ignore counts. Rung 3 also requires clean suite exits. Failure excerpts
  are in [oracle/failures](oracle/failures). All implementation modules
  retain compiler, input and result hashes and 40 outcomes each in
  [retained.json](oracle/retained.json).
* `./check.sh k` uses committed vectors without the Exact3 tree.
  `./check.sh differential` also checks the extracted Rust leaves, generated
  cases and file mutations, writing pages-tmp/differential.json under
  CARGO_TARGET_DIR. The full check additionally recaptures the test inputs.
* `python3 -B oracle/invalidation.py` simulates file changes in memory
  and checks which mutation results expire. It also checks owner drift.
* `./check.sh bench` prints paired optimized fragment validation timings,
  checksums and process peak memory. [Raw sample](oracle/baseline.txt).
* For split runs only, `oracle.results.reference()` with oracle on
  PYTHONPATH and TMPDIR set to the same pages-tmp directory prepares the
  stock logs. `./check.sh compare` reuses those logs. Use the default
  command for a clean audit.

## Scaffolding

The top-level K sources define the pages implementation. The join also
uses the plan owner's debug escape table and the lead's shared WebFile.
The bridge installs into a disposable Rust tree. It retains the original
module tests and the source intervals listed in oracle/adapter/install.py.
None of the bridge, vendored modules, generated bindings, Rust drivers,
fixtures or tests counts toward the ported production total.

### Line counts

The eight top-level K files contain 1,336 lines. The following
counts include comments and blank lines and exclude generated scratch
files, logs, vectors and dependency copies.

| Scaffolding | Lines |
|---|---:|
| Adapter Rust | 1,615 |
| Adapter installer and embedded templates | 154 |
| Rust drivers and observer fragments | 2,189 |
| Python drivers | 1,412 |
| K replay tests | 732 |
| Wasm runner | 15 |
| Shell scripts | 22 |
| K reproductions | 29 |
| Reproduction driver | 14 |
