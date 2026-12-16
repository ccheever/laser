# Static web bindings

Experimental group interface for the ten files in the bindings row of
[GROUPS](../GROUPS.tsv). All Rust symbols here are private to the crate
or a submodule. The table maps the full intended boundary, including unimplemented entry points. Coverage records
which have evidence. Keep shipping Rust until integrated parity is proven.

## Interface and ownership

Names on the right have the prefix `web_bindings_` except where written
in full. A caller lends immutable plan facts and UTF-8 input for one call.
K owns its traversal, scratch contents and decisions. The caller publishes
only a successful prefix and releases all buffers on return, including on
error. Facts owns memoized results per plan generation. Census commits
successful deltas. No pointer or slice survives that generation.

| Rust module and items | K counterpart | State owner |
|---|---|---|
| bindings length, live_length, fixed_style | length, live_length, fixed_style | Style classification over borrowed binding and activity facts |
| changing_slots, fixed_slot, fixed_value, constant_value | changing_slots, fixed_slot, fixed_value, constant_value | Writer union, fixed cache by code range and isolated evaluation stack |
| dead_length_arms, dead_length_site, containing_node, reachable_length | dead_arm, reachable_length, planned dead_length_site and containing_node | Dead set and parent walk, facts retains the set |
| selection, selection_by, graph_controls, scoped | selection | Binding graph selector over control, route, derive and region facts |
| EQUALITY, RUNTIME, data_attr_step, data_resource_patch | WEB_BINDINGS_EQUALITY, WEB_BINDINGS_RUNTIME, data_attr_step, data_resource_patch | Immutable embedded JS and private patch buffer |
| runtime_id, value, keep, options | runtime_id, value, keep, options | Skipped indices and wrapper bytes, census owns callbacks |
| inputs, subtree_inputs, version_inputs, codes, row_plan, hidden | versions, exclusions | K owns the ordered dependency set, navigation insertion and per-visit exclusions. Rust traverses the dependency graph and emits retained views |
| rollback, cache_turn, cache_declarations, cache_runtime, dom | web_bindings_emit, dom | Ordered, counted hook substitutions and diagnostic bytes |
| runtime, region_store, scope_runtime, scope_wire | web_bindings_emit, scope_runtime | JS selection and scope lifecycle patches |
| constants evaluate | constant, pure | Cycle guard and private slot and derive values, core evaluator owns execution |
| members Membership {codes, collection, visit, arms, omit_empty, deeper}, visit, visit_codes, tree | web_binding_members_read, name_guard, visit_name, visit_answer, arms, member_region, member_policy, reached, planned tree | Membership owns per-visit code groups, ordered rows, empty-arm policy and flags |
| stops Stops, collect, for_binding, binds_numeric_state, direct_read, print | writers, symbol, stop_lookup, web_binding_stops_read, stop_next, stop_filter, stop_message, stop_request, direct_read, print | Slot proof table owns ordered f64 bits or first refusal, printer owns branch bytes |
| styles live_choice, numeric | style | Immutable style categories |
| styles Parts {static_css, live_css, declared, tokens, link_ink, paint_parts} | style_parts, style_publish, style_token | K edits the declaration mask and owns the CSS, token and paint updates. The resource caller holds returned state between bindings. |
| styles Site {scope, tuples, tag, ink, demand, node_site, shaped, declares_defaults, omitted_color, root_background, document_root}, binding | style_action, css, planned style_binding | Site borrows mode and node facts, appends to parts and emits census deltas |
| binding_elide RowPlan {deps, fast, key, dominated}, new, enter_row, row_with | plan_row, row_action, row | Row owns dependencies, fast slots and optional enclosing key, caller owns scope |
| elide_value_binding, is_proven_o1_scalar_leaf, passive_lists | row_action, scalar_leaf, passive | Bounded abstract machine owns stack, locals, saved branches and joins |

## Checks

Use the environment in [PORTING](../../PORTING.md). Set RUST_TREE to
the pinned Exact3 tree for Rust comparisons. Run from this directory. All binaries, tool
caches, staged sources and logs stay under the assigned scratch tree.

