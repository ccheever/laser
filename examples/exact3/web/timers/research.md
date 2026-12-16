# Timer emission study

The first slice matches Rust on 36 hook calls in all three execution modes.
The input and output live in separate caller allocations. A sticky negative
cursor keeps a short write from later publishing a partial suffix. The
diagnostic channel separates empty text from failure. The writer needs no
heap. The local helper specializes the events group's replace_once for
constant ASCII anchors with no escaped characters. Base 007 supplies UTF-8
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
scratch Cargo test with a private test harness. The first 383 vectors passed across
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

The paired medians were 6.68 ms for Rust and 120.60 ms for K per 2,000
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

The committed answers cover 36 instrumentation, 209 clock and 167 wall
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
the K boundary. Every sixteenth iteration appends one byte from 0x80
through 0xff in rotation. It checks each turn kind, interval, preflight,
clock and all five wall operations for the malformed UTF-8 result.
The generated stream now tests both the empty table and an enabled plan
on every iteration. It varies delivery and handoff, hook order, missing
and duplicate hooks, truncation, development mode, keys, intervals and
frames. It compares both preflight and the final emitted text or error.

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

In the first run all 27 targeted changes failed their assertions. Of 150 sampled edits,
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

## Compiler refresh

The package runs started on 9d7587d8. While the 2,701 mechanism cases
ran, the pin advanced to 91ed8193. I rebuilt the K outputs and reran
the benchmark and all 383 vectors in all four execution modes. The
native archive and Wasm module were byte-identical under the two
compilers. The generated Rust bindings differed only in the initial
checkout comment. Lean approved and residual counts were unchanged
for both the group and its dependency graph. I let that package run finish against the same K code.

## Earlier package results

The assigned pair runs first, then the routes dependent, then the web
library, 86 integration targets and the doctest. Linux uses stripped
test executables. Test names come from Cargo metadata, with batches of
six so completed binaries can be discarded on a shared filesystem.
For this recorded run I ran the later batches alongside the long
mechanism matrix and stopped the original driver before it could start
the same batches again. All 88 web targets returned libtest summaries.
That earlier evidence combined stage logs. The fresh audit below reruns
the whole check with the updated compiler and bounded comparator.

