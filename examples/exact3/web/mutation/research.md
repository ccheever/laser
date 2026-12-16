# Web mutation research on Update 7

This experiment covers eight Rust files at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The compiler is 3214567e49a7c269f30b969994aa3e2fde1541a2. Keep Rust in
production. The guard baseline does not demonstrate parity. The full
publisher has upstream owners and failed integration checks.

## What changed

The largest change is in mutation::script. Slot declarations, first-write
lookup, restoration filtering, scheduling, activation assembly and
development table generation now run in K. The slot map uses open
addressing and preserves the first declaration of a repeated slot.
The activation operation returns byte ranges in the same call as the
two possible outputs. A negative length leaves the draft unpublished.
An edit can only use a character boundary. The page owner still has to
apply the deltas and commit the page in order with the control hooks.

The host reads the lead’s action rows directly. It passes plan
strings to web_view_str_is and compares against a separate pool of app
exports. No concatenated or renumbered plan strings cross the bridge.
K resolves fetch source ids, resource names and mutation slot names
in order. A million generated calls to local_request_rows matched,
including 947,173 refusals with exact text and short-output retries.
The host also decodes the original action spans and indexes writes.
A send followed by a malformed instruction must return the decode error
before reporting any mixed assignment. Checking exports by string bytes
preserves aliases between distinct string ids. K scans site keys and
chains marker validation, drawing, transport wiring and final selection.
An empty or duplicated hook is observable even when the normal template
contains it exactly once. Truncating a replacement at its first inserted
copy could change a later search.

The guard walk selects roots from typed code records. Its seen table
keys by offset and length, independently of the row's role. It marks
each range at enqueue time to bound the pending stack on cyclic graphs.
A derive or resource edge still scans the descriptor table. That can be
quadratic. An owner-supplied index and a once-per-generation K cache are
worth measuring. The adapter recomputes the whole-plan predicate.

K now walks the shared node and region tables directly. For ordinary
views it follows a node parent before testing an arm. For routed views
and unread_router it tests enclosing arms before the parent. It uses
the shared baked-arm test for both the baked and settled route ordinal
tables. The cold case skips Navigate unless the event override says
Press. K gathers active handler and resource inputs through the sibling
helpers, follows curried calls, selects timers and continuations and
filters slot initializers. Rust still obtains baked and sparse route
ordinals. K indexes component frames by use id and gathers the first
frame’s targets and curried argument spans in order. Raw frame rows
and the missing cache still need a shared owner. The requested inputs are in NOTES.md.

The bridge converts source values to numeric rows and UTF-8 pools.
K writes JSON punctuation, quoting, field values, CSS defaults and
sorted schema keys. The 256 immutable default rows are committed K data.
An independent Rust check calls the kernel formatter and compares the
whole table, including inheritance and the conditional property ids.
The runtime adapter contains no kernel formatter. The original synthetic
schema projection stays in the test harness to vary defaults and flags.

## Dependencies and limits

The seven base modules in vendor/base/007 match snapshot 007 byte for
byte. Digest is used by the history witness only. The plan types,
reader, instruction layout and decoder and the drawing and routing
files are unmodified copies. The standalone build stages functions
from sanitize, sources and active. It links the shared plan_view module
as a sibling for standalone builds and imports it through the lead’s
join for web. The source owner's request_mount replaced
the temporary local version when it landed. The adapter translates its
anchor status from -30 to -37. The join includes the owners themselves.
The local hook and template selection helpers implement the portions
of events and routes needed by these writers. The plan reader still
needs base text joined to preserve its allocation proof.

A u32 in WebPage, WebPlan or WebCensus indexes someone else's table.
The group cannot dereference it without the owner's lookup, lifetime and
generation rules. NOTES.md and the three failing repros spell out the
missing accesses. Rust still coordinates the wider script, authorization,
source carriers and projection, converts plan and census inputs and
publishes into private page and Edit state. Direct calls to upstream
Rust here are experimental dependencies. These three files remain partial.

## Checks and their limits

Commit e790c608b records the unchanged trial before the new code. It
passed 358 three-arm cases, 251 Wasm cases and 28 altered-return controls
with 927 approved and 616 residual checks on both targets. The unchanged
linked web run passed 1,037, failed 47 and ignored 250. Stock on the
affected targets passed 209, failed 46 and ignored 58. The additional
window-mode failure at window.rs:409 passed five isolated stock trials.
The dependent passed 85, failed six and ignored 21 on each side.
A stale Cargo build script lost the bridge search path when the check
returned from stock to the linked workspace. The first hourly link
failed with E0463. Its retry after clearing those two cache entries
matched all 320 stock reports, including 2,916 failed schedules.
The new bridge uses a distinct build-script path and runs all linked
targets before switching to stock.

