# Publication facts at the Exact3 pin

The first slice handles baked arms. The reference executable copies web/src
and web/tests to scratch, adds an entry at the crate root and a probe
module, and runs unchanged private functions on PlanBuilder inputs. It
keeps the optimized Cargo dependencies and original build script outputs.
The generated comparison compiles a byte-identical copy of baked_arms.rs
against exact-plan and calls the native K ABI directly.

The K owner walks bounded derive chains, decodes resource fields,
preserves region identity and emits an ordered sequence of edit triples
with a shared guard per distinct Boolean in first-use order. The guard
writer emits the reserved name, constant body and reference expression.
In the Rust implementation PlanBuilder also interns names, types and
bytecode. Application of the edits to a persistent K PlanBuilder remains
open, so the file is partial. No local stand-in implements plan decoding.
See order for unchanged plan and base dependencies. The plan reader
requires base_validate in the same module for its no_alloc proof.

A valid expression uses the checked bytecode iterator. A failed next
instruction ends the prefix, as in the original map_while. A resource
requires a complete value, including any unselected fields. An invalid
plan table reference is rejected before slicing. Only nonnegative mark
counts publish output. Tests include an alias cycle, false and true
variants of each reserved name, non-Boolean fields and strict prefixes.
They do not reproduce the optional bake executable or the surrounding
publication fixtures. Neither Rust test file is counted as replayed.

The plan view slice uses a retained sorted child index. K constructs it
by heap sort in the caller's reserved words. Queries use a lower bound
and return IDs for exactly one table and key. The upstream component
flag is still a plan input. The differential obtains it from Exact3,
and unmodified children_all independently tests it. A synthetic
component between two ordinary regions exercises preservation of IDs.
The route name guard's unmatched decision is an input until the regions
group supplies its implementation. ConstantDerives uses the exact-plan
little-endian writer and the current base SHA-256 module. An empty map
does not hash the empty message. Its digest is all zeroes.

List admission walks an explicit frame stack. A fixed point on the
type graph marks each type that can reach a bounded list. Emit nested
checks only for those children, preserving source order and escaping
the path independently of the expression. Demand is set only when the
whole result fits. The maximum, visit and helper writers use the same
case distinctions as the original entry points. The inline-script
escape is the sanitize owner's web_escape_inline_script, applied to the
base 006 JSON quoting of the path. The standalone check inlines the
sanitize source and its contract URL files unchanged (oracle/peers). The
joined build already holds them, so it drops the sanitize import.
The resource owner's extended decision and the expression owner's
finite helper bytes remain inputs. The comparison gets them directly
from the original web crate. The publication tests still require those
other owners and the full renderer.

The line separator and paragraph separator in a path are legal within
JSON strings. Python splitlines also split those scalars and corrupted
the vector stream. The reader now uses only ASCII LF as a record end.
The native generated binding lives in a separate rlib to preserve the
reference crate's ban on unsafe Rust.

## Long-list hints

The probe builds every source of web/tests/list_decl.rs and further
sources for constant `if` arms, three routes, derive chains, projected
derives, overflow on scroll views and a literal list of 200. It records
the release build's own `long_list_hints` and rebuilds the inputs with
compile_publication, route documents, boot and regions::selection. A
direct collect_cached over those inputs must equal the build, so the
harvest cannot drift from publication. Six extra sources are refused by
the compiler itself (fractional and negative range, uppercase and padded
overflow words, a computed overflow, a negative height); K tests the
range float rule and the trim and case folding directly instead.

serde_json::Value maps are key-ordered, so `"hint"` precedes `"rows"`
although Hint declares rows first. The first K draft wrote struct order
and failed exactly the 19 hinted cases. The range count reads the IEEE
fields of the literal with integer operations, so no rounding is
involved. Records cannot hold slices (LSR1001), so every helper takes
the eleven tables as parameters. A loop whose end is read through a
record's slice fails the Lean cutpoint check; ends now come from locals.

## Snapshot navigation

The probe takes the 55 web test contracts that contain `href=` or
`navigate=`. 52 compile; one imports a file its test generates and two
use `nav` without declaring routes. One synthetic source joins them.
The probe calls snapshot::navigation on every node with and without
anchor, with no route inputs and, for the 10 plans where the set is not
empty, again with the release's lowered inputs: 63 rows, 2,184 answers.
Code spans are interned, so each distinct expression appears once.

