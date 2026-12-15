# Timer emission study

The first slice matches Rust on 36 hook calls in all three execution modes.
The input and output live in separate caller allocations. A sticky negative
cursor keeps a short write from later publishing a partial suffix. The
diagnostic channel separates empty text from failure. The writer needs no
heap. The local helper specializes the events group's replace_once for
constant ASCII anchors with no escaped characters. Base 006 supplies UTF-8
validation and byte search. The reference call uses the original turn_work
module and the verbatim events helper.

Clock emission matches the Rust plan oracle and counter suite across 230 calls.
K stages successive replacements in call-local byte arenas. Entry removal can
make a new hook. Inserting the user key only in the final pass protects hook
words within that key. The timer template and display-frame extension are
committed K byte literals. The oracle borrows the plan decoder, active walk,
mode selection and expression lowerer from the neighboring Rust modules.
K owns the PerformanceNow predicate, snapshot and policy order, table and
key composition, deadlines, frame epochs, elapsed sampling and cleanup text.
The original plan's facts cache stores the returned decision.

## Wall facts

Descriptor words name a resource and its ordinal field alongside UTF-8
source and name spans. K walks the decoded instruction pairs with one
lookahead and maintains an ordered list of distinct declaration indices.
This handles repeated whole-resource reads and the same field on two
resources. Only admitted fields get numeric tags. K writes defaults and
validators in declared order, projected reads in lexical order and the
development lookup from the first declaration. The gate writer specializes
the mutation group's resource_gate for this row. Raw baked values and
locale strings reach the common boundary through the existing resource
owner's value and quote functions. K accepts their completed JS tokens.

The 153 additional vectors include all admission errors, individual and whole
resource reads, an unknown field, out-of-range field access, two resource
declarations, both baked enabled states, empty through three gates, a local
clock and locale fallback. The fixtures use the unmodified web modules in a
scratch Cargo test with a private test harness. 383 vectors passed across
optimized native, ASan/UBSan and Pilot, then again in WebAssembly.

## Baseline

[Paired samples](baseline.json) measure the hook insertion in mutation.js.
Each pair checks all bytes of 2,000 fresh results and alternates which arm
runs first. K validates input and Rust validates the K output for String
ownership. Rust starts with a borrowed str. Each K result vector reserves
10,218 bytes and each Rust String ends with capacity 10,638 for 10,200
bytes of output. Capacity is a lower bound on the memory held by that call.
It excludes stack, allocator metadata, prior Rust reallocations and process
RSS. K allocates no internal heap for this writer. The much slower K samples
do not support replacement. They include scalar UTF-8 validation, scans,
copying, checks and the ABI. The host was running concurrent builds.

The paired medians were 5.48 ms for Rust and 79.19 ms for K per 2,000
outputs. The run measures one hook in an existing runtime. It says little
about whole-page cost, maximum clock arena size or browser scheduling.

## Dependencies and representations

The timers row has no prerequisite group. The adapter consumes decoded
instruction pairs from exact_plan and the active walk from the web crate,
including handler actions and continuation roots. These are plan inputs.
Scope lowering, window selection, resource expression lowering, quoting
and serialization of baked values remain calls to their existing owners.
No new Exact3 library implementation is required for this boundary.
The two local specializations are the fixed-anchor replacement in
writer.lsrk and the wall resource gate in wall_time.lsrk. Review these
when the events and mutation owners publish compatible entry points.
The handoff output uses an ordered decimal list in place of a generic
serde_json serializer. I replaced a local digit loop with base_digits
from base 006 and vendored its unchanged number and fields modules
alongside text. Both targets verified 423 sites in the group with 140
residual checks. The whole module graph has 630 approved and 322
residual sites including unused shared number operations.

## Test boundaries

The committed answers cover 36 instrumentation, 194 clock and 153 wall
cases. The clock fixture, tabs, frame, root repeat and wall contracts
are compiled in the original crate with a private test harness. The
counter test compiles the original module with its original replacement
helper. The vector replay compares complete strings, status and order.
The WebAssembly run also exercises short destinations, malformed
descriptors, truncated Unicode and independent start and end splits.

