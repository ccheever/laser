# Hostless session verification

Experimental port of exact-session-verify. Shipping Rust stays in place.
The table defines the runtime boundary. [Coverage](coverage.csv) distinguishes
implemented functions from plans. The nested [API](api/) has its own owner
and coverage. Paths here exclude that package.

## Public interface

| Rust item (including reexports) | K counterpart | State owner |
|---|---|---|
| api | sv_run in the API package | API owns receipt validation and wire data |
| Options, Default, DEPTH, BUDGET | vfy_verify, VFY_DEPTH, VFY_BUDGET | Walk owns bounds, merge mode, lowering policy, protocols and fault tag |
| Built, Seed, Refusal | vfy_verify, vfy_seed, vfy_verify_text | Walk selects a constructor, fault and typed error. Caller owns the engine handle |
| verify | vfy_verify | One run owns roots, frontier, projections, probes and claims until publication |
| served, SEED, receipt | vfy_serve, VFY_SEED_NAME, vfy_wire, vfy_serve_text | Service owns process choice, option decoding and findings. Host supplies environment and child I/O |
| Answers, answer, stateful, state_key, reset, closure implementation | vfy_provider, vfy_same_call, vfy_settle | Provider owns external state. World owns cache and fork reset order |
| Process, start, Answers implementation | vfy_process | World owns request key, timeout and reply selection. Host owns channels and child |
| canonical::CanonicalState, from_core | vfy_canonical | K appends a tagged key to the core bytes and computes SHA-256. Core supplies opaque facts and work count |
| canonical::ExactStateIndex, Default, lookup_or_insert, merges, collisions | vfy_index | Index owns bucket order, retained bytes, indices and counters |
| canonical::StaticClass, CLOSED_STATICS | vfy_static_class | Immutable K inventory maps path and name to class |
| canonical::scan_rust_statics_in_source, verify_closed_statics_inventory | vfy_scan, vfy_inventory | K owns source cursor, test exclusion, discovery and diagnostics. Host supplies directory and file operations |
| scene_checks::Offset, HOSTLESS_SCENE_SCOPE | vfy_pointer, VFY_SCOPE | Snapshot owns offsets. K chooses samples and scope |
| scene_checks::OccludedControl, ReachabilityReport, passed, check_pointer_reachability | vfy_pointer | K owns eligibility, ancestry, ordered samples and misses |
| scene_checks::FocusReport, passed, check_modal_focus_and_back | vfy_focus | K selects top modal and orders focus violations |
| scene_checks::RouteCoverReport, passed, check_covered_routes | vfy_cover | K selects opaque top and collects interactive entries below it |
| scene_checks::QuietScrollAdvisory, check_quiet_scroll_advisory | vfy_scroll | K classifies tag and attributes, selects first literal ID and advisory |
| symmetry::SymmetryReport, eligible, analyze_file | vfy_sym_visit, vfy_sym_event, vfy_reason, vfy_eligible | Analysis owns entity set and ordered disqualifications |
| symmetry::OrbitValue, OrbitState, OrbitRepresentative, canonicalize_orbit, receipt_scope | vfy_orbit, vfy_orbit_scope | Per-state table owns first-use ordinals across slots, URL, requests and events |

## Internal ownership

The walk retains parent indices across forks. A fork owns the engine until
its last observation. The world owns pending, cancelled and retired releases.
Failure and ordering probes keep their own schedules and witnesses. A replay
owns a fresh session, directory and checkpoint. The journal survives a child
exit. The host executes individual effects. No borrowed slice survives a call.
Rust owns the external data types and their storage. In particular the
host keeps engine, carrier, session and snapshot handles and the public
report objects. Each selected operation is synchronous. A K index into
a host collection is meaningful only within that run. The integration
overlay replaces the 21 verifier modules. It keeps the API and engine
dependencies at their pinned Rust versions.

## Reproduction

Source the port environment and set `RUST_TREE` to the pinned reference
checkout. Set `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` to writable scratch
directories. Run `VFY_BENCH=1 VFY_HOURLY=1 ./check.sh` to collect differential,
timing, integration and ignored test evidence together. The command
returns a failure if any suite fails. Without these options it runs
the regular differential and integration suites. Use `./check.sh bench` for the paired samples alone. The K replay alone uses
`./check.sh replay`. It needs the K tools and writable scratch space.
The Rust tree and pin variables can be unset for this mode. The native oracle
uses Cargo artifact messages to link the unmodified library. Point
VFY_ORACLE_TARGET_DIR at separate scratch storage to isolate the stock
artifacts. The integration copy refreshes the timestamp of the carrier
builder because Cargo can otherwise reuse a stale embedded workspace
path and resolve the same package from two trees. All vendored
base code matches snapshot 007.