The revised replay passes 563 cases in optimized native, forced
ASan/UBSan and Pilot. Both release builds have 1,911 approved and 1,042
residual sites. The Wasm runner replays the 157 captured and 94 matrix
rows. The native matrix enumerates 4,096 host masks, checks 910,917
malformed UTF-8 inputs and compares seven writers on a million inputs
each. There are a million additional cases each for request, wire, mount, script,
census tables, schema, action decoding and the guard walk. Several
comparisons splice the original function into small stand-ins for
sibling owners. The guard generator uses single spans with aliased
roles. These trials establish less than full randomized publisher plans.

The manifest requires 2,542 post-call returns across 300 test and entry
pairs on 26 threads. Removing one return from each pair in turn, or
using an empty Rust-only trace, must be rejected. For every observed
entry a linked case must fail when its wrapper bypasses the actual
call. The independent control build discovers all 20 changed functions
by comparing the patched and original Rust. Its runtime switches
restore each original function in turn. Each unmodified test still
passed and the trace check rejected all 20 substitutions. Discarding
each of the 28 actual FFI results after the call made all 28 selected
cases fail, as did the pre-call bypass. The harness also changes the result of each of 50 K
entries
and requires all altered cases to fail with every original control
still passing. This detects omissions and wrong results on the exercised
paths. It cannot prove ownership of a callback never reached by a test.

Seed 1 sampled five faults per executable file. The initial run missed
boundaries in the action, mount, table, history, wire and guard logic,
among others. The added cases include a colliding probe that wraps to
zero, equal and decreasing offsets, non-tuple keys and an unrelated CSS
binding. On a changed file the sweep ran again with its new vectors.
The first view sweep missed an overlong string span and a short
diagnostic destination. Both now have explicit refusal cases. A false
decoder condition could prevent progress, so K also checks that the
decoder advanced within the current span. A collision case checks the
pending queue directly.

The independent m9 and m13 mutations exposed missing tests at exact
splice capacity and at an action-row remainder of one. Both now fail.
A forced write-index failure returns -46 without asking for growth.
The old half-u32 size cutoff in the index and visited table is gone.
The new request generator compares a million real non-carried request
bodies. Invalid UTF-8 is tested separately because Rust supplies str.

The initial Update 7 sweep also missed the difference between a routed
root and a router-excluded initializer, and a parent id exactly one
past the last node. The two new cases reject both changes. Across the
21 files, 93 faults failed compact replay, four failed compilation and
four failed the additional file-specific replay. The four remaining
changes are equivalent as explained in mutation-survivors.tsv. The
per-file manifest includes both command controls and raw trial results.
The audit is sampled. It does not prove both sides of
every guard or general absence of panics. The two old column operations
live under oracle only so their original checks continue to run.

## Save histories and fixture drift

Rust generates the scenarios and engine observations. K classifies
blocking and writes replies, projects the fixture's selected product,
reports declared refusals and identifies equal histories. The additional
Cargo target preserves the original case data and assertions. Its
observer compares each K digest to Rust SHA-256 before checking first
occurrences and the coalesced runs of representatives. The short alias
tests use full byte strings. All 39,291 candidates enter the observer.
The blocking result is true on 53 candidates. The response sweep covers
both list modes for each of the 65,536 status values.

The fixture selects 30,130 schedules in 492 ranges. A separate run of
the original ignored history test computed 29,482 unique histories in
546 ranges and 9,809 aliases. It failed its checked-in range assertion.
The first observed and stock files matched byte for byte. Agreement on
computed histories cannot make that assertion pass. Both the fixture
and the ignored assertions are unchanged.

## Earlier Update 7 integration and repeated trials

The full linked suite passed 1,037, failed 47 and ignored 250. The stock
comparison ran the 24 affected targets, with 209 passes, 46 failures
and 58 ignored. The additional failure was
every_browser_fixture_script_parses_without_a_browser. Bun could not
resolve rolldown/parseAst at authored_data.rs:663. The assertion passed
in three isolated runs and then five alternating paired trials on
each side. It remains a discrepancy in the original run. Both dependent
runs passed 85, failed six and ignored 21, with equal failure names.

