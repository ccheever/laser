# Web data split port study

| Type | Status | Systems | Author | Date |
|---|---|---|---|---|
| Research | Draft | Laser K, Exact3 web | Codex | 2026-12-15 |

This is a lane appendix to the parallel port study. The brief limits
writes to this group and bars reviewers. Astra 6.3, Fable and Neon have
open seats. The coordinator supplied an independent audit. No panel was convened. This draft proposes no
language change. No adoption is recommended.

## What K owns

[observed] The staged checkpoints started with the runtime writer, then
added document admission and boot, route recognition, common declarations,
exclusive arm movement and publication. The second pass moved library
envelopes, initializer classification, census JSON and SDUI style rewrites
into K. The [interface table](README.md)
names every dependency that remains in the host. This is partial coverage
of all three Rust sources. The generated bindings cross a safe Rust
interface in a separate library because the web crate forbids unsafe code.

[observed] The source graph uses unchanged base snapshot 007 under vendor.
The K portions use base text validation, comparison, search and
JSON quoting. SHA-256 and encoding come through the regions and chunks
helpers. [Staging](oracle/siblings.py) imports the same-crate implementation
of chunk addressing, map integrity, static page eligibility and SDUI style rewriting. It removes a redundant routing
import and an unused display import in scratch. No private replacement
of a shared Exact3 crate was added. The lead join also needs routing.
Omitting it in the first combined build left routing_bytes.lsrk unresolved.
Adding the owning group resolved it. The [lead recipe](oracle/joined.py)
verified and built both targets with ten groups. In the initial audit each had 7,344 approved
sites and 4,319 residual checks. All 18 split exports survived.
The lead's embed smoke check ran 189 wasm calls. It tests the combined
artifact's embed interface. The split tests use the smaller staged graph.

[observed] Rust supplies the plan bytecode and Oxc scope and reference
facts. In K, sorted name indexes replace binding maps. One graph stores
the queue, reach and owner state in five words per declaration statement.
An arm's dependencies may also be reachable from the rest of the library
or another arm. Such declarations remain in the library. The tests include
shared dependencies, live writes, reserved bindings, plain calls that must
preserve the receiver, shorthand and the 1,023 to 1,025 byte boundary.

[observed] All tables and buffers have one call lifetime. The caller
allocates, drops and retries. K validates the table shape and owns its
contents during the call. Slot plus one leaves zero available for no
enclosing node or arm. A rejected edit cannot commit. Independent parse
and publication failures still need Rust. No test demonstrates K ownership
of an entire publication or its cleanup.

## Reproduction and counterexamples

[observed] The [evidence](evidence.json) records compiler and reference
pins and all stages. The reference harness adds tests beside the original
private bodies in a disposable copy. It widens boot visibility and does
not alter the oracle logic. Existing Rust test files are compared byte
for byte with the pin. The selector cases are taken from real plans.
Most library and arm vectors are constructed cases. The private runtime
and route_module differentials use the original function source extracted
for rustc. Those two differentials alone cannot establish crate parity.

[observed] The unmodified reference passed 16 split tests. The first adapter
passed 13. Three boot vectors then failed on every K build, with 109 of
112 tests passing. The failure in the Rust tests included this message.

```
index.html has no boot that opens the runtime
```

The generated boot omitted the closing parenthesis on the runtime import.
Fixing the bytes made the three vectors and all 16 tests pass. Rerunning
after moving the route views and publishing the import map kept all 16 green.

[observed] On compiler 3214567e with Rust 1.100.1, six injected Rust
tests, the loader and file map supplied 239 vectors. These cover 85
selectors, 38 admission decisions, 35 initializer classifications, 15
common libraries, 13 arm moves, 12 chains, 14 boots, five style
rewrites, four publications, four runtimes, four tab expressions, three
sets of route rows, three census values and four file maps. Another 37 cases exercise
limits, invalid tables, ordering and misuse. All 276 passed optimized
native, ASan/UBSan, Pilot and wasm32. Eight direct wasm ABI checks
passed. A fresh Git export with an empty cache and no configured Rust
tree passed the K-only run.

