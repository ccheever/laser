# Image port study

## Header decoding and layout

The first thin slice was GIF. The final corpus has 1,085 headers across
PNG, GIF, JPEG, WebP and SVG. It covers the original decoder fixtures,
truncation, one-byte corruption, marker values, Unicode, numeric tolerance,
duplicate attributes, comments and the 8 KiB limit. The oracle includes the
private functions and fixture constructors from the pinned source verbatim.
Only the fixture calls are instrumented. Every committed expected answer
is rederived in scratch. The linked upstream crate supplies the geometry,
media, path and state results separately.

The native generator performs a million additional comparisons. Rust's
string indexing panicked 23 times at non-character boundaries in the SVG
tag or unit suffix. The comparison catches unwind and expects a distinct
u64::MAX from K. The Rust adapter raises an error at the same boundary.
The message is different. The ABI's no-dimensions result is zero. This
distinction would be lost by catching all panics as absence. The generated
million are native only. The Wasm runner checks all committed headers.

The five alternating pairs in [baseline.json](baseline.json) each processed
2,170,000 headers in the same order with matching checksums. Median elapsed
time was 97.8 ms for Rust and 339.1 ms for K including its generated ABI.
K was slower in every pair. Median peak child RSS was 10,752 KiB on both
sides. This includes process startup, and the shared machine was busy.
There is no isolated allocator or stack measurement and no integrated
site benchmark. Keep shipping Rust.

## Media, state and flow

The 268 rows in fixtures.tsv exercise real plan bindings, style axes,
ordered CSS, HTML, JS, video rows, runtime, hook combinations, malformed
attachment counts, hashed paths, URL suffixes, escaping and digests.
Each nonempty writer output is tried again one byte short. Quoting,
unquoting, number parsing and printing, Unicode mapping, validation and
SHA-256 use unchanged base 006 sources. bytes.lsrk supplies group-local
prefix writing and the source-name splitter. The pinned browser script
is data in media.lsrk. K performs the line filtering at runtime.

The original Rust walker supplies ordered results for five root test
programs and the conditional photo list. A record field and a projected
upstream producer are distinct paths. Interning both and tracing only
reachable fields prevents unrelated IDs and captions becoming files.
Conditional control flow borrows immutable stack heads. Callback locals,
work queues and sorted output survive a join in K. Linear lookup and
insertion into small arenas make this easy to inspect but can be
quadratic on large plans. Exhaustive opcode or ordering parity is unproven.

Sixteen Rust collection trials vary known geometry, installation, emission
and whether an old stamp matches. Compare reads, byte totals, file count,
retained installation, SHA-256, frame hash, dimensions and published path.
Private tests exercise changed metadata, each failure position, stale and
duplicate completions, cancellation, retry, malformed rows, exact capacities,
overflow, bounded allocation, branch joins and action argument selection.
The synchronous Rust original has no cancel operation. Cancellation tests
only establish K's private protocol. The driver owns one commit per job.

## Completing the collector

The integration adapter borrows the parent plan and transports its
instruction stream, scope facts, arities and binding tables. For each
initial and placeholder value, it now passes the original wire bytes
to plan/resource.lsrk. The K reader validates the complete value before
an explicit visit stack emits depth-first field links and string rows.
A refused value contributes no strings. An empty field still needs its
path row. The original Rust flattening routine lives in oracle/value.rs
and runs only on the reference side. The graph solver trusts the other
rows of the admitted plan. Its field path limit of 64 matches the pinned
MAX_VALUE_DEPTH.

The separate plan module joins unchanged plan reader, writer, value
and instruction sources with base text. The first attempt lacked
plan_writer_rollback. Including the writer closed that dependency.
Linking both libraries in the wrong order exposed duplicate base symbols
including laser_base_char_case. Pulling imageplan first keeps one copy.
The production group needs no plan library when handed decoded facts.

