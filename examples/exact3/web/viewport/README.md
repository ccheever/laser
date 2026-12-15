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
| viewport_list::enabled, retained | enabled, retained | Borrow platform and region/window facts |
| TOP, STABLE_CURSOR | WEB_VIEWPORT_TOP, WEB_VIEWPORT_STABLE_CURSOR | Immutable program bytes |
| region | dependencies, region | Build computation and call, census interns flat functions |
| dom, finish, preserve, adopt_rows | list_emit | Own ordered edits, hook refusals, adoption and journal program |
| viewport_topology::Field and six variants, named, read, valid | field, topology_emit | Field tags in declaration order, immutable reads and predicates |
| Watches, new, is_empty, install, close, refresh | watches, topology_emit | Ordered set as a mask, own browser listener lifetimes in JS |
| viewport_comparison, paint_guard | comparison, paint_guard | Own operator selection, difference tests and reveal script |
| viewport_rows::viewport_admit | admit | First rejected declaration and diagnostic, wall clock facts from timers |
| preserve_viewport_rows | restore | Retain original declaration by name across successful specialization |
| platform_row | isolate, shared, row | Own shape, keys, validation and gate rendering |
| platform_wire | gated, wire | Own replay, sampling, transactional edits, delivery and retirement |
| viewport_pointer::declared | declared | Borrow resource shape and source |
| Sheet, css, marks, binding, style | pointer_emit, insert, membership | Own ordered CSS, marked sites, bindings and site/style pairs |
| lower | accept, lower, relocate, bake, literal | Own pointer choices, passive arm moves and bake decisions, return plan deltas |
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
packing, the three sets of evaluator inputs and their derived values.
It still walks bindings, calls the kernel style bridge and declaration
printer, applies plan changes, and runs the specialization closure.
The windows K predicates
decide membership and containment from Rust ancestry, pitch and prop inputs.
The native adapter still uses Rust for sources, shape and binding inputs,
the clock, gate expressions and the census. The supplied painted
read set crosses as flags and constants. K chooses between the projected
and whole-value paths. No K claim covers browser execution.

Production viewport code has 1,341 lines excluding dependencies. Scaffolding
has 595 lines of adapter Rust, 183 of other Rust, 949 of Python, JavaScript
and shell together, and 293 of K tests. These counts exclude generated
files, evidence, vectors and the plan-analysis port's own adapter, which
the build reads directly. None of the scaffolding counts as ported.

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
* `./check.sh mutations` samples three changes per production file with
  seed 1879. Each trial builds the changed module for Wasm and compares
  the byte corpus, repeated inputs, field inputs and seven private tests.
  The full run also changes individual rejection tags in scratch and checks
  them with all thirteen private tests and the same Wasm inputs. See
  oracle/refusals.py for the scope and oracle/refusal-faults.json for
  source, line, original tag, replacement and outcome.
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
The 166 field strings are batched into one test. The full native run sees
inputs outside these retained records. Neither this selection nor a
bounded mutation sample proves all possible inputs.

Use `./check.sh stock-failures` to repeat the exact set of failing cases
from the first integrated web build on stock Rust. This reports Cargo's
exit status. See oracle/attempts.json for the earlier builds, the bounded
fault samples before adding tests, and the interrupted optional session
run. The main check uses the routes crate as the real dependent.