[observed] All nine vendored snapshot 007 files matched the base.
The split unit has 82 distinct declarations, 17 eq_at calls and four fixed
arrays. It uses neither f32 nor Slice[i64]. Each target recorded 2,657
approved sites and 1,690 residual checks. The variable-needle test checks a same-size
final-byte mismatch. The replay unit uses local arrays and runs every
test on wasm. The staged source hash, per-file hashes and entry completion
counts are in the [ledger](evidence.json).

[observed] The first hostile inline route strings exposed a byte error.
The original quote call emitted valid JSON but left inline script
characters unescaped. The initial result on each build was

```text
134 passed, 2 failed
test_web_split_boot_85
test_web_split_arms_104
```

Following base quoting with the sanitize provider now agrees with
resource::quote. The initial initializer harvest also rejected an arrow
using new.target outside its enclosing function. Oxc reported
`Unexpected new.target expression`. The test now parses each expression
inside an activation as the publisher does. Staging the style provider
first raised `ValueError: substring not found` looking for a brace at the
end of a K function. The extractor now reads to the next top-level definition. The first verification run was stopped and
restarted to include the newly available surfaces provider.

[observed] Eight seeded native comparisons each ran one million cases.
The route and library envelope readers and SDUI rewriter check bytes, capacity and
refusal class. Arrow cases compare lexical capture, including Unicode
neighbors, with Rust's predicate. The generated cases do not compare
JavaScript parsing or Oxc scope resolution. The publication oracle uses
the pinned serde_json representation. The adapter converts the K-written
JSON to the host Value type, which is still Rust work.

| Reader | Accepted | Short buffer | Invalid UTF-8 | Other result |
|---|---:|---:|---:|---:|
| Route activation | 121,477 | 60,408 | 745,686 | 72,429 bad wrappers |
| Shared activation | 207,130 | n/a | 192,841 | 399,774 skipped, 200,255 bad headers |
| Arm library | 207,779 | 102,311 | 507,557 | 182,353 bad wrappers |
| Arrow initializer | 291,756 inert | n/a | 507,557 | 200,687 captured |
| Style module | 73,775 rewritten | 159,205 | 457,081 | 309,939 unchanged |
| Tab panel | 259,116 nonempty and 104,894 empty expressions | 182,140 | 362,873 | 90,977 no panel |
| File map | 200,000 | 200,000 | 200,000 | 200,000 truncated, 200,000 bad lengths |
| Activation range | 166,667 | 166,667 | 166,667 | 166,667 bad ranges, 166,666 missing, 166,666 truncated |

[observed] The host invokes web_split_share_input immediately before
each module parse. Batching the guards ahead of the parser could change
which diagnostic appears first. A single module requires no parsing.
The remaining scope data and reparse still require Oxc. At the adapter,
malformed parents now return an error before an unsigned length conversion.
The Rust traversal assumes an acyclic plan. It cannot supply a terminating
answer for the cycle test. Retry buffers grow up to the binding limit.
Whole inputs above that limit remain outside the tested representation.

[observed] Each of the 1,112,064 Unicode scalars flanked `this` once on
the left and once on the right. The K reader agreed with Rust 1.100.1 on
950,123 delimiters and 161,941 identifier characters. The writer cases
select remote, widget or ordinary semantic tags. Header facts also appear
in the fixed vectors. These comparisons exercise the provider through
the split interface. Rust retains the plan and literal producer.

[observed] The shared compiler changed during the first integration run.
I stopped that run after the routes dependent and restarted the gate with
335a4d45. The expanded generated reader comparison also ran in a separate
verification directory. Update 6 supports calls on shared rows and borrowed
arenas. The remaining blockers need a module reader and a publication
context. Row storage alone cannot derive those inputs. The source join
keeps the lead's private helper ordering. The public interface still uses
caller slices, with validated offsets replacing stored loans.