K orders names by bytes and original slot, removes duplicates and
returns first occurrences in source order. It builds a separate sorted
permutation for the session cache and binary searches that index on
reuse. A Rust control uses BTreeMap to check both orders and each
lookup. The adapter retains the K tables and projects fingerprint
payloads in the requested order. Publication still owns output file,
dimension and URL maps and its incremental digest. The filesystem
executes resolve, metadata, read and link requests. K decides whether
to reuse an installed file and owns the link diagnostics. Windows
identity conversion has only synthetic coverage.

## New compiler audit

The compiler and Rust pins are recorded in [evidence.json](evidence.json).
Three variable-needle comparisons now use explicit bounds and
base_compare. Equal-length unequal paths and hashes, the app directory
boundary and duplicate keys exercise these sites. The remaining eq_at
needles are literals. Production uses no Slice[i64] or f32 arithmetic.
The largest fixed local is 256 bytes. The harness checks duplicate
declarations, verifies each imported base module against snapshot 006
and compares vendored plan files byte for byte with the upstream K.
Both release builds and both three-arm replays also passed with
RUST_TREE unset.

## Evidence limits and friction

The first mutation sweep exposed missing descriptor, boundary and
flow cases. Added tests cover invalid binding kinds, trailing JSON spaces,
every supported media key, file stamp words, exact diagnostic bytes,
record paths, resource projection, repeated queue entries, callback stack
shape, field order and capacity. The targeted checks require the unchanged
control to pass and each faulty source to compile then return a failing
test. kmutate separately samples 40 faults per production implementation
file with seed 41. It also counts build refusals. Unresolved sampled faults
are tried again on the final corpus. Equivalent changes have individual
reasons in [mutation-survivors.tsv](mutation-survivors.tsv).

Large nested loops in web_assets_collect and test_web_images_cache failed
the Lean cutpoint gate. Separating the inner scan and the eight flag trials
kept both in K and passed. Full native and Wasm verification retain runtime
checks at residual sites. A byte-counted boundary lends one slab per call.
The twelve state words carry no borrowed pointers across effects.
A later mutation control stopped before seeding bytes.lsrk. The
unchanged test binary produced the following diagnostic.

    Lean certify gate failed on `mutant` (496 residual site(s)): test_web_images_failure (function 126) failed Lean cutpoint check

Splitting test_web_images_job_limits from test_web_images_failure
preserved all checks and restored the unchanged control. The sweep
resumed with bytes.lsrk after the 40 resource mutations.

The first adapter run hit offline socket errors in exact-session-web.
After 62 library failures its CLI fixture was stopped during the nested
build. [Output](oracle/failures/early-session-web.txt) includes the last
running tests. A subsequent stock harvest and integration used the same
Cargo target and build-script identity. E0463 blocked the K link. The
adapter now has a distinct build script. The [failed link output](oracle/failures/early-link)
remains for comparison. Mutation results have their own directory after
a sampler overwrote the scratch walk vectors. The byte comparison caught
that collision before evidence assembly.

A focused test for invalid hint values never produces a compiled plan.
Other hint cases reach K, including the normally ignored table. The
media URL refusal unit directly tests the sibling props function.
Neither of these tests is evidence of a K call by itself. The test trace
lists entries by calling thread so the counts can be checked.

## Differential results

Three stock Rust harvest tests and 42 K tests passed. The 1,435 vectors
consist of 1,085 headers, 268 fixture rows, six ordered walks, 16 cache
histories and 60 plan values. Optimized native, ASan/UBSan and Pilot
passed all 34 image tests and eight resource tests without exhausting
fuel. Native generation returned 176,288 dimension pairs, 823,689 absent
results and 23 panic sentinels. Wasm replayed all 1,085 headers. The
native and Wasm image builds each reported 1,287 approved sites and
706 residual checks across their dependency graph. Each plan build
reported 510 and 182 respectively on compiler 91ed8193.