The 25 JSONL files contain 619 records. The replay generator expands
each inventory row into the original lookup, a lookup with an unknown
name and one with an unknown path. The two projection implementations
share the same Rust answers, as do the two scanners. The check records
875 grouped cases separately from test functions and generated inputs.

Each full or differential run needs kmutate, Node and a Wasm linker.
The runner stages each implementation with its joined K dependencies
and assertions derived from the committed records. It builds and runs
the unchanged copy first. It then builds each seeded copy with Lean
and runs the Wasm test exports. Compiler rejections and failed replays
are separate outcomes. Runner errors, timeouts and unexplained
survivors fail the check. The TSVs in the K workspace show each
sample. The check never reads a committed mutation log as evidence.

## Canonical state

K owns the provider tag, little-endian length, byte copy, digest, exact
index, merge and collision counts, declarations, class table, path filter,
ordering and diagnostics. The caller supplies core bytes, immutable labels,
work count and storage. The adapter holds one owned state per accepted
index row. K requests rows by number, checks the full digest and bytes,
and returns the first matching index. A grow request precedes changes to
the chain. The caller must discard the job after an unexpected trap.

The source reader returns complete triples of line number and name byte
range. A short loan yields the required count so the same immutable input
can be retried. Invalid UTF-8 yields an unreadable-file diagnostic. The
host enumerates directories and opens files on K requests. The exported
Rust constant table comes from the committed K constants. The original
runtime inventory is left intact, including its stale entry.

The ABI counts slice elements in u32. Projection uses a separate
header, transfer and SHA-256 state for inputs that exceed one loan.
The full length feeds the final padding block. The exact index advances
a u64 byte offset and accounts once for each match or collision. The
streaming scanner carries the declaration, comment, quote, brace and
UTF-8 state across loans, returning absolute u64 ranges. Large
inventories merge sorted runs by lending just two paths at a time.
The ordinary packed index still uses u32 row links. Other single-loan
APIs retain the ABI bound. See [audit response](AUDIT-RESPONSE.md)
for the limits of the size tests. The host retains physical allocations and
translates typed Rust results. The adapter has no serde derives. The
oracle contains 4477 Rust lines, 1299 Python and JavaScript lines and
3487 K test lines. The adapter contains 8683 Rust lines before generated bindings and constants.
None counts toward coverage.

`./check.sh differential` runs through rung 2. The default command also
creates an isolated Cargo workspace under TMPDIR, replaces
the covered modules, builds exact-cli, and runs both test suites with
`--no-fail-fast`. It reports failure for any red suite. Use a scratch target
outside the reference tree. The unmodified reference fails the inventory
assertion and several fixture expectations. Keep those failures visible.

To replay a selected mutation group after creating a scratch directory,
run `python3 oracle/mutations.py "$work" statics` from the crate root. The whole check separately seeds the forced digest and reversed
scroll faults. Negative control bindings can bypass each K entry or
flip a returned digest or byte. A second projection adapter discards K
output after the genuine call and returns the Rust answer. The check
requires this adapter to fail the output challenge.

## Scene checks

K selects eligible controls, emits one sample at a time, walks parent
indices up to the original limit and records five misses in a 72-byte
job. It selects the active modal, checks focus and Back, matches opaque
destinations, checks input eligibility on lower routes and formats all
diagnostics. The advisory folds one tag and its attributes into three bits
for scrollability, reader and first literal ID. Rust lends snapshot and
syntax data, calls the supplied offset callback through Snapshot::hit,
and materializes result vectors in caller order. Snapshot queries and
Node::walk are still supplied by the external crates. They are outside
the measured port. No claim about rendered pixels follows.

Use the same mutation command with scene_checks.lsrk and replay scene.
The reference compiles both D5b fixtures and exercises focus and route
reports with changed roles, opaque sets and missing nodes. The seeded
scroll comparison checks one million generated elements including
nonliteral attributes. The K tests also exercise private job transitions.

