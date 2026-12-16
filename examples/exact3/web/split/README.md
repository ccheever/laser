# Web data split

This experimental port covers three parts of Exact3's web publisher.
K selects route views, moves declarations between JavaScript modules and
writes the loader and integrity map. The adapter still needs the Rust
compiler, Oxc and the rest of the web publisher. Keep shipping Rust.

## Interface and ownership

| Rust item under web/src/regions | K implementation | Remaining input or owner |
|---|---|---|
| data_arms::ARM_EXPORT, ARM_BYTES | WEB_SPLIT_ARM_EXPORT, WEB_SPLIT_ARM_BYTES | K owns the export spelling and byte threshold |
| data_arms::route_test, frame | web_split_route_test, web_split_frame | K walks the shared plan view, decodes raw subjects and resolves tabs. Rust supplies route name ids, derive owners and test seeds |
| data_arms::split, reach | web_split_arm_source, web_split_arms, web_split_reach | K checks the envelope, finds reachable views and emits stubs and deferred turn code. Oxc parses modules and reparses edits |
| data_library::LIBRARY | WEB_SPLIT_LIBRARY | K owns the immutable name |
| data_library::Use | WebSplitUse in a K arena, then three-word rows checked by web_split_facts | Oxc resolves binding, byte position, write, shorthand, destructuring and call context |
| data_library::Statement | Seven-word rows checked by web_split_facts | Rust supplies declaration spans, scope and hoisting facts |
| data_library::inert, word | web_split_inert, web_split_word | K walks tagged expression rows and checks Unicode word boundaries. Oxc supplies the expression tree and bound names |
| data_library::Dispatch | Four-word rows consumed by web_split_target | Rust supplies test spans, callee and call position |
| data_library::Activation, read | web_split_scope, web_split_bindings, web_split_facts | Oxc and the Rust reader supply symbols and occurrences. K assigns name IDs and sorts and partitions use sites. Rust still owns scopes, syntax and diagnostics |
| Activation::text, uses_in | Source slices and use ranges in web_split_candidate, web_split_uses and web_split_reach | Source and sorted references live through one call |
| data_library::share | web_split_share_input, web_regions_data_library | K checks module count and headers before each read and name conflicts before the next read, intersects and prunes movable declarations and emits handles and bodies. Rust supplies Oxc scopes and reparses results |
| data_library::through, accessor, splice | web_split_through, web_split_accessor, web_split_splice | K orders edits and writes replacements |
| data_split::admitted, shares | web_split_route_rows, web_split_admitted | K calls the pages group’s web_pages_static on render and pages fields and counts distinct routes and static documents. Rust matches URLs, supplies source map and eligibility facts and combines the gates |
| data_split::tab_panel_active_expr | web_split_tab | Rust resolves the parent, scope and item expression |
| data_split::split | web_split_activations, web_split_files, web_split_styles, web_split_group, web_regions_data_split, web_split_open, web_split_document, web_split_census | K rewrites SDUI through surfaces, groups activations, hashes chunks, orders integrity entries, edits documents and appends modules in the shared file map, and emits census JSON. Rust supplies plan facts, sequences phases, converts JSON to Value and installs the returned map |
| data_split::runtime, boot, route_module, chain | web_split_runtime, web_split_boot, web_split_module, web_split_chain | K chooses browser bytes and ancestor order |
| Test-only armed, statement_texts, seeded and both test files | Rust oracle | Original assertions and injected faults stay in Rust |

The file operations import WebFile and the functions of shared/file_map.lsrk.
K owns the index and byte arenas until it returns. An activation request
holds a path span and a half-open document range. Each edit also carries
markup and boot spans. The publisher reads from the original flat map,
applies edits in order, then inserts the ordered module and runtime inputs
if at least one document was scripted. A repeated asset key takes the last
value. The adapter uses the lead's flat and unflat functions. A missing
path returns -4 and failed insertion returns -5. Partial output is discarded.

The caller owns all input tables and lends unpublished buffers. K owns
the contents of its working indexes and output prefixes. No reference
survives a call. The library uses four u32 words per name and two words
per module plus one end offset. Arm movement adds five words per statement
and an end offset per route. Output is accepted only on success. Retry
after capacity failure uses a fresh prefix. The byte writer and file
output buffers stop growing at u32::MAX. The Rust adapter propagates
a negative chain status as an error before converting the length. The host drops the buffers
on return. K returns a staged map. Rust installs it and mutates the census.

