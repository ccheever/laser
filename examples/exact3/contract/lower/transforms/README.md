# Contract lowering transforms

This group owns the following interface under the parent PLAN.md. See
coverage.csv for current evidence. A row in the table alone earns no credit.

| Rust | K | State and publication |
|---|---|---|
| native::is_module_tag | cl_is_module_tag | Borrows one UTF-8 name synchronously. Invalid bytes cannot pass the ASCII grammar. |
| native::module_tags, module_tags_in | cl_module_tags, cl_module_tags_in | Job lends component views. K publishes occurrence IDs in walk order, retaining duplicates and spans. |
| native::names_tokens_outside_views | cl_names_tokens_outside_views | Reads design, source and view projections from one job. |
| native::tag, leftover, declared, split_declared, refused, name_the_fix | cl_native_tag, cl_native_leftover, cl_native_declared, cl_native_split_declared, cl_native_refused, cl_native_name_the_fix | K partitions attribute IDs and chooses ordered diagnostics. Caller owns the source attributes. |
| native::check_command, Lowerer::native_bindings | cl_native_check_command, cl_native_bindings, cl_native_program, cl_native_prop_step | K checks target identity and repetition, orders props and stages plan edits. The builder owns completed code and handlers. |
| native_typed::DeclaredView and its extension, props, required, defaults, events | ClDeclaredView in ../types.lsrk | The job owns the five indexed fields and lends a generation for each query. |
| native_typed::EVENT_MARKER | CL_EVENT_MARKER | Immutable K bytes. |
| native_typed::declared, declarations, used_extensions, declares_prop | cl_native_typed_declared, cl_native_typed_declarations, cl_native_typed_used_extensions, cl_native_typed_declares_prop | K selects declarations and ordered extension IDs. |
| native_typed::fits, receives, names_case, Lowerer::prop_schema, view_event | cl_native_typed_fits, cl_native_typed_receives, cl_native_typed_names_case, cl_native_typed_prop_schema, cl_native_typed_view_event | K owns variance, schema walk, event marker and parameter checks. |
| a11y_merge::needs_pass, lower_a11y_merge, lower_a11y_merge_with_templates, component_template, mark_merged_view | cl_a11y_merge_needs_pass, cl_a11y_merge_inputs, cl_lower_a11y_merge, cl_lower_a11y_merge_with_templates, cl_a11y_merge_component_template, cl_a11y_merge_mark_merged_view | K owns bottom-up merge frames, label expressions, hide edits and errors. |
| chrome::needs_pass, lower_chrome | cl_chrome_needs_pass, cl_lower_chrome, cl_chrome_loop, cl_chrome_vertical, cl_chrome_route_arm | K owns route bindings, scroller and tablist selection, edits and errors. |
| swipe_rows::expand_row_deletes, grouped, cells, unplaced, stray | cl_expand_row_deletes, cl_swipe_rows_visit, cl_swipe_rows_inputs, cl_swipe_rows_identity, cl_swipe_rows_grouped, cl_swipe_rows_cells, cl_swipe_rows_unplaced, cl_swipe_rows_stray | K owns placement, expansion, warning and attribute order. Grouped styling belongs to groups. |

The caller supplies disjoint storage and releases scratch on every return.
A capacity refusal discards unpublished writes. Retry from the original
projection with more space. A trap abandons the generation. No borrowed
pointer escapes a call. Rust test adapters live under oracle/adapter.

## Running the checks

Use the environment in [PORTING.md](../../../PORTING.md). The full
`./check.sh` reads LASER, LASER_LEAN_CHECK, K_PIN and EXACT3_PIN.
Set RUST_TREE to a pinned Exact3 checkout or supply EXACT3_BASE.
Select the pinned Rust toolchain with RUSTUP_TOOLCHAIN. Run each
concurrent full check under a separate CARGO_TARGET_DIR. Cargo can
release the build lock while rustdoc is still loading dependencies.
When omitted, the target root is a new temporary directory and the
default LASER_CACHE_DIR lives under that root. The test profile defaults
to CARGO_PROFILE_TEST_DEBUG=0, retaining debug assertions. Set the
variable explicitly to request symbols. The benchmark disables release
LTO when linking the Rust library to its standalone driver.