The [web package](oracle/failures/exact-static-web.txt) passed 1,033
tests, failed 51 and ignored 250. The separately reported assigned 11
are already included. All ten mechanism tests passed, including all
2,701 single and pair publications. The documentation test passed.
The [lead's stock output](../oracle/failures/stock-exact-static-web.txt)
has the other 50 failing tests. The one additional authored-data parser
failure also reproduced at authored_data.rs line 663 in an independent
[unchanged Rust run](oracle/failures/stock-browser.txt). The failure set
includes missing build and browser tools, offline socket denials, retired
syntax, unsupported format-7 operations, token or length comparisons
and publication, script and document ratchets. Neither the dependent
nor the package passed. No rung 3 claim follows from individual timer
test successes.

I compared each Cargo target's final failure list, excluding nested
fixture summaries. The 51 web names are the lead's 50 plus the
authored-data parser. All six routes names match. Both exceptions
involving the parser, including the earlier failure in
[declared split](oracle/failures/stock-split.txt), reproduced at the
same lines in a separate stock copy with a fresh Cargo target. This
comparison cannot rule out a second problem hidden by an earlier
failure. Whole-package results still block integration credit.

On the refreshed compiler, the Rust vector harvest matched all 383
committed outcomes again, including status and order. The million-case
comparison, bypass probes, targeted mutations and sampled audit all
repeated with the same counts. The rebuilt Rust binding archive differed
in lib.rmeta only. Comparing all seven members with ar found identical
bytes for the six other members, including the native object files.

The earlier repository gate hit its 60-second limit (60.05 seconds).
The same subcommands run separately passed the seven budget categories,
22 cap tests, issue format and the reference check (310 LLPs, 2,089
references in 47,007 files, zero errors and zero unchecked).

## Hook comparison and fresh audit

The scan found one variable needle passed to eq_at. The current compiler
supports that call. To remove the dependence on that fix, the replacement
loop bounds the remaining suffix before comparing exactly the hook length
with base_compare. The test for a match with zero output remains in the
Wasm harness. All 383 original answers stayed identical. The seven added
answers cover same-length near matches, truncation, an exact suffix,
adjacent removals beside Unicode, every hook kind and a prepare hook
formed when an entry disappears. One targeted mutation accepts any
sufficiently long suffix to simulate the earlier faulty comparison.

The earlier joined timer sources had 56 unique top-level declarations. The check
now rejects duplicates before verification. The two small local arrays
are 20 and 32 bytes. No exported arena, signed 64-bit slice, floating-point
arithmetic or unknown callee appeared. All three unchanged base modules
matched snapshot 006. The Rust harvest removes its previous answers before
execution. The bypass check counts actual adapter declarations and
requires a distinct early-return probe for each.

A second build used a fresh archive of the timers directory, shared types,
the lead's integration helper and the base refresh script with its three
snapshot files. I cleared RUST_TREE, EXACT3_BASE, LANE_ROOT and both
cache paths. The K-only check matched all 390 answers again. Both the
native archive and Wasm bytes matched the main build exactly.

The fresh comparison completed a million iterations, including 62,500
malformed strings. All 15 bypass probes failed as required. The 28
targeted edits were detected, including the former variable-needle
failure. The kmutate sample refused 30 of 30 turn edits, 40 of 40
clock edits (644 available), 40 of 40 wall edits and 36 of 40 writer
edits. All four surviving changes matched the reviewed writer lines.

The full run on 91ed8193 produced 88 distinct web summaries, with
1,033 passes, 51 failures and 250 ignored tests. The routes dependent
again had 85 passes, six failures and 21 ignored. The compiler pin
changed to 335a4d45 during the last integration batch. I merged the
compiler and started the entire check again. The rebuilt native and
Wasm artifacts had identical SHA-256 digests across the two pins. Both
Lean counts were unchanged. No row was partial for lack of typed storage,
and the timer emitters keep their transient storage within each call.

## Full check on 335a4d45

`TIMER_PRUNE=1 TIMER_JOBS=1 ./check.sh` ran end to end on rustc 1.100.1.
The clean K-only replay, fresh harvest, generated comparisons, bypass
probes and mutation audit all repeated the counts above. The original
11 assigned tests passed through K, as did the five in-module cases.
The web log had 88 distinct final summaries, covering the library, all
86 integration targets and the doctest. All ten mechanism tests passed,
including the 2,701-case publication matrix. The 11 assigned tests are
part of the web package total.

| Package | Passed | Failed | Ignored | Cargo exit |
|---|---:|---:|---:|---:|
| [exact-static-web](oracle/failures/exact-static-web.txt) | 1,033 | 51 | 250 | 101 |
| [exact-web-routes-check](oracle/failures/exact-web-routes-check.txt) | 85 | 6 | 21 | 101 |

The failing names again matched all 50 web and six routes failures on
the lead's stock lists, plus the browser parser failure reproduced in
[the separate stock run](oracle/failures/stock-browser.txt). The check
returned 1 and saved [the evidence](evidence.json). All three assigned
sources and root-repeat stay at rung 2. The mixed clock test file stays
at zero. No compiler capability blocks a partial implementation.

## Independent audit response on 3214567e

The [response](AUDIT-RESPONSE.md) gives the complete findings and fixes.
The original adapter rejected 16 row values and two handoff cases before
calling K. The same test now passes 35 comparisons. Handoff values and
wall offsets carry all 64 bits, with the low and high words assembled by
K. The 20-byte unsigned decimal scratch array also fits usize::MAX.
Changing its signedness now fails. The original narrow functions remain
available for existing callers. No slice length or subscript was widened.

The three vendored base files match snapshot 007. Both targets verified
428 sites with 148 residual checks in the timer module. In the graph
including base, 636 sites were approved with 329 residual checks.
The clean archive replay with 412 vectors reported a complete version 2
entry, zero entry errors and zero fuel exhaustion. The WebAssembly run
also checked 96 misuse cases. The million enabled calls matched 631,321
outputs and 368,679 errors. The checks observed 15 real adapter paths
and detected both sets of 15 substituted implementations.

The first sampled clock sweep reported three survivors. It ran in a
worker while Cargo continued testing. A manual attempt to run the wall
and writer sweeps outside check.sh omitted the temporary linker path,
so neither unchanged control ran. Running through check.sh corrected
the environment. The first wall sweep then reported two survivors.
I added the short-arena, template and field-end tests, confirmed the
same clock and wall edits were reached again, and repeated the deliberate
edits and K-only replay. The completed sweeps refused all 40 clock edits,
39 of 40 wall edits and 37 of 40 writer edits. The checked digests for
the earlier 30 turn edits allowed reuse under the compiler update rule.
The [survivor table](mutation-survivors.tsv) covers all four remaining
equivalents. No sample timed out.

The linked run used the production bindings. All 11 assigned tests
and all five in-module tests passed. The web package produced one final
summary each for the library, 86 integration targets and the doctest.
All ten mechanism tests passed, including the 2,701-case publication
matrix. The web result was 1,033 passed, 51 failed and 250 ignored.
The routes result was 85 passed, six failed and 21 ignored. Both Cargo
invocations returned 101. The failing names were identical to the last
run, including the separately reproduced browser parser failure. The
world bundle symlink test passed with the resolved scratch path.

The full driver returned 1 when it collected the initial clock sweep
exception after integration. The recorded evidence combines those
package and generated results with the passing focused sweeps and
fresh replay. The reruns section keeps the earlier failures, counts
and the list of commands. No shipping K or adapter changed between
the full comparison and the retests.