[observed] A first reduction of the cold-scroll mismatch passed on both
native builds but trapped on Pilot for a short eq_at window. Update 2
specifies a trap. A separate two-byte reproducer still differs on 3214567e.
The corrected reduction guards the available length. See [blocker
examples](BLOCKERS.md) for the output and the checked production paths.

[observed] Three of 18 sampled source mutations initially survived.
The tests now reject each one. The table records the first failure.

| Site | Accepted change | Missing observation |
|---|---|---|
| documents.lsrk 95 | row divisibility check replaced by false | Malformed route and path tuple |
| library.lsrk 288 | != changed to == | Retained count in a now empty activation |
| arms.lsrk 188 | or changed to and | Invalid dispatch and selector shapes independently |

All 18 were refused after the additions. On 335a4d45 the sample covered
three changes in each of eight production files. All 24 were refused.
Three changed an exclusive range into invalid syntax. They are compiler
refusals. The reduced diagnostic for census line 59, documents line 104
and runtime line 6 was `expected exclusive upper bound '..<'`.

[observed] For those three operations [ranges.py](oracle/ranges.py) also
excludes the last template, import or byte. All three variants
compiled and returned false on real vectors across all three test arms.
Census vector 122, boot vector 85 and runtime vector 0 were the first
witnesses. The first detector incorrectly treated the runner success
flag as a test result. It raised `AssertionError: ('census.lsrk', ...)`
despite both native rows returning `0 0`. The gate now requires successful
native execution, false result rows and Pilot Ok(0) together.

[observed] The zero-result bypass experiment
also has a failing witness for each of the 21 exported split functions.
That experiment changes direct replay calls. It cannot detect Rust work
left outside those calls. Mutation sampling leaves untested combinations.

[observed] The five complete app builds compared identical file sets and
contents, 52 files and 833,455 bytes in all. The raw comparisons used
build_unmeasured with development disabled. The reference digests in the
ledger identify the trees. The case order matches [sites.rs](oracle/sites.rs).

| Fixture | Files | Bytes |
|---|---:|---:|
| Notes | 8 | 98,371 |
| Routed fixture | 9 | 67,981 |
| Read routes | 9 | 66,234 |
| Stack routes | 10 | 93,129 |
| Shop | 16 | 507,740 |

## Audit and language reassessment

[observed] The [audit response](AUDIT-RESPONSE.md) maps the first six findings
to corrected code and controls. The empty tab case returned no bytes on
all builds until the K test distinguished a missing panel from an empty
Scope item. A plan-derived vector now guards the 108-byte result. The
three accepted mutations returned false on the corresponding original
Rust vectors after the new harvest.

[observed] The seed 7 sample found four further misses. Arm fact validation
needed independent invalid-text and row-width checks. The URL writer
needed a zero-remaining-capacity test at its internal cursor. Publication
needed malformed module spans and an edit ending exactly at the end of
the page. All four faults failed after the additions. The separate
capacity test covers every shorter buffer and an exact fit. The first
form passed the native and Pilot tests but failed Lean certification for
the wasm replay. Bounding the loop by the actual fixed buffer size and
breaking at the observed result kept the coverage and certified.

[observed] The audit checkpoint recorded 32 fresh refusals under 3214567e
and 12 retained refusals under 335a4d45. The latter cover unchanged
initializer, library, selector and runtime inputs. Four range changes
(arms 44 and 126, publication 117, runtime 6) form invalid syntax.
The seven targeted changes are separate executable counterexamples.
No claim is made about exhaustiveness or the cause of every other
sampled refusal.

[observed] The Update 7 reporter distinguishes completed entries from
files that failed before execution. The check verifies the path, entry
status, count and terminal status of each test. It records hashes of the
actual source because the compiler cache log may reuse the same interface
identifier for two different bodies.