| Command | What runs |
|---|---|
| `./check.sh` | Rebuild, harvest and compare, run the web and dependent suites through K, then rerun failures on restored Rust. Writes evidence.json. Fails on new or changed failures. A matched failure set leaves rung 3 incomplete. |
| `./check.sh build` | Verify native64 and wasm32 with Lean, emit a static library and Wasm module with no Rust tree. |
| `./check.sh replay` | Build and run every committed Rust vector plus private tests without the Rust tree. Writes replay.json. |
| `./check.sh differential` | Run through rung 2 and write differential.json. |
| `./check.sh harvest` | Refresh the Rust fixtures when adding inputs and run the differential checks. |
| `./check.sh frames` | Resolve region handles using the actual expressions frame provider and compare the guards with 296 Rust pairs. |
| `./check.sh combined` | Exercise the lead join order and the scope and window consumers. Preserve any full join failure. |
| `./check.sh bench` | Measure membership frames, ordered version inputs, DOM and rollback against optimized Rust. |
| `./check.sh proof-bits` | Replay a million proof inputs on both K entry points against the original Rust accumulation loop. Compare raw bits for all three number positions. |
| `./check.sh constant-bench` | Build both evaluators inside a release test crate, run the same three code ranges and check paired results. |
| `./check.sh provider-bench` | Measure first and repeated symbol reads and the reached-slot walk including plan projection. Run separately from constant-bench because they share a build directory. |
| `python3 -B repro/check.py` | Check missing provider declarations and reproduce the five consumer diagnostics and test the missing historical digest boundary. |
| `./check.sh limits` | Verify the separate internal boundary suite under all three laser test arms and through Wasm. |
| `./check.sh style-bench` | Measure four and 32 CSS publications per node, including conversion and owned results. |
| `./oracle/audit.sh` | Run the parts.lsrk sweep with the fast vector stage, 40 seeds and one job. Keep the earlier sweeps for unchanged files. |
| `TMPDIR="$CARGO_TARGET_DIR/webbindings" python3 -B oracle/recheck.py` | Retry each prior survivor, including ambiguous operators, on the current tests. |

The probes in a disposable copy use test-only child modules to access
private Rust functions. They do not change their bodies. The integration
installer replaces those bodies with calls to the generated static ABI
and adds scope frame access to the disposable copy. The separate adapter
crate houses the generated FFI. The Rust tests are unchanged. The
lead's offline runner or the Darwin network sandbox applies to both
test and control runs. After the original suites, a separate
Cargo test target republishes the owned-delayed-state and design-mode
pair ten times in each of ten processes, including five runs per process immediately after its predecessor
in the mechanism matrix. It uses the original fixture builder from
mechanism_matrix.rs. These checks have their own counts. The probe,
integration and benchmark count as scaffolding. The original Rust oracle tree stays untouched.

### Line counts

The 21 top-level K implementation files total 1,982 lines. The 69 lines
of linked/inline.lsrk come from the sanitize group. Vendor files are
counted separately. Scaffolding comprises 5,754 lines of top-level
oracle sources, 1,203 lines in oracle/adapter and 9 in check.sh.
The repro directory adds 86 lines of diagnostic code. These are
physical lines including comments, excluding inputs, logs, generated
bindings and other evidence files.

### Implemented calls

The assembly sequence is in `order`. Base files must match snapshot
007 byte for byte. [The manifest](oracle/vendor.json) pins the remaining
29 copies to the Exact3 K sources at b6a8643bd. Check each hash against
the corresponding path under examples/exact3 at that revision, removing
the vendor/ prefix. Call web_bindings_emit with a u32
operation and flags. A negative length means capacity (-1), malformed
UTF-8 (-2) or invalid selector (-3). With a nonnegative length the first
status word distinguishes output (0) from diagnostic (5). Flags are
packed from low to high in the order shown.

