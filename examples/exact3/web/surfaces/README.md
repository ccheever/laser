# Static web SDUI

The interface follows the [web plan](../PLAN.md). Coverage records which
parts run. Each call owns its private scratch until return. The caller
lends immutable UTF-8 bytes, span rows and exclusive output storage. K
chooses the published prefix. Discard scratch on any negative result and
retry the entire call on capacity failure. No references escape the call.

| Rust item under web/src/sdui | K counterpart | State and release |
|---|---|---|
| publish, stream, webview | publish, stream and asset sources in the joined module | No module state |
| HOST_CORE_MJS, CELL_GRAPH_MJS, CHART_MJS, MATH_MJS, DIAGRAM_MJS, SURFACE_HOST_MJS | web_surfaces_asset tags 0 through 5 | Immutable source bytes |
| CHUNK1_MAX_BROTLI, CHUNK2_MAX_BROTLI, CHART_MAX_BROTLI, MATH_MAX_BROTLI, DIAGRAM_MAX_BROTLI | web_surfaces_limit tags 0 through 4 | Immutable byte ceilings |
| COMBINED_MAX_BROTLI, COMBINED_WITH_CHART_MAX_BROTLI | web_surfaces_limit tags 8 and 9 | Combined ceilings |
| emit_module_js | web_emit_module_js | K retains quote, escape and previous byte during emission |
| brotli_size | web_surfaces_brotli_size | K emits the request bytes, quality 11 and window 22 for the foreign encoder |
| webview::WEBVIEW_BRIDGE_MJS, WEBVIEW_BRIDGE_MAX_BROTLI | web_surfaces_asset and web_surfaces_limit tag 6 | Immutable bridge and ceiling |
| webview::webview_bridge_brotli_bytes | web_webview_bridge_brotli_bytes | K selects the bridge and emits the request |
| stream::EXACT_STREAM_MJS, EXACT_STREAM_MAX_BROTLI | web_surfaces_asset and web_surfaces_limit tag 7 | Immutable bootstrap and ceiling |
| stream::exact_stream_brotli_bytes | web_exact_stream_brotli_bytes | K selects the bootstrap and emits the request |
| stream::sha256_b64 | web_sha256_b64 | chunks handles single slices, web_surfaces_sha_part carries K digest state across larger inputs |
| stream::StreamingHeadConfig | WebStreamingHeadConfig | Caller lends import triples, source, optional CSS and origins |
| stream::StreamingHeadOutput | WebStreamingHeadOutput | K commits head, policy, map hash and SRI together |
| stream::emit_streaming_document_head | web_emit_streaming_document_head | K orders imports and integrity, escapes, hashes and admits CSP |
| (fields beyond one packed slice) | web_surfaces_head_start, web_surfaces_head_step, web_surfaces_head_finished, web_surfaces_head_part | K names each window it reads and carries phase, counters, SHA-256 block and escape state in caller loans |
| stream::emit_deferred_slot_template | web_emit_deferred_slot_template, web_surfaces_error | K checks ID and body before emitting a template |
| publish::plan_uses_sdui | web_plan_uses_sdui | Facts lends fetch headers and semantic literals |
| publish::push_surface_attr | web_push_surface_attr | Projection appends K's selected attribute |
| publish::rewrite_dynamic_styles_to_cssom | web_rewrite_dynamic_styles_to_cssom | K owns replacements and the whole-input idempotence check, including web_surfaces_css_part |
| publish::attach | web_surfaces_attach | web_surfaces_payload chooses body access. K owns the draft file table, region edits, document updates and manifest |

Run `./check.sh` with RUST_TREE pointing at the pinned checkout and the
compiler and build environment in PORTING.md. Use `./check.sh bench`
for paired measurements. The three workloads below use fresh result storage on each call and
consume the entire output. The benchmark reports elapsed nanoseconds
and combined process peak RSS.

### Measurement plan

Before measuring, compare the safe-island template, a Unicode module,
and style rewriting with a fresh result on every call. Alternate Rust and
K order across seven measured pairs after warmup. Consume every byte.
Repeat the Rust workload for a noise control. Report the median paired
change and the range of the seven changes. Record combined child peak
RSS and output capacity separately. A range crossing zero cannot support
replacement. Treat integrated build costs as unresolved until measured
with the other web groups.