The additional seeded native run compared a million examples per
family. For literals 493,769 succeeded and 506,231 were refused. For
plan values 672,922 decoded and 327,078 were refused. It also checked
one million path sets, quoted strings and name collections each,
including 3,431,020 positive cache lookups and one million misses.
The generators use Rust's pinned header, path and URL bodies, serde_json
on the stock side and the plan crate built by Cargo. The name collection
reference models first-seen and sorted order separately. These comparisons
do not establish equivalence for all source programs.

All 44 named faults were rejected. Each of the ten implementation
files received 40 more sampled mutations. The final sweep refused
387 and left 13 equivalent changes. Each survivor has a reason in
mutation-survivors.tsv. The exploratory sweep exposed missing
start validation, the exact u32 completion bound, lookup at the pool end
and resource field/offset limits. Added tests distinguish those changes.
The [failed cache link](oracle/failures/cache-link) exposed an omitted
is_empty projection. The generated binding trace also needed its
image_log helper qualified at the crate root. Both were fixed before
rerunning the focused and full suites.

The final focused run recorded 394 calls from nine of 11 unit cases and
408 from all five root cases. The root publication assertions ran on
native only, so that replayed row stays at rung 1. The adapter check
also builds three independent probes for rarely called bindings. It
runs an individual case for each of 36 bindings with an injected early
return. The guard checks calls logged after successful K completion
against the case's normal trace. A default answer that happens to pass
the Rust assertion still fails the guard. The original cases exercised
32 bindings. With the probes there were 36 unique bindings. Eighteen
early returns caused nonzero exits. For the other 18 the missing call
was the only rejection in that trial. These probes and bypass trials do
not count as original Rust test cases.

## Small compiler reproducer

The Lean gate refused two nested-loop shapes. Both were rewritten in K.
There is no active compiler exception. The original source is the duplicate
check in web/src/assets.rs collect. The [standalone reduction](repro/cutpoint.lsrk)
reproduced the diagnostic. The loop bound can even stay zero.

~~~text
@export_abi
pub fn web_assets_collect(text: Slice[u8], ends: Slice[u32], edit names: Slice[u32]) -> i64:
	var count: u32=0
	for i in 0..<ends.len:
		let end=ends[i]
		let name=text.take(end)
		if name.len==0: continue
		var seen=false
		for j in 0..<count:
			if names[j]==end: seen=true
		if seen: continue
	return as_i64(count)
~~~

Run the compiler in scratch.

~~~bash
"$LASER" build cutpoint.lsrk --release --lean --static-lib libcutpoint.a
~~~

The compiler returned the following diagnostic.

~~~text
Lean certify gate failed on `cutpoint` (3 residual site(s)): cutpoint.web_assets_collect (function 0), declared on K line 2: Lean cutpoint check failed. Function not proved. See loops on K lines 4, 9.
~~~

The first fix extracted web_images_seen. The final collector uses a
sorted permutation and a first-occurrence pass in K.

## Unmodified dependent

The final exact-session-verify run passed 114 tests, failed six, and
ignored 16. The passing protocol and web witness reached collection,
dimensions, URLs, media and policy through K (six calls). Four failures
concern Notes source or expected counts, including nine held and one
unknown where the test expected eight and two. The other failures are
the unlisted ACCOUNT_SOURCES static in engine/core-link and a retired
Boolean operator in a Contract fixture. The [failure output](oracle/failures/exact-session-verify.txt)
keeps the failed assertions and omits repeated successful test lines
and dependency compiler warnings. Full logs stay in scratch. Rustdoc
passed directly with no doctests. In an earlier run E0463 on two
dependencies after a nested CLI build required an [isolated retry](oracle/failures/doc-retry-exact-session-verify.txt).

