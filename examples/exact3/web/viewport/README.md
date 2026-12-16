# Viewport group

The group implements browser program generation. The publication owner lends
one plan generation and retains all input handles. Windows supplies membership
and containment, bindings and shapes supply dependencies, expressions supply
printed values, plan analysis supplies read facts and style supplies declarations.
The group owns the decisions below. Each call discards its scratch state on
return and transfers only successful bytes or a diagnostic to its caller.
The browser executes the resulting JS and CSS. Shipping Rust stays in place.

## Interface and ownership

Names in the second column have the prefix `web_viewport_` unless capitalized.
The table identifies the K portions. See coverage.csv for the limits on each row.

| Rust item | K counterpart | State |
|---|---|---|
| viewport_list::enabled, retained | lists, containment, enabled, retained | Walk parent and enclosing-arm tables and borrow pitch facts |
| TOP, STABLE_CURSOR | WEB_VIEWPORT_TOP, WEB_VIEWPORT_STABLE_CURSOR | Immutable program bytes |
| region | roots, list_walk, versions, order_versions, region_action, region | Build computation and call, census interns flat functions |
| dom, finish, preserve, adopt_rows | list_emit | Own ordered edits, hook refusals, adoption and journal program |
| viewport_topology::Field and six variants, named, read, valid | field, topology_emit | Field tags in declaration order, immutable reads and predicates |
| Watches, new, is_empty, install, close, refresh | watches, topology_emit | Ordered set as a mask, own browser listener lifetimes in JS |
| viewport_comparison, paint_guard | paint_source, query, comparison, paint_guard | Own operator selection, difference tests and reveal script |
| viewport_rows::viewport_admit | admit | First rejected declaration and diagnostic, wall clock facts from timers |
| preserve_viewport_rows | snapshot, resume, slot | Retain original declaration by name across successful specialization |
| platform_row | row_request, isolate, shared, row, gate | Own shape, keys, validation and order of gate requests |
| platform_wire | gate_codes, gated_view, wire | Own replay, sampling, transactional edits, delivery and retirement |
| viewport_pointer::declared | declared | Borrow resource shape and source |
| Sheet, css, marks, binding, style | pointer_emit, insert, membership | Own ordered CSS, marked sites, bindings and site/style pairs |
| lower | resource, accept, choices, choice, visibility, walk_literal, lower, relocate, bake, literal | Encode evaluator replies and plan visibility and baking deltas |
| subscriber | subscriber | Own keyword selection, fallback and subscription program |
| tests/support/repeated::app, reply, trace | Rust fixtures | Test owns files, response and engine trace |

## Boundary

The synchronous byte entry is web_viewport_emit. See NOTES.md for the
operation numbers, rejection convention and join order. K keeps the DOM
edits, first-paint condition, listener order, projected row and wire bytes,
pointer CSS and the visibility and dependency decisions. The analysis
library selects reads and answers comparisons. The evaluator lowers and
executes the admitted pointer expressions. Both are K libraries in the
native bypass. Their independent checks belong to their source crates.

The Rust adapter owns the plan objects, Vec backing, field and comparison
packing and the evaluator call loop. K validates, appends and looks up
the three encoded scalar replies for each derive in the lent storage.
It still walks bindings, calls the kernel style bridge and declaration
printer, applies plan changes, and runs the specialization closure.
K queries shared parent, arm, binding and action tables, follows resource
and derive inputs, selects version terms, and orders them. Windows
predicates use pitch facts supplied by Rust. The native bypass calls the shapes K
writer and the timers K wall-time functions. Rust still supplies scope
inputs, census interning, source facts, gate expressions and baked values.
The external painted set crosses the boundary through the public read
accessors. K selects the read set, comparison or media request, and
whole-value fallback. Browser consumption is outside this evidence.

Production viewport code has 1,894 lines excluding dependencies. Scaffolding
has 708 lines of adapter Rust, 506 of other Rust, 1,496 of Python, JavaScript
and shell together, and 1,155 of oracle K. These counts exclude reproducers,
the temporary decimal compatibility helper, generated files, evidence,
vectors and dependency code under oracle/vendor or read from other groups.

The ABI experiment initially used dependencies from integration commit
`0b618a2e6ede2e55b9b25c1b32ce206ef04ee04f`. The checksum manifest in
vendor/inputs.json covers the analysis and evaluator units and the
sibling-group copies in oracle/vendor/web. The measured sanitizer,
shapes bridge and extracted analysis kernel under oracle/vendor come
from b6a8643bd. The audit_integration entry identifies that revision.
These private dependencies
stay out of the lead's source join. Base comes from the newest verified
snapshot. The manifest lets the check reproduce the measured units after
other groups land further edits. The shared view, active walk and
version ordering function come from the checkout. See oracle/stage.py
and NOTES.md for how to stage their modules. The compare step hashes
the measured imports and verifies them against a fresh staging.