[inferred] Explicit edited slice parameters make the two sort workspaces
reviewable. Reusing the pair table avoids a separate allocation and
preserves the export signature. Sharing declarations and borrowing
arenas across calls do not supply Oxc scope facts, plan matches or a
mutable WebPrepared. No language extension is proposed. The new blockers
are about the information available to the caller and the unported
publisher. The word arena and suffix problems remain reduced examples.

## Authoring and performance

[observed] Named slice arguments make ownership and edit permissions easy
to review. Flat tables need repeated width and position checks. A mutable
loan of an Arena[u32] failed with LSR0107. Checked prefixes of caller
storage worked. A single combined declaration walk also failed to verify
with Lean. Splitting the read set, intersection and pruning into bounded
helpers worked. No isolated Lean counterexample was retained, so this is
authoring friction only. The lane blocker file records the arena reproducer.

[observed] The runtime benchmark alternates paired batches of 10,000 calls
after one discarded warm-up pair for each input. Both allocate and compare
every byte to the same answer. Rust uses the pinned format expression.
K uses the generated ABI with a zeroed destination and checked conversion
back into a String. Both implementations run in one process.
Peak resident memory was 2,605,056 bytes. The [raw pairs](baseline.json)
give these batch medians and observed ranges in milliseconds.

| Input | Rust median [range] | K median [range] | Median paired K/Rust |
|---|---:|---:|---:|
| No library | 0.676 [0.671, 2.876] | 8.754 [8.073, 34.226] | 11.95 |
| With library | 0.884 [0.840, 2.148] | 27.804 [7.423, 41.215] | 23.99 |

[observed] K lost all 14 pairs. Paired ratios ranged from 2.87 to 50.72
without a library and 8.23 to 35.10 with one. A previous invocation
without RUST_TREE raised KeyError. The top-level script now requires
the variable in modes that need the pinned tree.

[observed] The [descending census comparison](oracle/scale/main.rs)
uses equal numbers of templates and documents. Both programs index
and serialize their own outputs. The prepared Rust strings and K span
inputs are outside the timer. K allocates an order vector and a zeroed
output prefix inside it. The reference builds two BTreeMaps and
serde_json values. This is an equivalent isolated calculation. The
shipping publisher takes additional steps to update the census. Each
pair checks exact bytes. One warm-up and five measured pairs alternate
the order of the two arms at each size.

| Keys per side | Original K median ms | Revised K median [range] ms | Paired Rust median [range] ms | Revised K/Rust median [range] |
|---:|---:|---:|---:|---:|
| 1,000 | 1.797 | 2.080 [0.558, 10.272] | 0.828 [0.659, 7.028] | 0.747 [0.296, 12.410] |
| 10,000 | 247.296 | 11.900 [5.477, 37.810] | 8.458 [7.882, 14.430] | 1.510 [0.440, 4.510] |
| 40,000 | 4,079.997 | 27.211 [26.482, 43.271] | 77.399 [40.009, 150.109] | 0.342 [0.288, 0.674] |

[observed] At 2117bd5c38 the [original](scale-before.json) census process
peaked at 109,379,584 bytes. The [revised](scale.json) process peaked at
109,559,808 bytes. Each figure covers both arms. K now bounds ordering
by O(n log n) comparisons with constant extra sort state, then uses
binary search per document. Input string lengths still affect the cost
per comparison. The previous descending inserts shifted the entire
sorted prefix. Only the census was timed at scale. K won all five pairs at 40,000.
The smaller sizes swung both ways on the shared machine. These ranges
are observed extrema and provide no parity evidence for the publisher. No integrated optimized comparison was run.

[inferred] Packing the entire plan for each selector query and repeatedly
validating strings could dominate a real build. Profile the integrated
publisher before changing either. Reuse validated inputs only with a
lifetime guarantee from their owner. Compare equivalent optimized Rust and
the shipping configuration, including allocation costs, before considering
adoption. The measurement does not justify switching to K.