### Calling the writers

All span tables use pairs of u32 words (start, byte length). Slice lengths
are u32. Output lengths are i64, with -1 for capacity, -2 for malformed
UTF-8 and -3 for malformed rows or tags. CSP codes -4 and -5 mean invalid
digest and invalid frame origin. Template errors -6 through -8 have
public messages from web_surfaces_error. The adapter maps these codes
to the three static strings required by the Rust return type.

* web_emit_streaming_document_head takes spans for URL, CSS, sorted
  (specifier, URL, digest) triples and frame origins. CSS presence is a
  separate flag. Reserve at least two scratch words per script hash,
  style hash and origin. Four cumulative ends partition the output.
* When the fields or the output would pass u32::MAX, the adapter switches
  to head.lsrk. web_surfaces_head_start takes the import and origin counts
  and the CSS flag and zeroes a 32-word state. Each web_surfaces_head_step
  receives the windows of the two fields named in state words 1 to 4
  (field index and u64 offset, all ones for none), with bit 0 and bit 1 of
  ends marking a window that reaches its field's end. A window that does
  not end its field holds at least web_surfaces_head_part bytes. K returns
  the bytes written for output state[5] (head, policy, map hash, SRI in
  that order) and refuses frame origins before writing anything. It sorts
  integrity URLs by windowed comparison, streams JSON through sanitize's
  part escaper and its own buffered SHA-256, and splices the origins into
  the chunks policy at frame-src. The host keeps the fields and appends.
  Only a nonnegative length commits those fields.
* web_surfaces_attach takes a byte store, spans for each path and binary
  body, the number of files, then document paths in strictly increasing
  order at the end of the same span table. Binary files may contain
  invalid UTF-8. The K draft owns a heap, a sorted four-word file index,
  a manifest buffer, four byte workspaces, scratch spans and two rename
  tables. Each rename takes eight words. Each successful call returns
  the number of active index rows, each a path span and data span over
  the heap. Only these rows are published. The caller may discard all
  temporary buffers after consuming them. Rejected work commits nothing.
* web_surfaces_payload takes a path and sorted document spans. Mode 0
  retains the old value without copying it across the ABI. Mode 1 lends
  bytes to K. Mode 2 supplies an empty placeholder for an asset that
  K will replace. The adapter moves mode 0 values into the returned
  table only after success. Every other published value comes from K.
* The three compression calls return an emitted length and fill a
  two-byte options buffer with quality and window size. The adapter
  runs the foreign Brotli encoder through brotlic and counts the bytes
  copied into an I/O sink. The static variants take no source argument.
* For long modules, web_surfaces_module_scan records absolute trim
  bounds and web_surfaces_module_part continues token emission. SHA
  uses 64-byte-aligned interior windows. The template scan defers a
  closing tag error until later script matches have been ruled out.
  CSSOM scans for an existing rewrite before its emission pass, with
  web_surfaces_css_lookahead extra bytes across interior boundaries.
  The caller lends the windows and retains the per-operation state
  arrays unmodified between calls. A failed emission publishes nothing.
* Frame origins, semantic tags and header predicates have finite match
  lengths. web_surfaces_probe_bytes gives a UTF-8 prefix budget. Every
  truncated prefix exceeds the 263-byte maximum accepted origin, even
  after backing up three bytes to a character boundary. Plan facts are
  batched at 4,096 span words. Other head fields are preserved in full.

### Checks and scaffolding

Supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE, K_PIN and EXACT3_PIN. Use Rust 1.100.1. Cargo runs offline
and locked. Keep the reference and test builds in separate directories
under CARGO_TARGET_DIR to avoid a path dependency being replaced while
the Rust oracle links. The command also accepts the
shared environment with EXACT3_BASE as the read-only Rust source and
creates missing output and cache directories in temporary storage.