The million native iterations use xorshift starting at 0x1172011.
Each varies hook prefixes, counts, hook collisions and arbitrary u32
row offsets. Admission flags and cached field masks repeat. Sampling
and events draw from 128 masks and modes, and reads draw from a bounded
set of decoded sequences. This is not a million independent plans.
Malformed inputs are detected with Rust's UTF-8 check before calling
the K boundary. The generated stream uses an empty clock table. Complex
frame, keyed and handoff output is tested by the committed cases.

The timer writers are synchronous. Capacity refusal discards scratch
and the adapter retries, doubling to the u32 limit. The limit and actual
allocation failure have not been stress tested. The browser scripts are
compared byte for byte. The tests do not cover arbitrary browser locales
or every scheduler interleaving. No host completion or cancellation
protocol is needed for emission.

## Development findings

The first replay used an exclusive shortened slice and tried to inspect
the parent array. LSR1003 required a temporary whole-array loan for
the exact sized destination. The Wasm driver retains short-buffer tests.
An early replay generator recognized only instrumentation, and a Rust
wildcard import missed Plan. Fixing the entry table and using explicit
imports made the extended harness executable. The Linux clang driver
needed its versioned wasm linker name, supplied in scratch from the
installed Rust toolchain. A Cargo switch between the reference and
linked workspace lost the rlib search path for a dependent. See
[first link output](oracle/failures/first-link.txt). The wrapper
supplies the path and the generated binding crate explicitly.

Initial mutation trials exposed gaps for locale spans, UTF-8 boundary
splits and an overwritten status on a short write. The new misuse cases
check each side of a split and require an untouched status on failure.
A single targeted edit must trigger an assertion after its unchanged
control passes. The separate kmutate sample uses seed 1172 and a limit
of 40 per implementation file. Mutant modules include the called base
definitions verbatim. Full unmutated replay uses actual module imports.

All 27 targeted changes failed their assertions. Of 150 sampled edits,
146 were refused and four had equivalent behavior for all reachable
calls. The repeat run agreed with [the review](mutation-survivors.tsv).
All 30 instrumentation edits were tried. The sample covered 40 of 642
clock edits, 40 of 814 wall edits and 40 of 68 writer edits. An earlier
review table failed after the new import moved three lines and introduced
the signedness edit. No timeout or unreviewed survival counts as a pass.

## Integration attempts

Both assigned targets passed 11/11 on stock Rust and again with K.
The single root-repeat case builds through K and drives the matching
runner trace. The clock file also runs two size helpers and two runner
traces without a web call. Its fixture plans are in the vector set but
the whole Rust test row stays at zero.

A preliminary exact-session-web library run had 6 passes and 62 failures
including denied loopback servers. I stopped the superseded CLI stage
during its nested builds when switching to the base formatter. See
[the library output](oracle/failures/session-before-base.txt). After
switching trees the generated comparison encountered
[an E0463 for exact_delivery](oracle/failures/delivery-cache.txt).
A targeted offline Cargo clean for exact-delivery and rebuild passed
both generated tests, including all 15 bypass checks.

The final dependent is the lead's routes crate. Two tests write reports
directly under the workspace target directory even when CARGO_TARGET_DIR
is elsewhere. The [initial run](oracle/failures/routes-before-target.txt)
failed those two writes. Creating the directory in the scratch workspace
and retrying the unchanged suite yielded 85 passes, 6 failures and 21
ignored. The [six failures](oracle/failures/exact-web-routes-check.txt)
have the same names as [stock](../oracle/failures/stock-exact-web-routes-check.txt).
The declared split check fails earlier here because Bun cannot resolve
rolldown/parseAst. The other failures concern missing regional records,
a keyboard seed, a Bun publication suite and a source line limit.

The web library passed 451 cases, including the five in-module clock
and instrumentation tests. Four failures report missing esbuild and
117 cases were ignored. The publication check reports exactly the same
89 changed paths, including apps/web-fixture/clock/index.html, as the
lead's stock Rust run. I did not regenerate recorded pages.
The authored-data script parser fails before parsing any generated
JavaScript. A [direct import](oracle/failures/stock-import.txt) also failed
from the untouched Rust web directory with installation disabled.