The [stock control](oracle/failures/control.txt) ran exactly the six
failed tests across five targets. It used another copy of the pinned
workspace, its own Cargo target, no adapter and the same socket and
temporary-directory settings. All six failed at the same Rust locations
as the linked run. Run ./check.sh control to repeat this comparison.
Its success checks that the failures reproduced. Cargo exited 101.

The evidence audit compared all 149 Rust files in web/tests and 43 in
session/verify to the pin. It also checked the complete hint module and
the Rust test sections of img_dims, media and assets byte for byte. The
conditional-photo test's original Rust walker uses a test-only visited
set inside the replaced function. K advances one instruction cursor
monotonically, including across saved frames and join points. Its public
test result is checked against the same Rust assertion on the string set.

## Full web package

The linked run used the library, all 86 Cargo integration targets in
batches of at most six and rustdoc. The Rust library passed 451 tests,
failed four on unavailable pinned esbuild and ignored 117. The integration
targets passed 582, failed 46 and ignored 133. The compile-fail doctest
passed. Total results on 91ed8193 were 1,034 passes, 50 failures and 250 ignored.
The trace recorded 930,967 entries, including 2,701 collections during
the passing mechanism matrix. All five root asset tests passed again.

The parser counts the final libtest result for each Cargo target.
The browser fixture embeds two failing child results, and dimensions
embeds one passing child. Including these twice would inflate both totals.
The [linked failures](oracle/failures/exact-static-web.txt) and the
[lead's unmodified control](../oracle/failures/stock-exact-static-web.txt)
share 50 failing tests. All stock failure names and panic locations
occurred in the linked run, including the two nested failures. No
additional failures occurred on 91ed8193.

The earlier 9d7587d8 run had 1,028 passes and 56 failures. Six extra
cases failed in caltrain-home when the shared filesystem filled during
a drawer build and artifact writes. The [whole target retry](oracle/failures/retry-caltrain-home.txt)
passed 35 and ignored 17 with 861 calls into K, up from 29 passed and
six failed. Both results are recorded. Substituting only the retry for
that target gives 1,034 passes and 50 failures. The multiset of failed
names and Rust panic locations then matches the stock control.
Missing esbuild, unavailable loopback, stale digests, byte ceilings,
fixture anchors, missing route records and retired syntax remain visible.
Neither suite meets the integration gate.

The first 9d7587d8 check.sh invocation continued the package
suites after its mutation job stopped at the unchanged control. After
the test split, I reran the remaining nine mutation files, the 44 named
seeds and the vectors stage, then combined these with the full run
using check.sh evidence. The K sources did not change between stages.
See NOTES.md for the separate lead join and its sibling collisions.


## Compiler change during the audit

The compiler changed during the last four mutation files. The first
unchanged flow control during installation reported a Lean failure
in base number. It failed before any mutations ran.

    Lean certify gate failed on `number` (237 residual site(s)): base_scale10 (function 2) failed Lean cutpoint check, base_exact (function 7) failed Lean cutpoint check, base_decimal_slow (function 8) failed Lean cutpoint check, base_read_decimal (function 14) failed Lean cutpoint check, base_float (function 15) failed Lean cutpoint check, base_shortest (function 19) failed Lean cutpoint check, base_render (function 20) failed Lean cutpoint check, base_display (function 21) failed Lean cutpoint check

I repeated the affected files and the differential stage using the
archived 9d7587d8 and its matching checker. Commit f73e55d70 records
the Update 4 evidence, including 1,287 approved and 706 residual sites
for images and 509 approved and 183 residual sites for the plan helper
on both targets. The mutation harness now passes the caller's compiler
and Lean checker selection through to each child.

After the new checker was installed, the unchanged release builds and
the Rust-free replay passed on 91ed8193. I restarted the full check on
that pair, including the stock Rust harvest and both unmodified suites.
The two single-worker mutation queues use disjoint scratch directories
and leave two build slots for Cargo. The full invocation wrote evidence
and exited 1 for the two suites. Neither rustdoc nor storage needed a
retry on this run.