| Operation | Binding | Flags |
|---|---|---|
| 0 | rollback | cold |
| 1 | viewport_members | none |
| 2 | membership_reader | flat, narrow |
| 3, 4 | instance and commit hooks | none |
| 5 | scoped_runtime | none |
| 6 | cache_turn | journal, instances, cold, graph |
| 7, 8 | cache_runtime and data_resource_patch | enabled |
| 9 | region_store | flat |
| 10 | runtime | scoped |
| 11 | cache_declarations | covered |

web_bindings_style returns length, numeric and live-choice bits.
web_binding_members_read accepts one guard program and the local-slot
flags. web_bindings_scalar_leaf takes slot type tags in plan order.
web_binding_stops_read consumes one initializer and triples of writer
status and arm payloads. The scratch output remains unpublished until
the complete proof succeeds. See [coverage](coverage.csv) for the
remaining responsibilities in each file.


Operations 12 and 13 in the replay files name separate ABI functions.
web_bindings_dom takes sheet and scan flags plus pins and placement.
web_bindings_scope_runtime takes flat, covered, member version, viewport,
member collection, development, transaction split, visit state and
selected shape flags, then node and slot counts. Their return convention
matches web_bindings_emit.

web_bindings_changing_slots publishes the ascending union of handler,
scheduled, delivery and special writes. A negative result preserves the
previous output. Slot ids are zero based. The slot owner and persistence
bits independently forbid fixed reads. Reachability uses parent and arm
handles biased by one. A cycle or out-of-range handle rejects that path.
Visit names pair a depth plus one and a route name id, in that order.

web_bindings_stop_request asks for a mapped CSS value at each reverse
index. A failed mapping aborts in the caller. web_bindings_print reads
the successful UTF-8 replies with exclusive ends in request order. It
builds a private draft and copies the result only on success. Reusing
the replies permits a destination retry without repeating the callback.
All public emitters borrow only for the duration of a call.

### Evaluator and plans

`web_bindings_constant` consumes a code blob, serialized pool sizes,
type widths, string values and triples of offset, length and policy.
The first triple is the root. Slots, derives and strings follow in plan
order. Policy zero forbids a dependency, one admits it and two records
an unsettled derive without an executable. The DFS holds at most 64
active code ranges. Memo entries are biased byte offsets into an arena
owned by K. Unit slots are evaluated again on demand. Repeated derive
reads share a settled value. The core evaluator takes a new frame per
body and can request a slot, derive or string. The caller supplies the
working slices, retries capacity failures and decodes the successful
tagged result. Zero is a refused evaluation. No Rust evaluator is
available in the installed constant module.

`web_bindings_visit_answer` supplies a two-field visit item only at
the declared depth. It returns absent, false or true as 0, 1 or 2.
`web_bindings_stop_next` requests the initializer with -10 and the
next writer with -11. It returns a positive distinct count or the
negative refusal index. Rust still prepares the overlaid session, parses source files
and maps assignment points to call sites. The caller retains only
the raw symbol response for that session. K resolves its edges.

`web_bindings_row_action` chooses scope normalization, leaf proof,
list admission and callback requests. `web_bindings_passive` follows
biased parent and arm ids across the borrowed node and region tables.
It calls the unmodified core-regions functions for resource reads and
key ownership. The renderer writes either a structural kept row or a
leaf with its ordered slot list. The host lends storage for the inter-call
WebRowPlanDeps fields and fast ids. K writes a normalized byte string,
aliases the optional key to it and decides domination. The host still
supplies the scope's environment and owns the view-function census. The focused join
independently passes the shapes module's normalized bytes into K for comparison.

`web_bindings_selection` returns derive, graph, graph-controls and
scoped flags in ascending bit order. Its derive access ranges index
the read table. `web_bindings_dead_arm` discriminates booleans,
empty lists and options. `web_bindings_style_action` uses its low
three bits for the next style step. Its high bits request background,
motion, pixel checks, transition folding or ink treatment.
`web_bindings_css` checks literal admission using the base JSON
string decoder and independently checks translation words and percent
signs. A rejected byte sequence sets neither bit.