* `./check.sh` writes fresh evidence.json in the printed scratch
  directory under CARGO_TARGET_DIR/transforms/final. The checkout
  stays unchanged. Compare this evidence with the tracked copy when
  refreshing a pin. In a full Git checkout the default command also
  runs `npm run check`. The crate lead stages only the lowering sources
  and base snapshots. Evidence records the unavailable repository
  gate there.
* `./check.sh k` builds the library and runs all replay, fault and Wasm
  checks without a Rust tree. `./check.sh replay` runs the three-arm
  replay alone.
* `./check.sh record` writes Rust answers to the same scratch directory
  for comparison with oracle/vectors.tsv.
* `./check.sh bench` benchmarks module admission. Cargo's artifact
  messages supply both Rust dependency and proc macro paths. The
  driver reads the child process high-water mark with Python resource
  and converts macOS bytes to KiB.

## Joining and calling

The lead supplies the frozen types, syntax records, byte and name
primitives and tags. For standalone checks use the eight files under
vendor/base from snapshot 006. The check compares each file with the
published snapshots, prints the newest matching number and rejects
an unpublished copy. The aggregate needs base.txt's number, pull and
json after its common base prefix. Run
`python3 -B oracle/join.py --body` for this group's
production bodies, or omit `--body` for a standalone source including
the prefix. Stage ../types.lsrk beside the latter. The join imports
ClDeclaredView, ClDiagnostic and ClOperand from that sibling. check.sh
stages it automatically. Exported functions borrow slices and return
scalars.

* A pool ID denotes a little-endian u32 byte count followed by that
  many bytes. The entire entry including the length and the preceding
  pool must fit in u32 before the adapter writes it. Text is UTF-8. Missing IDs use 0xffffffff. Declarations
  contain the key followed by the five ClDeclaredView fields. The
  required and default table IDs index the same job as the supplied
  binding rows. Type projections retain list and option nesting,
  enum case lengths and record names. Shape rows refer to their
  field ranges by word offset.
* cl_native_typed_action returns an action state in the upper word
  and a parameter table ordinal in the lower word. The event check
  returns a diagnostic number and the length of the marker or error.
  Both the emitted schema JSON and its escaping come from K.
  cl_native_bindings returns the ordered event prefix before a refusal,
  then the sorted prop program on success. cl_native_prop_step takes
  inference, schema and compilation results at their original call
  boundaries. cl_native_binding_error supplies refusal text.
  cl_native_program takes a zeroed four-word cursor. Keep it with the
  ordered binding rows. Perform the requested builder or type operation
  once and return its result on the next step. A failed operation
  terminates the job. See native.lsrk and oracle/adapter/native.rs for
  the opcodes and the Rust publication example.
* A tree has twelve words per preorder entry. Each list frame is
  kind 13, with an exclusive end ordinal and a parent, so an absent
  branch and an empty branch remain distinct. See tree.lsrk for all
  fields. Each attribute occupies four words. Spans and expressions
  retain occurrence identity in the borrowed syntax generation.
  Never reuse a handle in a different generation.
* Accessibility and chrome publish six-word instructions after two
  header words. The cursor is valid on success only. Ops 1–17 build
  expressions, 18–20 hide, remove or label an element, and 21 reports
  an error. Ops 30–35 insert the scroller ID, navigation link, head,
  bar, route condition and display edit. Op 39 reports a chrome error.
  Ops 50–55 assemble the route expression in postfix order. The
  chrome classifiers read expression triples containing kind, exclusive
  end and payload. cl_tx_render supplies text, separators and suffixes.
  cl_a11y_merge_inputs selects templates and indexes the last occurrence
  of each binding. The syntax producer supplies the substituted handle.