The linked window shape case failed two of the first five repeats.
Another 20 linked and 20 stock trials gave three and zero failures.
For the larger comparison oracle/repeats.py ran the same unmodified
test binaries alternately, switching the starting side every trial.
In 100 attempts per side the linked build admitted incompatible shapes
17 times at window.rs:409. The stock build refused compatible shapes
seven times at mode_pins.rs:43. The outcomes differ in direction.
The test rewrites app.forma repeatedly. These observations do not
identify the cause. They do rule out treating the two builds as
interchangeable on this workload. No retry overwrites the first run.

The ignored publication product produced identical reports in order
after excluding elapsed times. Both sides processed 320 batches, 20,431
schedules and 400,077 checkpoints with 2,916 failed schedules. The K
bridge recorded 3,335 calls in the linked product. The stock product
recorded none. Neither original test passed.

After merging 0f568db698 both group compositions checked. The larger
composition lists 13 groups and imports shared as a peer. Both targets
built with 17,078 approved and 7,644 residual sites. All three tests
passed on the three arms. The older fixed expectation of two tests was
wrong once test_ce_order joined the two mutation tests. The harness
now compares the declared and completed sets of names.

The pre-audit integration record at 9a25bbc15efa combines the strict resume run
with the later stock-body controls and the paired reruns. The checks
used the same K archive. The integration-output.txt file preserves
the failure diagnostics. The linked-only parser failure keeps the
stock differential red. The ordered report comparison does not erase
any fixture failures.

## Gate latency and memory

The gate baseline builds 100,000 owned resource and keyed closures per
sample. Rust uses the shipping gate bodies compiled with rustc -O. K
uses the optimized release archive through generated bindings. The
driver checks all six possible selections, alternates run order and
times a Rust repeat. The median times were 3.213 ms Rust and 4.072 ms
K. The median paired K/Rust ratio was 1.075 with a range of 0.704 to
2.157. Five of seven pairs favored Rust. The repeated Rust control
spanned 2.798 to 5.908 ms. Shared machine variance is substantial.

Requested capacities totaled 5,066,512 bytes Rust and 13,466,660 bytes
K. Separate processes reported peak RSS of 2,670,592 and 2,572,288
bytes respectively on macOS. RSS includes executable and allocator
costs. baseline.json keeps every pair. The K caller reserves excess
capacity for each short string. Reusing draft storage and avoiding the
full descriptor scan are candidates for later profiling. Neither an
integrated latency comparison nor a parity claim follows from this
microbenchmark. Failed publication runs cannot support adoption.

## Audit rerun and theme cache

The full stock build now runs every target. Its 47 failures and the
linked build's 47 have 46 names in common. The linked-only failure
accepted incompatible window shadows at window.rs:409. The stock-only
mechanism matrix rejected numeric-derive+design-mode with a BadColor
error. Both builds passed the browser fixture parser check. The
dependent's six failures matched. These are raw assertion failures.

In 100 alternating attempts on each original mode_pins binary, both
failure directions occurred on both sides. The linked build accepted
incompatible shapes 16 times and rejected compatible shapes seven
times. Stock did each once. See oracle/audit-repeats.json. Timing and
allocation differences can change how often addresses are reused.
The rate difference remains a reason to keep Rust in place.

In plan/kernel-helpers/src/bridge.rs, plan_at identifies a plan by
the address and length of its theme array and the identity of its
string pool. The latter is a buffer address in plan/src/pool.rs.
theme_table_at uses this key and a tuple ordinal to return a cached
style table. The two tests build successive plans on the same thread.

Two separate diagnostics use a Rust-only scratch copy. Neither changes
the original tests. From the same environment with TMPDIR pointing at
scratch, run `python3 -B oracle/theme_probe.py` or
`python3 -B oracle/theme_matrix.py`. The observer remembers a digest
of the input when populating a slot. It logs a cache hit if the input
changed while the key stayed equal. The second arm discards that
stale slot and falls through to the original builder. The digest is
diagnostic only. A permanent fix needs a generation boundary or an
exact key that cannot refer to a later plan.

* Window probe, oracle/theme-probe.json. In 100 observations all six
  failures logged a stale hit. None of the 94 passes did. The refresh
  arm passed 100 times, including four runs that refreshed a hit.
* Matrix probe, oracle/theme-matrix.json. One of three observations
  failed on native-checkbox+design-mode with BadColor and stale hits
  for matrix.mode. The exact pair differed from the full stock run.
  Both other runs passed. All three refresh trials passed, one after
  refreshing a stale matrix.ink entry. The count arrays give mechanisms,
  pairs, accepted cases, total cases and generated documents.

These trials establish a failure mechanism in Rust without K linked.
They cannot identify every cause in the original binaries. The
comparison retains each original failure. No refresh is enabled in the
production bridge, the control tree or the default check.