### Version inputs

The caller packs candidate expressions in discovery order with an
exclusive byte end per string. The K version set checks each span and
sorts a local arena of numeric records through a named byte comparator.
It writes the first one-based id for each distinct byte string. If the
router participates, id zero precedes the first string at or after
`nav`, even if the set already contains that string. Reserve one word per
input plus one when navigation is enabled. A short destination returns
-1 and malformed spans return -2 before any output is published.

### Visit, proof and style loans

* `web_bindings_exclusions` takes a table of UTF-8 spans. Each active
  set starts with its visit name. K performs a binary search on resource
  bytes and writes the replacement dependencies and a single publication
  flag. The linked sanitizer is the original inline-script closure from
  [sanitize](../sanitize/sanitize.lsrk). K passes each JSON scalar
  through it with the preceding dash state.
* `web_bindings_arms` sorts references in an arena. Equal keys preserve
  discovery order. Each returned group contains the first name span,
  the payload word count and offset/length pairs. `member_region`
  renders When, Match and Each from already lowered expressions. The
  membership walk still needs scope construction and lazy-window facts.
* `web_bindings_writers` takes binding and action code ranges, write
  ranges and slot facts. K groups instruction positions by candidate
  slot. Rust resolves the source callbacks in request order. K searches
  the saved proof rows and filters refusals with `stop_lookup`.
* `web_bindings_style_text` writes a CSS string, routed link fallback,
  SVG attribute or the first mode disagreement. `style_parts` updates
  the declared words before a fallible value callback. Pointer bindings
  pass flag 64 for declaration only. Zero signals a short mask.
* `style_token` upserts one themed leaf into the shared file map.
  `style_publish` takes prior CSS and paint pairs, text, style and site.
  It applies the decision bits from `style_parts` (live bit 2 for
  motion) or 64 for link fallback. K records the static index before
  insertion and writes both link ink and static CSS for fallback.
  Success packs the paint pair count above the flat CSS byte length.
  Both writers return -1 for short output and -2 for rejected input or
  storage. Only successful results cross back. The shared adapter splits
  the CSS rows and converts token keys back to static style names.
  Rust retains the finite printer callbacks and non-Parts census writes.
* The standalone build stages the lead's [style parts](../shared/style_parts.lsrk)
  and [file map](../shared/file_map.lsrk) unchanged beside the root.
  [State vectors](oracle/style-cases.json) come from the first 24
  [seeded trials](oracle/style-state.rs). The check compares one million
  CSS and one million token updates including truncation and arbitrary
  byte payloads. Only the raw flat input admits non-UTF-8 text.

### Shared symbol and membership providers

`web_bindings_symbol` reads the actual compiler document using the
existing base pull reader and string decoder. The K visitor tracks
field presence, rejects repeated known fields, checks integer widths,
retains definition order and selects the last matching function
reference. The caller lends UTF-8 bytes and three output words for
path offset, line and column. The result is the decoded byte length,
-1 for storage, -2 for malformed input or -3 for no matching edge.
Only success publishes coordinates. The diagnostic for malformed
input is internal. Rust maps an absent edge to the existing writer
refusal. A lookup scans the response again for each requested writer.

`web_bindings_reached` consumes the columns from the lead’s
[plan adapter](../shared/adapter/plan_view.rs). Its inputs include
the plan code, visible roots, actions, handler spans and seeded ids.
K builds resource and handler ranges, finds writes and follows the
initializer closure through [active](../active/walk.lsrk).
The active group owns decoding and the worklist. A cold region lends
its preselected ids. The ordinary tree borrows a single result through
recursive visits. `web_bindings_member_policy` queries the same walk
for common and guarded roots, then chooses whole-view and partition
flags. No Rust active walk supplies either decision.

The standalone assembly reads active/walk.lsrk in place, joins the
private index helper from active/auth.lsrk and checks all five plan
imports against active. The lead build resolves the same peer through
the import in observe.lsrk. The original serde derives, active::walk and
active::reached remain the comparison in the fixture harness.