## Limits of the integrated runs

[observed] All 16 split tests reached K. Two exercise eligibility alone.
For the separate trace run the harness included web_regions_read and
the regions owner's data_eligible conversion. The generated safe binding
records only a completed call and associates it with the Rust test thread.
The loader is called inside the publication graph. The trace sees calls
from Rust to K, so it does not count that internal edge separately.

[observed] The trace then forced a return of zero in each generated Rust
binding before entering K. For each of 22 entries the selected test had
to reach the injected return and fail, then complete the real K call and
pass on restoration. Twenty use an original test. Two extra probes compare
the document edit and runtime(None) with known bytes. Each test must also fail when its completed
K answer is replaced with the default. A separate control substitutes
the original Rust result for each poisoned computation. This must remove
the failure and cause the sensitivity check to reject the substitution.
This still leaves Oxc, plan facts and publishing state in Rust.

[observed] The first routes run had 84 passes and seven failures. Two
tried to create files under a missing workspace target directory while
Cargo used an external target directory. The rerun created the scratch
directory and both passed. The other five failures remain in the ledger.
The additional dependent exact-sdui-server passed 40 cases. Its live
web tests build sites before returning early when Playwright is absent.
That result supplies no browser execution evidence.

[observed] A preliminary exact-session-web attempt produced six passes
and 65 failures across its library and conformance suites. The CLI target
was interrupted after discovery of a literal /tmp path and nested Cargo
invocation. Some temporary files may have been created there. No completed
CLI count is claimed. Representative output follows.

```
error: Cannot find module '$TMPDIR/reference/node_modules/playwright-core'
path must be shorter than SUN_LEN
error: test failed, to rerun pass `-p exact-session-web --test cli`
```

The first web invocation was also stopped during compilation to address
a hardcoded temporary directory. For the completed run a Node preload
redirects only the literal /tmp/exact-p2-sh- prefix to scratch. This
preserves file I/O and leaves the test source and assertions unchanged.
The two Rust test files assigned to this group are checked against the pin
before use. The full suite still fails. No snapshot or byte ceiling was
updated. See [evidence.json](evidence.json) for the failures and the
selected comparisons with unmodified Rust.


[observed] The prior 335a4d45 full gate exited 1. It recorded 1,041 web passes,
43 failures and 250 ignored tests across 88 harnesses. The separate
reference reproduced cold-scroll, the authored-data snapshot, Notes and
the route-request size limit. Both route-request outputs measured 52,523
bytes with a 51,231-byte ceiling. Their scratch prefixes differed. The
routes dependent failed the same five tests with the same messages on
both builds. That checkpoint lacked a paired run for the other 39 web failures.

## Shared file map

[observed] After the lead published WebFile, the adapter stopped looking
up activation bytes in Files and stopped inserting or editing files.
The two K operations load an arena pair from the flat host map. One reads
the requested activation slices. The other edits the documents in order
and inserts assets only when a script was placed. Rust still resolves
routes, supplies activation ranges, holds the import map and converts
the returned census. The row remains partial.

[observed] The first file-map checkpoint passed 260 tests on all four
execution modes and 16 original split tests. Bypassing either new export
failed routed_data_apps_share_authenticated_modules. Restoring each
made the same test pass. A million generated maps exercised arbitrary
content bytes, duplicate paths, malformed lengths, truncation, invalid
path UTF-8 and capacity. Each of the five result classes had 200,000
cases. Four fixed Rust examples compare the complete serialized files
after inline, scripted, mixed and no-op updates.