## Failure views

K requests resource and mutation names by ordinal, requests pending-more
only for a head, routes schema success or failure and determines whether
to read a resource or mutation. The guard recognizer accepts exactly six
bytes, one of the three failure opcodes with its little-endian index,
then Return. The witness job asks for the literal ID's arms, then for
the first When arm's code and, if needed, its shared argument alias.
The adapter supplies Plan and UseViews iterators, the schema snapshot
and engine calls. It never decodes instructions. The oracle includes
the private Rust module from the reference checkout and compiles five
plans from requests_tests.rs. It checks both the pre- and post-delivery
observation in separate engines. Use replay failure_view for mutations.

## Seeded panic

K selects the last turn, asks for detail only when there is a turn, and
either keeps the verdict or constructs the panic message. The Rust side
raises the requested panic. The wrapper forwards unchanged CoreEngine
methods and translates terminal answers for type dispatch, calls and
the two unavailable location views. The six actual engine cases exercise
both run and replay, and the nine synthetic substring cases supplement
them. The mutation group is seed.

## Child journal and lifecycle

K parses journal lines, rejects malformed numeric keys, splits input lists,
and selects the most recent matching entry. The host retains appended
strings and reached values by index. The index is currently a reverse
linear scan. The adapter owns the file descriptors, process, socket,
session directory and the result returned by the session. K requests
individual actions, selects retries and completion, builds names and
diagnostics, and converts panic logs to single-line entries. The adapter
supplies the host's display of I/O errors and exit status and the external
session API's debug representation of an unexpected reply. The Rust
standard library acquires and releases the handles. File writes that the
reference treats as best effort have the same policy here.

The reference binary doubles as a local subprocess to test crash,
annotation, retry and exit outside a fork. The normal handle exchange is
covered by scripted K completions. The original embedded tests are appended
unchanged to the scratch adapter. Run replay child for mutations. Debug
quoting uses the unchanged kernel/style debug code and its escape data.
The join selects ks_append and the two required num writer functions
from the vendored files. The quote helper receives validated strings.

The journal_io group covers optional environment selection, read fallback,
parse before open, append with creation and best-effort line writes. Its
file-system cases run as part of the child oracle. It has a separate
mutation group and no extra JSON rows. Set VFY_ORACLE_TARGET_DIR to a
separate writable cache if building multiple workspace copies on this
machine. A shared Cargo target can invalidate artifacts during tests.

## Observed state keys

The schema job selects image-aware projection and sequences the walk,
producer and revision calls. The snapshot lends fields and role names.
K resolves the route, reads parent indices, selects roles and control
flags, filters nodes, renders the key and hashes the resulting bytes
with FNV-1a. K sorts the packed writes and HTTP work. It keeps the last
write per non-router slot. Each row is a loan of four byte spans.
The host retains the returned control names, positions and key text.
It supplies raw f32 bits for image dimensions. The oracle compares
the pinned private key module on image-routes and generated text and
image lists of length 1 and 64. The mutation group is key.

## World and carrier

The last-release table spills into retained rows when a packed name
or ticket table outgrows its page. K compares windows of each key,
then replaces the ticket or requests an append. The pending-work
adapter can lend method, URL, target and body in consecutive windows.
The differential forces these paths with page widths 1 through 9.

The carrier job assigns each ask a key, waits 30 seconds per receive,
ignores a stale reply and selects the unavailable diagnostic. The host
uses the existing Carrier transport. The world job requests provider
state, reset and cache lookup. The K code compares source and argument
bytes and decides whether to retain a reply. The settle job enforces
the 64-round limit, consumes sibling tickets in order and stops the
entire batch before the first answer when it includes the stop ticket.
The adapter materializes the externally used pending, retired, cancelled,
held and latest collections. K stores target names and ticket slots in indexed loans. K selects
the pending fields for each Rust tuple. The job supports a
provider supplied by the caller. External provider behavior is outside
the port. Run replay world for its mutation log.

## Symmetry