The adapter lends one four-word row per occurrence. Each has a name span,
a role and a byte offset. Roles 0 through 15 encode local access flags,
16 marks an unresolved global, and 17 through 20 denote symbols,
declarations, caller names and dispatches. K assigns IDs in UTF-8 order,
stores them by occurrence and sorts uses by offset, ID and flags. It
partitions these uses into half-open statement ranges. A site in a gap
belongs to no statement. The resulting names are sorted UTF-8 spans. Module rows hold body bounds and a statement
range. Statements hold byte bounds, flags and declaration and reference
ranges. References hold offset, name ID and flags. Dispatches carry a
test span, callee ID and offset. See [semantic.rs](oracle/adapter/semantic.rs)
for the exact encoding. The shared plan view uses u32::MAX for absent nodes and arms.
Router and successful selector results use slot plus one. Absent
route indexes use u32::MAX. The producer must supply valid semantic facts.
Shape checks cannot recover missing scope information.

Byte writers return lengths, -1 for capacity, -2 for malformed text or
text spans and -3 for invalid arguments. The arm mover also returns -4
for an invalid turn declaration. Zero can mean no split. Ignore all
scratch on failure. Negative statuses are distinct from binding errors.

## Reproduction

Use the environment in [PORTING.md](../../PORTING.md) and a private
CARGO_TARGET_DIR. Run from this directory in a checkout with its peer
groups and base snapshots. For Rust comparisons, export RUST_TREE pointing
to the Exact3 pin. The harness copies the reference under the target
directory, checks both test files byte for byte and changes only the copy.

* `./check.sh k` builds both targets and runs K tests and Node ABI calls
  without a Rust tree. `./check.sh replay` runs the native and Pilot tests
  against the committed cases. A mutation first runs `./check.sh fast`
  with SPLIT_SOURCE naming the implementation file. This selects only
  relevant replay cases. A passing mutant must then survive the whole
  replay in the same isolated source copy. The check reuses measured
  samples only after matching the input hashes. It lists results
  from earlier work on unchanged files separately as historical.
  The nine explicit witnesses also use content hashes. Their source
  and failing test names are in the evidence.
* `./check.sh verify` adds nine million generated cases, every Unicode
  scalar as an identifier neighbor, wasm test exports and bypass witnesses.
  `./check.sh harvest` refreshes the committed Rust vectors.
* `./check.sh` also checks nine executable mutations, compares a fresh
  harvest with the committed vectors, checks thirteen groups in the lead
  join, compares one million generated selector subjects and one
  million boot inputs with the original Rust functions, samples source mutations and runs the adapter and reference
  suites. It writes [evidence.json](evidence.json) and exits nonzero on
  a new failure or a mismatch against the local stock controls. See [audit response](AUDIT-RESPONSE.md).
* `./check.sh bench` records the optimized paired loader and descending
  census measurements in [baseline.json](baseline.json) and
  [scale.json](scale.json), plus the [file-map crossing](file-cost.json). [scale-before.json](scale-before.json)
  preserves the original algorithm at 2117bd5c38.
* `./check.sh selector-cost` compares the original route selector with
  K using both the full adapter and an already converted plan. The
  [raw timings](selector-cost.json) include the Cargo profile overrides.
  It also times [library extraction](library-cost.json) with both
  implementations parsing and rechecking their outputs through Oxc.
* The adapter links generated safe bindings in a separate Rust library.
  The trace adds the regions group's eligibility implementation in
  scratch for the two admission-only cases. It records completed calls
  by test name. Each binding must cause a failing test when skipped or
  when its completed answer is replaced. A control returns the original
  Rust answer after discarding K's result, which must remove that failure.
  The five-site comparison uses a separate test function in the scratch
  library to compare paths and bytes directly.

The 10 production K files contain 1,472 lines. The harness under oracle
has 3,651 source lines plus 14 in check.sh. The adapter under oracle/adapter
adds 465 lines. The separate repro directory has 81 lines. These counts
exclude manifests, lockfiles, vectors, generated bindings and the unchanged
base snapshot. None of the harness, adapter or reproducer lines counts as
ported.