## Checks

Source the lane environment. Elsewhere supply LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE, RUSTUP_TOOLCHAIN, K_PIN and
EXACT3_PIN as in PORTING.md. Use the pinned Rust workspace and an offline
Cargo registry. The check also uses Python 3, Node and kmutate. All build
artifacts default to CARGO_TARGET_DIR/viewport. Set VP_STOCK_TARGET only
to reuse a separate stock Cargo cache. Keep both caches under scratch and
never alternate linked and stock builds in one target directory.

* `./check.sh` builds, replays and records evidence.json. It returns
  nonzero when a suite fails. Open oracle/failures for the corresponding
  output. The counterexample from the stock publisher stays a failure.
* `./check.sh k` runs the viewport K checks against committed vectors
  without a Rust tree. `./check.sh vectors` also regenerates the independent
  Rust fragments, runs the seeded input generator and skips each of the
  22 writer operations in turn to check that the comparison catches it.
* `./check.sh mutations` samples three changes per edited implementation
  in seams.order with seed 1879. Each trial compares the byte corpus,
  repeated inputs, field inputs and private tests on Wasm. The full run
  also changes individual rejection tags in scratch under oracle/refusals.py.
  See oracle/refusal-faults.json for source, line, tags and outcome.
* `./check.sh audit` runs the default kmutate sweep on the four changed
  implementations. `./check.sh recheck` replays surviving changes from
  oracle/audit/seams after any identical-seed rerun. It runs the private
  K cases and three integration examples under repro on optimized,
  sanitizer, Pilot and Wasm builds. The ten review probes and default
  results for unchanged modules remain historical on compiler 335a4d45.
  See oracle/audit.json and oracle/audit/335a4d45.json.
* `./check.sh stock-failures` reruns the failing web tests on stock Rust.
  `./check.sh compare` compares failing names, panic locations and first
  diagnostics and checks current and historical mutation records.
* `./check.sh harvest` replaces the corpus using the differential Rust
  build in scratch. Compare the resulting changes before committing.
* `./check.sh bench` times optimized field lookup on identical inputs,
  alternates run order, and saves raw pairs and bootstrap intervals in
  baseline.json. The benchmark runs the fixture order followed by seeded
  mutations. Read research.md for scope, costs and weaknesses.

## Oracle

The control tree keeps the original implementation. The capture tree
intercepts writer inputs and compares every reached result with its Rust
counterpart. A second build removes those reference branches. The original
Rust test inputs and assertions stay unchanged. The generated stock
publisher also supplies the explicit control for the ignored comparison.
A separate example invokes support/repeated.rs directly to check its two
published pages against stock and exercise the five engine frames without
a browser. Its six writer calls are also captured in order and checked with
laser test and Wasm. See oracle/repeated-check.json. Three calls also
appear in the general selection. The engine supplies the expected frames.
Browser consumption remains unverified. The separate replay includes
six private checks on malformed descriptors, UTF-8 boundaries and
capacity or integer limits. To rerun this part after a full check, run
`TMPDIR="$CARGO_TARGET_DIR/viewport" python3 -B oracle/fixture.py`. It
checks that the source digest and page and frame results correspond
before attaching the additional evidence to the same run.

The 910 retained invocation records remove duplicates. For operations 5
and 17 with a source of at least 1,024 characters, keep the shortest input
for each combination of flags, ID, extra bytes, metadata and refusal.
This bounds the portable replay. Another 119 records exercise Rust
fragments directly, including duplicate markers in retirement text.
One additional whole-color guard comes from a stock Rust publication of
oracle/color.contract. Six further guards from the stock publisher and 29 comparison calls
from the Rust formatter exercise the audit boundaries. The 198 field
inputs are batched into one test. The full native run sees
inputs outside these retained records. Neither this selection nor a
bounded mutation sample proves all possible inputs.

Use `./check.sh compare` after the stock and linked runs to compare
failure names, locations and initial diagnostics. It checks the source
digest against the audit and error-code runs and matches the exact seeded
fault identities. It attaches the follow-up evidence separately, leaving
the main run's results intact.

Use `./check.sh stock-failures` to repeat the exact set of failing cases
from the first integrated web build on stock Rust. This reports Cargo's
exit status. See oracle/attempts.json for the earlier builds, the bounded
fault samples before adding tests, and the interrupted optional session
run. The main check uses the routes crate as the real dependent.