### Evidence and limits

[The audit response](AUDIT-RESPONSE.md) maps the independent faults to
tests. The constant comparison checks the encoded bytes of every result,
including the signs and payloads of NaNs. The arm64 oracle propagated
a negative payload on addition in [case 5,570](oracle/nan-failure.txt).
The constant loop uses the core evaluator's frame and dispatches
arithmetic on NaN operands by their integer words before the K float
operation can canonicalize them. A signaling operand sets the quiet
bit. The first ABI argument now carries the compilation target.
The adapter passes one for aarch64 and zero for x86-64. The former
prioritizes signaling NaNs, the latter the first NaN. An invalid
operation on two non-NaNs uses a positive quiet NaN on arm64 and a
negative one on x86-64. The [target cases](oracle/target-pairs.json)
are additional query rows. The last field selects the target. Other
constant fixtures select arm64 and have target-independent results.
The original mixed-NaN addition now has separate expectations for the
two targets. The native comparison checks all 405 arithmetic pairs
against the unmodified evaluator, including this pair. The optimized
Rust probe independently checks the host half of the 78 target cases.
K runs both halves in the probe, the three replay modes and Wasm.

Constant loans grow up to the u32 slice limit and stop if the request
cannot grow. The eight scratch allocations use fallible reservation.
The harvest exercises the final capacity transition without allocating
a multi-gigabyte slice. It also runs a million generated stack programs
and 77 targeted cases through both evaluators with strict byte equality.
The supplemental proof reader
also checks the bits of each accepted value. Initializer and writer-arm
positions include -0.0, positive and negative infinity, NaN and the
smallest positive subnormal.

The actual build, current differential and full suite results are in
[evidence.json](evidence.json). The earlier focused run, standalone
differential and initial rollback timings are available in the history
at commit 72366ba27. The primary suite also runs the raw boundary cases.
The separate limits run repeats them and adds append-failure and
constant-scratch probes, so its count overlaps the suite.
Each new direct test uses the original Rust body to produce its inputs
and answers. Some policy probes compose original helper results in
Rust. These test the decision table and do not establish full Site
equivalence. Generated bytecode which is malformed goes only to
fallible readers. For private guards whose Rust contract unwraps the
decoder the generator supplies well-formed instructions.

The Wasm harness replaces each public bindings export in turn with
an early return that leaves the result untouched. A missing assertion
fails the check. The native control reads the entry signatures from
the generated bindings and captures a checked Wasm call per entry.
It compares the unmodified scalar result, flips one bit immediately
after the native call and verifies that the Rust return path passes
through that change. Substitution of the previously verified scalar
must fail this second comparison. The control uses a test-only build
of the generated Rust functions. It does not establish completeness
of the higher-level partial modules.

After reviewing the sweep TSV in the build directory, run
`python3 -B oracle/sweep.py --record` to bind the result to its
source, compiler, vendor, vectors and tests. The full and differential
checks verify [the manifest](oracle/parts-sweep.json) and [the assembled
source hash](oracle/parts-sweep-assembly.json). Only web_active_index enters
the assembly from active/auth.lsrk. An edit outside that function
cannot invalidate the sweep when the assembled K is byte-identical. The earlier
sweeps are historical results with their original pins.

The additional mutation tests in oracle/boundaries.lsrk
exercise internal representation limits including invalid writer
statuses, exact-fit values and unsettled derives.
[The constant scratch probe](oracle/constant_limits.lsrk) also tests
record bounds, NaN priority, operand tags and memo reuse. The complete
test suite, the test-only Rust probe and each
benchmark have separate scratch directories or run sequentially.

See [coverage](coverage.csv) for the five partial sources and the
historical fixture, [research](research.md) for the comparison and
[notes](NOTES.md) for missing producer operations. Rust retains the
unported parts of each partial module. Adoption still requires passing
integrated tests and paired performance evidence on primary workloads.