The syntax reader supplies trees and the expression iterator from
contract-syntax. K requests roots and child fields by tag, counts escapes
and emits reasons in order. Rust inserts the selected names into the
public set. For orbit canonicalization the adapter lends a preorder view
with tagged rows and byte spans. K assigns first-use ordinals, emits
the versioned little-endian encoding and computes its SHA-256. Rust
materializes the public per-entity counts. The orbit and symmetry test
groups cover these paths separately. The Rust probe includes source from
id_and_enum.rs and compares reports for every parseable apps/*/app.contract.

## Session replay

K schedules prefix inputs and settlements, recording, observation,
journal publication, the optional last input and the caller read. It
selects the session constructor and close policy. The host owns the
directory guard and session handles. K renders the exclusive directory
name from the PID and clock and retries collisions up to the Rust limit.
Step conversion uses base 007 JSON quoting. The private oracle compiles a
copy of the verifier sources with a probe appended to its crate root.
The reference journal and both probes share the original Reached type.
The integrated build uses the adapter's type. Run replay replay for the
step, directory, policy and drive cases.

## App-call failure probes

Each ticket presents its cancellation at release and its current state.
K chooses which applies and schedules the three failure kinds in order.
The adapter supplies a fresh engine and stops it at the requested ticket.
K checks the observed release and delivery, selects the first gap or a
candidate and updates six counters. The engine owns opaque capabilities.
The call_failures group checks the work bound for one and eight independent
and dependent releases. The private oracle also runs both cancellation
policies and skips presentation under a seed.

## HTTP failure probes

The requests group compares the pinned failure_law workloads with one
and eight releases. K selects five injections per live release, checks
work fields, counts outcomes and selects the first gap or a candidate.
It orders distinct replay reasons, chooses the failure word and returns
the final claim tag and messages. The adapter passes session and engine
values across the typed boundary, packages public evidence and calls the
replay dependency. The host catches the engine panic at the fork.

## Failure witness admission

K emits a Contract test from one named step at a time. It selects the
last input, inserts a settlement for an explicit launch and checks
the release, reply, assertion and turn results. The test driver parses
and runs the generated source. The API checks that the resulting replay
can be attached to the counterexample. The failure_replay group includes
five injected failures from the verifier's shared-view fixture. The
private oracle exposes the reference's candidate slice for comparison.
The current full integration record is in [evidence.json](evidence.json).
Use VFY_BENCH=1 with the full check to collect timings from the same build.

## Authored schedules

K selects the sidecar cases, checks that the author placed the assertion
after the final tap, checks depth and budget and chooses the replay and
verdict. The session host receives named events and supplies the recorded
turns and the released work. K compares the turn tags and renders the
observed requests with lossy UTF-8 and Unicode trailing whitespace rules.
The session checks dependency supplies the JSON packet reader and matcher.
Its body and wire implementations and Contract syntax dependencies are
unchanged under vendor/session-checks. The join selects just the syntax
and debug declarations the matcher calls. The authored group exercises
short buffers, schedule order, refusal text and malformed bodies.

## App-call ordering

The call_ordering group schedules a late turn, the first delivery,
a duplicate, the seeded extra arrival and the preceding ticket. K
counts each arrival, selects the first gap and violation and reuses
the last unchanged retirement key. The host holds engines, capabilities
and the first URL and arguments for a ticket, target and source. K
selects the first pair of distinct arguments and URLs for a restore.
The oracle uses one and eight independent and dependent releases and
the call-stale app, including a repeat of the first root.

## One-shot HTTP results

The results group compares one and eight releases, including late,
duplicate and newer-first arrival counts. The packet builder consumes
plan tags down to the 128-node limit. K selects fields, orders object
keys and emits quoted JSON scalars or the fallback refusal. The adapter
lends the plan's type tree, holds sessions and sends the selected reply.
K chooses the first violation or gap, whether to run a restore and the
precedence of all reasons in the final claim.

## Properties and facts

The remainder operation uses the vendored base libm fmod. The private
oracle compares both pinned Rust libm and native Rust remainder, with
NaNs compared by class and all other results compared bit for bit.

The property evaluator consumes tagged values, byte spans, names, old
and current writes, and expression observations. K parses written values,
orders comparisons and computes arithmetic, including remainder. Nonfinite
numeric results compare by class. A private probe supplies a step-counter
app, five sidecars and a million generated writes. The certificate and
syntax trees come from the external Contract crates.

The facts job holds a count of controls, the unread count and three
one-based positions identifying the first unread state and first
offending control. K chooses between a replay, an unknown obligation
and a held claim. The termination job sums loop and instruction counts
and takes maxima for rows and steps. The checker supplies proof entries
and their warnings. File canonicalization and path display run on the host.

## Resident verification and URL assertions

The resident bridge exposes the dependency Receipt's private fields
through its Serialize visitor. No serde derives, serde_json serializer
or JSON text parser implement the result in this crate. K consumes
open, close, text and unsigned integer events and specifies insertion
into a public Value. The frame loan has 24 words for this fixed schema.
K supplies field names for diagnostics and chooses the findings. The
API dependency supplies Display, evidence constructors and field getters.
The snapshot in vendor/verify-api preserves the dependency's K source.
Its JSON command protocol is separate from this typed host boundary.

The projection keeps byte offsets for path parameters and assertion
fields. K renders the key, chooses the first assertion and validates
list indices. A host fork obtains the actual router values. The replay
runs the generated test through the session test driver. The URL group
checks one million inputs against Rust split, strip_prefix and usize
parsing, then compares locations with missing tabs and parents, changed
routes, values and queries.

## Walk and entry point

The walk differential also covers apps/apple-gestures with exact
state merging and budget/depth pairs 64/3 and 256/4. It checks that
multiple scrolls are offered and compares ordered paths, observations,
actions, writes and walk counters.

The walk job has twelve u64 words. The vector of admitted states doubles
as the FIFO. K tracks the head and offer ordinal, visits all roots before
taking a step, and chooses press, scroll, Back and timer inputs in order.
The sorted key table uses four words per key including exact timer bits.
A grow request leaves the job unchanged. Exact-state merging uses the
separate canonical index. K controls replay sampling and degradation.
The adapter retains the typed path and engine observations for later
loans. It catches unwinds and reads the elapsed clock. The private probe
compares the panic message when the reference itself indexes a state
that was cut before admission.

K counts route segments, replaces parameters and constructs the unmatched
URL. It chooses the provider and engine, orders the checks and formats
lowering, protocol and pointer findings. Rust supplies the opaque compiler
results and the actual app path. The integrated comparison links the
unmodified optimized library and the full adapter into one process. It
compares both receipts after removing elapsed_ms from evidence. Separate
processes measure peak RSS on the same two apps.

## Additional test inputs

Use the work directory printed by the regular integration run. Both
commands compile the same shadow workspace with Cargo offline and locked.
Use one target directory at a time, outside that workspace. The release
run uses the release exact binary for the session and reading cases.

```sh
python3 oracle/hourly.py "$work" debug
python3 oracle/hourly.py "$work" release
```

The debug run has a separate target for the interrupted property and
Notes probes. The release run follows the stock suite with a separate
URL request probe. Neither is included in the stock test counts.

The regular integration command retains the suite's ignored annotations.
The separate runs use --ignored and report their own results. With
VFY_HOURLY=debug or release the check adds just that profile. Each
standalone run also writes hourly-debug.json or hourly-release.json
under the work directory. The compiler, Rust pin and native library
digest must match the recorded build. The coverage
ledger counts a test file only when its cases actually exercise K. A red
suite remains red even when the pinned Rust reference fails identically.

## Separate sizing experiment

Use `python3 oracle/loans.py "$work"` after an integration run with
the same Rust tree and Cargo profile. Set VFY_ORACLE_TARGET_DIR to a
separate writable directory for the stock build when running both
commands. The script instruments the message writers for walk, facts,
URLs and the entry point in scratch. It measures initial and returned
lengths while checking both receipts against stock Rust. A second build
uses a per-module power-of-two initial buffer covering the observed 90th
percentile. On shortage it discards the partial attempt and retries with
the required size. That build repeats the integrated timing and peak RSS
comparison without profiling prints. Neither variant changes the checked
adapter. The output is a standalone JSON document.

## Latest result

[Evidence](evidence.json) covers both compilation targets and all four
test engines. The regular verifier passed 114 and failed six. Its CLI
dependent passed 166 and failed one. All eleven ignored debug cases
passed. The [release run](oracle/hourly-release.json) passed four
readings and failed the original node-number assertion. The separate
URL response probe passed. [Stock controls](oracle/stock.json) record
the same underlying failures. The [audit response](AUDIT-RESPONSE.md)
distinguishes the original suites from the seven supplemental probes.

Rung 2 covers 21 source files and 15 test files. Three test files
remain at rung 0. The integration gate remains red. See [research](research.md)
for the current paired timings, memory observations and reasons to
retain shipping Rust.