The runtime adapter runs on a scratch copy. The build reconstitutes the
eight immutable module files and all ceilings from K. It checks them and
the active account script against the original bytes. Unrelated web code,
plan resolution, host buffers and the foreign call remain outside K.
The 1,974 lines of oracle source at the top of oracle/ and the 496
lines under oracle/adapter (including probes and the wrapper) are
scaffolding. Counts exclude vectors, generated files and reproducers.

| Command | Scope |
|---|---|
| ./check.sh | Rebuild vectors in scratch, compare with the committed answers, run differential checks and unmodified integrated suites, write evidence.json in scratch and require every Cargo failure to recur on stock Rust at the same panic site |
| ./check.sh replay | Replay committed vectors and K refusal cases without a Rust tree |
| ./check.sh portable | Also build native and Wasm with Lean, run Wasm in Node and check the combined mutation |
| ./check.sh differential | Include the pinned Rust reference, thirteen generated comparisons and batched publication, per-entry skip and replacement controls, a 1 GiB publication, a forced retry and the lead join. Write differential.json in scratch |
| ./check.sh mutate | Sample five changes per production K file |
| ./check.sh audit | Apply kmutate’s default budget to each K file listed by a complete row, require the full differential on each candidate that survives the initial replay, then check the survivor ledger |
| ./check.sh p2-auth | Use the lead join to emit the account script from K, compare with auth.js and run the P2 auth case in isolation |
| ./check.sh verify-audit | Verify the current sweep against its input hash, pins and survivor ledger |
| ./check.sh bench | Rebuild the archive and print the paired samples and RSS |

The check writes under `$CARGO_TARGET_DIR/surfaces`. Each mutation gets
a private subdirectory. The caller can set `SURFACES_WEB` to the parent web
directory when testing a separate copy of this group. The campaign does
this automatically. When an environment script is needed for each child
shell, set `SURFACES_TEST_ENV` to its path. A copied program must pass the
same differential check as the original, including the seeded comparison,
the million-input generator, the adapter and the joined web build.
The integrated Cargo suites run separately under the default command.
The control reruns the failing tests by exact name against the unmodified
tree. Different failure sets, missing results or changed panic locations
fail the check. Cargo exit codes and ignored counts remain visible.

See [evidence.json](evidence.json) for the current result and
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the changed vectors and
mutation results. Reports are copied into the repository explicitly.
[audit-ownership.json](audit-ownership.json) covers the three window and
request files at the preceding revision, against a hash of the whole test
graph. Later sweeps (audit-payload.json, audit-assets.json and
audit-stream.json) record a hash per swept file: the compiler and Rust
pins, the file's own text, check.sh, the vendored and linked K and the
lead's shared inputs. The default check verifies every such record before
running the suites, so an unchanged file keeps its sweep across edits to
other files. The tests and vectors are not in that hash. They only grow,
and each check replays all of them and records the counts. The original
campaigns remain in [audit.json](audit.json) and
[mutations.json](mutations.json). Pass file names after `audit` to limit
a repeat to changed files.

Nine vendored modules match snapshot 007 byte for byte. Each join checks
against the newest snapshot. Workspace growth saturates at u32::MAX.
Module, digest, deferred template, CSSOM and streaming head calls can
span many slices. The mutable publication draft still uses a single store
per slice, as does the shared file map it would publish into. The
reference can answer on larger inputs, so publish.rs stays partial. See
[NOTES.md](NOTES.md) for the paging request.

### Reproductions

Run these from this directory with the check environment. The Python
trials reuse the native archive from the default check and require a
64-bit host and several GiB of available memory.

* `python3 -B repro/large_input.py` compares module, compression and digest
  results across the 4 GiB boundary. Append `single` for the direct
  maximum-length test that refuses the module line 82 survivor.
* `python3 -B repro/packed.py` compares publication of a 4 GiB opaque file
  and refusal of a 4 GiB frame origin against Rust.
* `python3 -B repro/head_large.py` compares a head with a 2^32 + 1 byte
  style against Rust through the windowed path, by output lengths and
  digests. It needs about 16 GB.
* `"$LASER" test repro/packed.lsrk --json` deliberately overflows one
  packed length. It isolates the descriptor limit.
* `"$LASER" check repro/p2.lsrk` requests a settled build. Its provisional
  entry is missing. The publication entry web_build starts a job.