[observed] The first paired measurement for 256 edits and two inserts
started with owned maps and compared all 281,128 flat bytes. Across
seven pairs, Rust had a 0.045 ms median and K including host conversion
had a 2.564 ms median. The process peaked at 8,585,216 bytes. The K
wrapper has to flatten and restore the whole map. Keeping the map in K
between publication phases would avoid that round trip. The other groups
must share a publication root to test this. The benchmark excludes
route selection and activation reads. Keep shipping Rust.


[observed] In the [rerun](file-cost.json) Rust took 0.057 ms
[0.034, 0.445] and K with conversion took 10.417 ms [2.146, 59.630].
The median of seven K/Rust ratios was 130.58 [23.44, 1056.17]. Peak RSS
was 7,454,720 bytes for the combined process. Each timed arm gets its
own pre-cloned input map. The K edit arguments are also prepared before
timing. This isolates a phase and leaves the cost of building the edit
arguments out of the result.

## Shared plan view

[observed] The adapter now uses the lead's View and Code conversions.
It supplies route names and derive owners as raw ids because those
fields have no corresponding tables in the shared view. The K code
uses the shared string lookup and NONE value. The containing-node query
would discard lexical arm depth. A bounded walk over the shared rows
counts those arms instead. The selector decodes the entire byte span
using the facts group's plan decoder and stores the first and last
three instructions. The scratch build stages the numeric reader functions
that the decoder uses. Including unused string readers failed the isolated
no_alloc check. The full join uses the facts implementation.

[observed] The first generated selector run panicked in Rust with
`range end index 720 out of range for slice of length 716`. A previous
generated subject survived truncation of the code pool. The generator
now restores each subject in both plans. The repeated run matched the
original route_test on 216,720 matches, 527,352 misses and 255,928
malformed streams, using a compiled stack-routes plan. These inputs
vary the bytecode. They leave the original plan topology intact. Separate
K tests exercise invalid parents, a cycle, nested tab keys, a nonzero
item depth, duplicate strings and independent failures of the direct
router projection. Oxc validation and the edited-module reparse still
belong to the host.

[observed] The [selector comparison](selector-cost.json) exercised all
six regions of stack-routes 200 times per batch. Five regions matched.
Each result was checked against the original routine before timing, then
each batch checked the match count. One warm-up and nine measured
triples rotated the first arm. Cargo used its test profile with opt-level
3 for exact-static-web and exact-plan. Other dependencies kept the test
profile. Fixture compilation is outside the timer. Peak combined RSS,
including the fixture setup, was 31,408,128 bytes.

| Path | Median [range] ms for 1,200 queries | Paired ratio to Rust [range] |
|---|---:|---:|
| Original Rust route_test | 0.138 [0.103, 0.309] | 1 |
| K through the current adapter | 4.852 [3.682, 5.738] | 31.45 [18.27, 49.48] |
| K borrowing one prepared view | 0.065 [0.049, 0.088] | 0.431 [0.258, 0.524] |

[observed] Repeating the selector benchmark initially failed on existing
symlinks in the scratch copy. The benchmark now creates a fresh temporary
tree and renames it into a directory keyed by the Rust pin. Each run
stages the adapter from the original source. The rerun completed.

[inferred] Rebuilding the projection for every query costs far more than
selection on this input. An enclosing K publisher could lend the same
validated view to every query until the plan changes. The caller must
own that lifetime. A global cache keyed by an address could return stale
rows. No such cache was added. The prepared-view experiment excludes
conversion and covers one small plan. Neither this comparison nor the
map measurement establishes whole-publisher parity with shipping Rust.


## Second audit and integration

[observed] The previous ten-group check failed on the updated tree.
The integration build now includes events, controls and hooks. The
13 groups exported 581 functions including 21 from split. Both targets
had 16,177 approvals and 7,564 residual checks. The larger totals
reflect a different set of source files. The 1,650,405-byte Wasm
module passed 189 embed calls. Merging peer changes during the suite
required a second join. At b7bf5293ad the same 13 groups exported
599 functions. The new artifact passed 189 embed calls over 1,696,824
bytes. Each target had 16,651 approvals and 7,676 residual checks.
A fresh Git export of the standalone
unit and providers passed the 276 K tests with no configured Rust tree.

