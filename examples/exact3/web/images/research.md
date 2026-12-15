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
time was 112.6 ms for Rust and 425.6 ms for K including its generated ABI.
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

The adapter uses the unchanged upstream plan K bytecode and unsettled
modules with their types, reader, entry and layout tables. An independent
join with base text keeps the plan reader's no-allocation proof local.
The production group needs no plan library when handed decoded facts.
The host retains the Plan, filesystem paths, typed resource values,
lowered expressions, publication maps and outer incremental digest.
In particular, Rust still flattens resource values and packages handler and
scope tables in oracle/adapter/plan.rs. The graph solver works over those
trusted rows. Windows identity conversion has only synthetic coverage.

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

Three stock Rust harvest tests and 29 K tests passed. The 1,375 vectors
consist of 1,085 headers, 268 fixture rows, six ordered walks and 16 cache
histories. All three K test arms passed with no fuel exhaustion. Native
generation returned 176,288 dimension pairs, 823,689 absent results and
23 panic sentinels. Wasm replayed all 1,085 headers. The native and Wasm
module builds each reported 1,215 approved sites and 675 residual checks
across their dependency graph. The native upstream plan helper library
reported 232 and 93 respectively. Builds also passed with RUST_TREE unset.

All 36 named faults were rejected. Of 320 sampled mutations, 311 were
refused including two on recheck. The nine equivalents are documented.
The K plan adapter resolved the earlier link failure with an independent
build-script path. The final focused run recorded 394 calls from nine of
11 unit cases and 408 from all five root cases. The root publication
assertions ran on native only, so that replayed row stays at rung 1.

## Small compiler reproducer

The Lean gate refused two nested-loop shapes. Both were rewritten in K.
There is no active compiler exception. The original source is the duplicate
check in web/src/assets.rs collect. Save the following independently
reproduced reduction as cutpoint.lsrk. The loop bound can even stay zero.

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

I extracted web_images_seen so the collector still owns the scan and
the diagnostic disappears without changing the order of the sources.

## Unmodified dependent

The final exact-session-verify run passed 114 tests, failed six, and
ignored 16. The passing protocol and web witness reached collection,
dimensions, URLs, media and policy through K (six calls). Four failures
concern Notes source or expected counts, including nine held and one
unknown where the test expected eight and two. The other failures are
the unlisted ACCOUNT_SOURCES static in engine/core-link and a retired
Boolean operator in a Contract fixture. Rustdoc also reported E0463 on
two dependencies after the nested CLI build. See the [failure output](oracle/failures/exact-session-verify.txt).
The logs keep the failed assertions and omit repeated successful test
lines and dependency compiler warnings. Full logs stay in scratch.
An [isolated retry](oracle/failures/doc-retry-exact-session-verify.txt)
after the web suite rebuilt the dependencies and rustdoc exited zero.
There were no doctests in this package.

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
passed. Total results were 1,034 passes, 50 failures and 250 ignored.
The trace recorded 930,967 entries, including 2,701 collections during
the passing mechanism matrix. All five root asset tests passed again.

The parser counts the final libtest result for each Cargo target.
The browser fixture embeds two failing child results, and dimensions
embeds one passing child. Counting these twice yielded 1,035 and 52 in
the first tally. Recounting the original log by target corrected both.
The [linked failures](oracle/failures/exact-static-web.txt) and the
[lead's unmodified control](../oracle/failures/stock-exact-static-web.txt)
had the same multiset of failed names and Rust panic locations, including
the nested failures. This comparison does not imply byte-identical logs.
Missing esbuild, unavailable loopback, stale digests, byte ceilings,
fixture anchors, missing route records and retired syntax remain visible.
Neither suite meets the integration gate.