[observed] All four true answers come from the synthetic source: the
navigate root (with and without anchor), a matching link and a link
whose Href is not its first binding. Its negatives are a mismatched
href, `go` instead of `push`, a press without an anchor and an action
with a second statement. Every test plan answers false on every node.
No vector turns an Input handler into a route-input press with one
argument, so that override is checked only by reading; a seeded fault
there would survive.

The expected body is sixteen bytes: LoadSlot router (opcode and u32),
LoadParam 0 (opcode and u16), Call Push (opcode and u8), StoreSlot
router and Return, read from exact_plan::asm. K builds them in a
FixedArray and compares once. The first K draft counted fifteen
(forgetting Call's operand byte) and failed exactly the four true
answers, all in the synthetic row; the 52 test plans alone would not
have caught it.

## Credential address sinks

The probe takes its sources from web/tests/routes/address_refusal.rs
itself. oracle/address_cases.py rewrites that test file into a crate
module whose `publication` records the source instead of building it,
then calls the 42 tests that publish through it (the two that build
directly and check published files record nothing). That yields 67
distinct sources, all of which compile. For each the probe records
visit_writes::addresses, the source range and the accessibility label in
`{:?}` form, and the messages and fix titles address_check::diagnostics
returns: 47 findings from 48 leaks (one repeated mutation leak dropped).
Of the 67 sources, 13 have fetches and add url_arguments rows. Twenty
PlanBuilder plans add templates the contract compiler would not emit:
unclosed and stray braces, `{` inside a part, empty parts and names,
duplicate parameter names (the BTreeMap keeps the last index), secrets,
a later fetch of the same source replacing or not replacing an earlier
one, and a refusal on the second fetch. carries is compared on all 63
Stdlib ordinals and PROPERTIES with PropId::name.

[observed] The url_arguments map is ordered by StrId, not by name: in
the "two sources" plan `beta` has string id 1 and comes first. The
first K README draft said name order.

Local stand-in: web_address_template re-implements the part scan of
exact_data_seam::fetch_template::expand rather than vendoring
data/seam/fetch_template.lsrk, whose module also needs num_float and a
base snapshot that differs from facts' base 006. The scan is twelve
lines; the 20 built templates and seeded faults on the secret prefix
and the last-name rule check it against the Rust expand.

Not covered by any vector: a leak whose source range is missing, which
prints the label or `at site N`. Every harvested leak has a range.
web_address_field's other two forms are therefore exercised only through
the K API, not against Rust output.

## Credential payloads

The probe build instruments its scratch copy of address_payloads.rs at
five points (oracle/address_cases.py, `instrument`): the answer of
has_credential_events, the fields and result of seeds, and every graph
request made by connect and scroll_key, recording the code span Rust's
connect receives. Rust's behaviour is unchanged; every other vector row
stays byte-identical. For each of the 67 address sources and the 52
navigation sources the probe runs visit_writes::addresses once and
records the plan tables. Four synthetic sources follow the harvested
ones (oracle/vectors.rs, ADDRESS_EXTRA) because a mutation run showed
the harvest left branches unexercised: a field reached through two
nested `if` regions with no node between them and the delegating column
(the container walk through regions), a checkbox control whose `input`
handler on_control turns into Checked, a password field with `change=`
(Control carried to Value), and a non-virtualized scroll whose action
takes the scroll record (no key edge). 76 plans reach seeds and attach
(115 requests); 48 more stop at has_credential_events (13 true without
a credential field, 35 false).

K returns binding indices where Rust's connect sees code spans; the
test maps each binding to its span. The builder deduplicates identical
code bodies, so two bindings with the same expression are
indistinguishable here, exactly as they are to the graph.

Host-supplied seams: the children index's first region at a node and arm
(facts' own plan.lsrk owns that index over the encoded plan, but these
functions read the flattened tables), the windowed-scroll bit
(list_window), event dispositions (events) and route inputs. In every
harvested plan the route-input set is empty, because
visit_writes::addresses builds a fresh Plan; the override in wp_event is
therefore checked only by reading.

Fault measurement (payloads.lsrk against the payload and credential rows
only, 137 tests): 14 hand-seeded mutations. 12 are refused and are now
`payload …` faults in oracle/check.py; four of those (container arm, on
control, shown text, scroll window) were refused only after the synthetic
sources above were added. Two cannot be refused by any compiled plan:
the route-input override in wp_event (route inputs are always empty
here, see above), and stopping at the first bubbled navigate owner
versus falling through to every live navigation parameter. The compiler
rejects `navigate` anywhere but the navigation root
(`lower-navigate-root`), so a plan has at most one navigate handler, and
the owned and unowned branches pick the same parameter. Both are kept
because Rust has them, and both are read rather than tested.

## Rung 3: the linked suites

oracle/linked.py (results in oracle/linked.json) copies the pinned Rust tree, replaces
snapshot::navigation (oracle/adapter/navigation.rs) and all of
address_check.rs (oracle/adapter/address_check.rs) with thin adapters
over the joined K archive (libwebjoined.a from `./check.sh joined` at
8772b16d4, which carries every joined group, so no base symbol is linked
twice), and runs the unmodified exact-static-web suite (lib, every test
target in groups of six, doc tests) and its dependent
exact-web-routes-check under oracle/offline.py.

| suite | passed | failed | ignored | failures outside the stock lists |
|---|---|---|---|---|
| exact-static-web | 1,034 | 51 | 250 | 1, harness (below) |
| exact-web-routes-check | 85 | 6 | 21 | 0 |

Stock lists: ../oracle/failures/stock-exact-static-web.txt,
stock-exact-web-routes-check.txt and
../controls/oracle/failures/stock-failures.txt, stock-dependent.txt
(the unpatched tree in the same sandbox). The one other failure,
p2_sdui_surface_host_cancels_cleanup_on_async_unmount, was node's
mkdtempSync receiving an undefined TMPDIR from oracle/tempdir.cjs:
linked.py had not set TMPDIR. With TMPDIR set, the same build passes
llp1184_web_p2 9 of 9. linked.py now sets it.

The suites called K 22,467 times: web_address_hint and
web_address_unique 8,909 each, web_snapshot_navigation 3,585,
web_address_carries 577, web_url_arguments 178, web_address_message 108,
web_address_sink and web_address_field 100 each, web_address_property 1
(the adapter's PROPERTIES test). These counts come from substring counts
over the trace, because concurrent writers interleaved its lines. The
adapter now writes each line in one call. address_payloads is not
linked yet: its requests feed Graph edges, and the adapter for that
seam is still to be written, so it stays at rung 2.

## The shared plan view (compiler 335a4d45)

payloads.lsrk now reads the plan only through ../shared/plan_view.lsrk,
the first seam the lead published (SEAMS.tsv `plan-view`). Its private
tables are gone: nodes were 9 words with a windowed bit and a first
region precomputed by Rust, regions 3 words, bindings 4, handlers 3, and
actions were bare parameter counts. The view has nodes 8 words, regions
10, bindings 5, handlers 4 and actions 5, in the plan's field order. K
now finds the keyed region of a windowed list itself
(web_view_first_region over baked ordinals and component flags) where
Rust used to supply it. The vectors were regenerated with the same
probe: all 451 rows keep their op and order, the 76 payload and 46 of
48 credential rows changed (the two others have no handlers), and every
other row is byte-identical. The 12 payload faults are refused again
after moving to the new text.

One ordering difference stays outside the vectors. Rust's attach applies
each scroll key as it finds it, so a graph error from an earlier key's
expression would be returned before a later missing keyed list. K
reports the missing list (-2) before the adapter applies any request.
No harvested plan has both; both are errors that stop the publication.

### Rung 3 with address_payloads (joined archive at a83fc42a5e, compiler 335a4d45)

oracle/linked.py now also replaces address_payloads.rs with
oracle/adapter/address_payloads.rs, which fills the shared view and
applies K's requests to the visit_writes graph. Results
(oracle/linked.json):

| suite | passed | failed | ignored | failures outside the stock lists |
|---|---|---|---|---|
| exact-static-web | 1,035 | 50 | 250 | 0 |
| exact-web-routes-check | 85 | 6 | 21 | 0 |

The TMPDIR fix accounts for the extra pass in exact-static-web. R9:
rebuilt with FACTS_BYPASS naming one adapter entry, that entry returns
its empty answer without calling K. Routes-check then fails 39 tests
that pass with K when has_credential_events, control or seeds is
skipped, and 5 when attach is skipped (the bound control, delegated
range, navigate link, select option and window scroll payloads). The
suites called K 79,165 times, among them web_address_control 47,557,
web_address_credential_events 8,888, web_address_seeds 186 and
web_address_attach 180. With one write per trace line the trace no
longer interleaves.

## Baked arms at rung 3 (compiler 3214567e, merge 7602c1a53b)

[observed] oracle/adapter/baked_arms.rs now replaces web/src/baked_arms.rs
in the linked tree. K (baked_arms.lsrk, unchanged) makes every
decision: which When regions a selected resource's Boolean field
decides, which of the two reserved guard derives each region uses and
in what order they are allocated, the guard names and code bytes, and
the branch a guard subject selects. The adapter lays out derive,
resource and region rows as byte spans. It then replays K's guard bytes
through exact-plan's `Asm` and `PlanBuilder`, which own the plan, and
asserts that the bytes reassemble exactly and that the derive id
matches K's.

Linked suites over the 7602c1a53b joined archive (oracle/linked.json):

| suite | passed | failed | ignored | failures outside the stock lists |
|---|---|---|---|---|
| exact-static-web | 1,035 | 50 | 250 | 0 |
| exact-web-routes-check | 85 | 6 | 21 | 0 |
| baked_arrangement, ignored cases with exact-web-bake | 1 | 1 | 0 | 0 |

The baked_arrangement failure, reports_live_menu_refusals, fails the
same way on the unmodified tree. That run used a private target
directory and the same command, and the assertion output is
identical: the fixture's expected spans and messages are stale. The
suites made 60,095 calls to web_baked_branch, 38 to web_baked_mark and
20 to web_baked_guard.

R9 holds for each entry:
- Skipping mark, guard or branch fails two web library tests:
  `app_data::tests::opposite_baked_guards_resolve_in_cold_route_evaluation`
  and
  `regions::continuation_tests::sparse_route_selection_keeps_continuation_slots_beside_a_baked_guard`.
- Skipping branch also fails `baked_arrangement_omits_dead_menus`.
- The four address entries still fail routes-check (39, 39, 39 and 5 new
  failures).

[inferred] Each branch call rebuilds the derive table: 60,095 calls,
each O(derives). The adapter could build the table once per plan;
that cost is unmeasured. Rust stays in place for shipping until parity
is measured.

## List maxima in the linked tree (not claimed at rung 3)

[observed] oracle/adapter/list_maximum.rs now serves web/src/list_maximum.rs
in the linked tree as well. Rust lays out the type, field and slot
rows, passes the resource owner's `extended` flag and the expression
owner's finite helper, and records K's demand flag. The second linked
run (oracle/linked.json) carries both adapters. It gives:
- exact-static-web: 1,034 passed, 51 failed and 250 ignored;
- routes-check: 85 passed, 6 failed and 21 ignored.

One failure is outside the stock lists:
`every_browser_fixture_script_parses_without_a_browser`. bun could not
find rolldown's native binding, because another process changed the
shared `~/.bun/install/cache` at 01:40 and 02:37. The unmodified tree
fails the same way, and the test passed in the run an hour earlier.

K was called 10,542 times for the runtime helper, 24 for the route
helpers, 664 for contains and 67,769 for maximum.

R9 does not hold for most entries:
- Skipping K at `maximum` fails `regions::scalar::tests::publish_a_cold_scalar_bounded_list`.
- Skipping `runtime`, `helpers`, `contains` or `visit` fails nothing.
- No suite calls `visit` at all.

The one test that reads the runtime helper
(`module_pages_check_declared_bounds_before_allocating_the_copy`) builds
a plan that never asks for it, so the helper is empty with or without K.
list_maximum.rs therefore stays complete at rung 2 only, proved by the
differential vectors and `compare 2100000`. Rung 3 needs a dependent
test that runs the generated `$max` helper and visit checks, and the
web suite has none.