[observed] A quoted path or runtime can contain a line separator with
no angle bracket to force escaping. An edit that misses the lead byte
now fails four cases on the original Rust answers. A fifth new case
has neighboring characters. The boot comparison exercised one million
more inputs. There were 450,945 byte comparisons with the pinned boot,
200,000 short buffers, 199,055 malformed UTF-8 inputs, 50,000 invalid
spans and 100,000 bad row widths. Refusal cases check the binding
contract and a sentinel byte. Rust strings cannot represent invalid
UTF-8. The generator does not attribute those statuses to Rust.

[inferred] Keeping the module-count guard next to an individual
header check lets the adapter preserve first-error order. A shared
syntax reader could avoid building the entire reference table twice.
Passing a parser callback to K would leave syntax and diagnostics
in Rust. First move the parser and publisher state into their owners,
then borrow the resolved spans and one plan view across the operation.
The loader and file-map measurements justify profiling copies and
validation separately at that point. No syntax change is proposed.

[observed] The completed local control for the second audit reproduces
all 43 failed web tests and the same 23 targets across 88 harnesses.
The cleaned failure excerpts agree. Both suites still returned 101.
Both routes runs failed the same five cases and both cold-scroll runs
failed at line 28. All 22 Rust-answer substitutions were detected.
The five site trees matched byte for byte. These observations support
keeping the coverage rows partial. The original Rust implementation
still owns required behavior and the unmodified suites remain red.

## Moving the binding index into K

[observed] An early collision in one scope affects the result even when
a later module cannot be read. With `let $c;` in the first activation
and `broken` as module b, shipping share returned Ok(None). The previous
adapter returned Err("The b module does not open as an activation").
The new [order test](oracle/scope_order.rs) compares four collisions and
four near misses against the pinned body. K checks each resolved scope
before the next parse. The ordinary library intersection still has to
check for reserved reads in statements that might move.

[observed] The adapter no longer creates a second BTreeSet to intern
names or sorts use triples. K stores ranks and WebSplitUse records in
separate arenas. The Oxc reader still builds its own scope maps. The
[generated comparison](oracle/bindings_cases.rs) uses Rust sorted keys
and tuple order as the oracle for this representation. It cannot test
whether a JavaScript name resolved to the correct declaration. A
mutation dropping role 16 from the use list survived the first fixed
tests because the global fell between statements. Another test now
puts local role 15 and global role 16 at the same statement start in
successive calls.

[observed] Each [library pair](library-cost.json) times ten calls after
one warmup batch. The harness alternates order, checks library bytes and
both rewritten modules first, and keeps Oxc in both paths. Rust runs the
shipping function, including its initializer logic. The adapter calls
K for that logic and includes conversion. The web and plan crates use
optimization level 3. Other dependencies retain the test profile.
The combined process peaked at 12,058,624 bytes.

| Declarations per module in pairs | Median Rust ms | Median adapter ms | Median paired adapter/Rust | Range over 9 pairs |
|---:|---:|---:|---:|---:|
| 4 | 0.505 | 0.742 | 2.204 | 0.849–3.827 |
| 128 | 41.415 | 18.834 | 0.453 | 0.244–1.657 |

[inferred] Neither range settles parity. The result includes the
original intersection algorithm, scope resolution and reparsing.
A separate integrated profile should count comparisons and allocations
and measure copying from Oxc before crediting the change in ratio to
the K index. Reusing the index across rewrites needs a stable source
lifetime. No language extension is required for this local table.

[observed] The selector rerun in the same profile yielded a median
full adapter/Rust ratio of 31.349 (25.421–44.429) and a prepared-view
ratio of 0.464 (0.363–0.557). Peak process RSS was 31,719,424 bytes.