* Swipe expansion takes the current row context and yields the
  requested operation. After that operation the caller supplies the
  expanded element's list facts. K computes the child context and
  advice flags, deduplicates warnings by source coordinates and
  partitions grouped attributes. cl_swipe_rows_parts stages content,
  button and scroll attributes in that order. cl_swipe_rows_visit
  requests a mutable node slot, with a stack of three-word frames
  after the count. Pass the new child range back after applying edits.
  cl_swipe_rows_inputs selects lists, delete anchors and styles.
  cl_swipe_rows_identity compares preorder expression triples with
  metadata in the pool, ignoring spans and type ascriptions.
  Numeric comparison returns Rust equality as a boolean. Signed zeros
  compare equal and NaNs compare unequal regardless of sign or payload.
  There is no floating-point result bit pattern to compare.

## Host boundary and evidence

The five rows cover decisions made inside the assigned modules. The
test adapter projects slices of Rust syntax and types, lends node slots,
and constructs Rust objects from K results. The linked tests still use
the surrounding job's syntax inline operations, grouped row styling,
class expansion, cell classification, type inference, expression compiler
and Plan builder. These producers are outside the five source paths.
Rust also supplies BTreeMap iteration order and the display spelling
of Ty for diagnostics. It converts the swipe encoder's numeric and
boolean literals to Rust values. The test adapter retries short output
loans for native tags, swipe literals and fixed messages. An ABI trap
fails the run. The group check cannot run the entire lowering pipeline
in K alone.

The Rust harvest checks the three committed K word lists against SVG
owners and length props, native controls, and Plan runner and account
sources. Builtin names use the shared tag table. The `styles` vector
covers every StyleId bit, including IDs without an individual public
attribute. See [the audit response](AUDIT-RESPONSE.md) for reproduction.

`./check.sh` harvests vectors from a private copy of the Rust pin,
checks byte-for-byte agreement with oracle/vectors.tsv, checks Lean,
runs the three arms and Wasm, then exercises the adapter. Stock test
modules are copied verbatim. The runner records called ABI entries,
executes the extra fixtures and checks complete syntax debug output
against the original. The extra generated test uses the original Rust
predicates in a separate test-only namespace. The original crate's
tests run before installing these probes. One million iterations compare
nine entries. They cover module tags, fits, receives, names_case,
prop_step for string literals, command JSON, vertical overflow, stack
loops and route arms. The separate tree generator compares 8,192
examples each for accessibility, chrome and swipe, including full
syntax and diagnostics. Other exports have fixed fixtures and linked
tests. The check then bypasses each export in its own process.
It requires proof that the bypass ran and that a fixture failed or an
output changed. A missing trace alone cannot satisfy that check.

`oracle/mutations.sh` runs kmutate on copies of the group with the Wasm replay. It samples
four edits per file by default. Set KMUTATE_MAX to change that bound.
The independent audit follow-up used KMUTATE_SEED=19.
The full check also builds a suite of independent seeded faults. Each clone changes
one expression and calls the unchanged dependencies. Each mutant must
fail on all three arms. Two specific guard removals must trigger their
expected arithmetic overflow. The others must return a wrong answer.
A compiler failure earns no credit.

### Line accounting

The five assigned Rust files contain 2,774 lines by wc -l. They are
all implementation files. The six files in sources.txt contain 2,078
K lines. The eight base dependencies add 1,561 shared lines, counted
separately. The adapter has 2,053 Rust lines plus 207 Python lines for installation and comparison.
The remaining harness has 2,305 lines, counting check.sh, 1,107 lines
of Rust fixtures and benchmark code, 673 lines of K replay and private
checks, and the Python, JavaScript and shell drivers. Counts exclude
vectors, output logs and generated bindings. Scaffolding earns no
coverage.
