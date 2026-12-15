# Web regions port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop, Verification
**Author:** Codex, web regions lane
**Date:** 2026-12-15

## Decision

[inferred] Keep Rust in production. The loader has a K counterpart for every item.
Seven other source files share work with the pinned Rust build. The
[coverage table](coverage.csv) names the portion compared in each file.
No row has passed integrated acceptance. This is the author's assessment.
The lane bars agents, reviewers and remote calls. The Astra 6.3, Fable
and Neon seats were left open. No independent review was performed.

## What changed as the experiment grew

1. Start with ordered loader substitution. Marker counts must include
   the already consumed prefix. Looking for the next slot after inserting
   authored code would count a marker that came from the author. K scans
   the immutable template and advances one source offset. The Rust
   diagnostic is represented by the first bad marker and rendered by K.
   The first baseline below justified keeping the experiment separate
   while continuing the other sections.
2. Add route guard recognition, sorted candidate merge, sharing thresholds,
   literal path conflicts, SRI and boot code. Template selection needs
   two variants. A bit stack selects and trims the known nested templates.
   Five ordered passes implement the general Rust helper on supplied
   strings. The frozen JS is program data in templates.lsrk. K selects
   the alternatives and fills the holes at runtime.
3. Continuation edits need stable ordering at equal offsets. Arena
   insertion order preserves ties, including adjacent replacements and
   empty insertion points. K checks ranges and source bytes before the
   caller accepts the resulting prefix. The first combined function
   failed the Lean cutpoint check. Separating the copy loop into
   web_regions_splice allowed the same program to certify. The original
   diagnostic reported 284 residual sites without naming a loop.
4. Scalar output and cold scripts have different owners. The scalar
   writer inserts opaque lowered expressions once. A placeholder inside
   an expression cannot trigger another substitution. The timer closure
   propagates through writers to a fixed point and emits in plan order.
   Later changes moved capture, stack assembly, module hashes, map
   attachment and scalar admission into K. The caller still provides
   active code, values and canonical paths. One early test used a zero
   program counter for two successive instructions. The scanner correctly
   treated the second as a new body. A positive second counter now tests
   the allowed case while a separate witness tests the boundary.
5. The last loader section takes values in preorder, with an explicit
   stack for containers. No Rust JSON formatter sits under this writer.
   It covers three-cell rows, empty and nested collections, signed and
   unsigned limits, finite binary64, script delimiters and invalid
   spans. An invalid container or partial row refuses the whole prefix.

6. Compiler update 4 removed the need for borrowed arena copies. On
   this pin an explicit comparison also makes the offset and remaining
   capacity checks visible. A mismatch at the last byte, end-of-input
   empty needle and maximum offset all have witnesses. The new staging
   scan caught a second definition of web_regions_press during the
   draft work. Both meanings now have distinct names.
7. The guard cache uses indices and tags instead of stored loans. K
   issues a direct recognition request and, only when necessary, an
   indirect walk. The VM completion distinguishes failure from a valid
   non-Boolean. Snapshot handles provide LIFO scalar view scheduling.
   Indexed gates follow shared derive bodies at most once. A name
   projection can skip an alias at one use without losing a different
   use that consumes the whole entry. All of these tests still depend
   on accurate host facts. The seven [small examples](BLOCKERS.md)
   isolate the missing inputs.
8. Eligibility now projects frame ancestry, stack subjects, resource
   reads and validation writes. The first adapter passed all private
   observations but failed an unchanged data-split test. Applying
   the request exclusion twice masked the test's injected address
   decision. The fixed adapter honors the returned fact. The original
   seeded test and a direct K regression exercise that distinction.
   The cold module and roots now take string pairs. K emits and escapes
   the JSON. The adapter no longer turns these tables into JSON values.

## Dependencies and ownership

The shared WebSpan is imported from the unmodified web types module.
There is no duplicate definition. Use the nine unchanged base 006
modules in vendor/base for UTF-8, conversion, JSON, radix, SHA-256
and base64. The private stage adds imports in front of the unchanged
chunks policy module. The combined web build resolves that import
against chunks. The sanitize sibling provides script escaping. The final integration
merge supplied routing's web_routing_select. It replaced the local
general selection pass. The compact selector still recognizes the
specific fixed boot and capture markers. All three dependency copies
are unchanged and excluded from the regions count.

The fixed-width operation, event and field tags are the subset used
from the plan wire format. eligibility.lsrk, literal.lsrk, graph.lsrk
and name_guards.lsrk consume those decoded rows. Directory and graph
examples informed the layout. The local helpers are byte append,
unique nonoverlapping match, span bounds, decimal insert and escaped
JSON quoting in bytes.lsrk, ordered slot selection and compacting in
loader.lsrk, formatting in scalar.lsrk and stable edit insertion in
continuation.lsrk. No external crate is called from production K.
Records with local invariants stay private. No caller loan survives
a return. Arena scratch is released at call exit. Import map digests
cover only the inner script, and insertion offsets are published only
after a complete installation. Capacity failures require a fresh retry.

The remaining joint boundary is substantial. K cannot yet run a full
projection or commit a set of files. The Rust plan, VM and active
owners provide settled views, control, transitive operations and timer
gate facts. Pages and routing must provide the view and activation
descriptors and route helpers. Full ECMAScript closure, the Oxc check on omitted
references, lowering, publication, census accounting, asset lifetime
and the outer fallback transaction remain in the Rust build. See
[the interface request](NOTES.md). Owners outside this group must
coordinate those boundaries before an end-to-end replacement.

## Evidence and limitations

The 104 substitution rows include the original authored marker text,
missing and repeated slots and seeded order permutations. The private
harness appends a test to a scratch copy of the original module. It
records 565 observations, including three plan summaries and three
guard-cache snapshots. Two snapshots have regions to replay directly.
The adapter compares all three, including capture and own-selection
results. Two scalar rows compare the writer suffix from the lowered
fixture expressions. The [evidence](evidence.json) records the independent K
checks, Lean accounting and generated comparisons. A residual site
retains a runtime check. This is not a proof of the entire application.

An additional seeded native program compares one million inputs each
for loader substitution, ordered template alternatives, template
offsets, SRI and overlap. The alternatives include nested choices and
malformed endings. A Rust panic on a malformed choice maps to the
K refusal class -3. The panic itself is private. Numeric JSON cells
cannot carry NaN or infinity, so there is no NaN equality oracle. Its Rust
functions are extracted unchanged except for visibility. It does not
certify a million plans or a million browser sessions. Full client
behavior needs the browser. The ignored typed navigation test published
its inputs and failed at launch, and the loading fixture passed. The
52-case run recorded 208 successful default/full builds across both
modes, 16 stock builds and 31 accepted route fixtures out of 32. The
remaining fixture, visit-resource.contract, produced a credential-field
diagnostic. This is recorded without classifying its expectedness.

[Two route predicates](paths.json) each have a further million generated
comparisons. The harness slices out the pinned Rust path predicate
and parameter scan, supplying the borrowed strings and notfound flag.
It adds one test-only K export that calls the private pattern scan.
The corpus includes long segments, reserved paths, digits in initial
and later positions, control characters, repeated slashes and Unicode.
The raw single-byte checks include invalid UTF-8 only at the K byte
boundary. Rust str cannot represent those inputs.

The isolated build uses the unchanged sanitize snapshot from
74a884c05. The later integration merge changes a token comparison
outside web_escape_inline_script. The separate combined check used
the merged sibling and the extended frozen declarations. The six groups at merge 513a16a27
expose 66 region functions, 38 pages functions and 53 routing functions.
Both targets recorded 3,646 approvals and 1,735 residual checks on
91ed8193. The embed smoke test made 189 calls. The isolated production
build moved from 2,150 approvals and 1,005 residual checks on 9d7587d8
to 2,151 and 1,004 on 91ed8193. Its wasm size stayed at 294,852 bytes.

The initial kmutate pass used seed 41 and two sites per mutable source.
The JS constant file had no candidate operators. Nine surviving sites
in the wider pass led to focused tests for continuation tails, semicolon
copy, paths, projection boundaries, access, press shapes, direct guards
and href insertion. Earlier cold module capacity and activation length
mutants led to two additional tests. One loader mask inversion made no
progress and was stopped. The implementation now refuses a zero-width
marker. The deterministic suite repeats the inversion and requires an
actual test failure. A timeout, compiler error or exhausted fuel cannot
count as a witness. The sample does not cover every possible mutation.

The new loader pass sampled twelve changes each in bytes, loader and
loader_values. The script constants offered no operators. The first
byte sample motivated explicit checks for allocation budget, failed
push and negative quote length. After factoring those decisions the
next sample exposed a missing decimal buffer refusal. The compact
whitespace and partial value-cell changes have focused witnesses too.
The 36-site sample on update 5 was repeated after those fixes.
The byte helpers refused ten changes, the loader refused twelve and
the row writer refused eleven. None timed out. All four unchanged
copies passed. The templates offered no operators. The command
returned 1 because three changes survived. Their [equivalence
arguments](mutation-survivors.tsv) cover the sign bit, the lower
bound on a quoted string and the zero-length selection. The raw
[sample](oracle/mutation) retains those results. It does not establish
exhaustive boundary coverage.

## Paired timing and memory

The primary microbenchmark is loader-five in [oracle/bench.rs](oracle/bench.rs).
One batch contains 10,000 calls. Both paths construct and return an
owned UTF-8 string from the same five-slot input. Verify equality before
measuring. Drop the first pair, alternate which path goes first, repeat
Rust as a noise control and retain every measured pair in
[baseline.csv](baseline.csv). The rerun used the expanded production library
on update 5. The previous update 4 median paired ratio was 1.611.
Rust uses the shipping loader body compiled with rustc -O. K uses the
release static library with a caller-owned zeroed vector and checked
UTF-8 conversion. The latter adds initialization, ABI and validation
work. The comparison measures that boundary together with the algorithm.

Across eleven pairs the median batch was 10.108 ms in Rust, 17.181 ms
in K and 10.110 ms for the Rust control. Median paired K/Rust was
1.676. The second and tenth ordered ratios were 1.573 and 1.794.
That interval has 98.8% nominal coverage for an independent continuous
median. Shared-machine contention and serial dependence weaken that
interpretation. K took longer in all eleven pairs. Output length was 293
bytes with retained capacity 377 for K and 512 for Rust. These capacities
exclude peak allocation, stack, code and allocator overhead. No
integrated timing or memory parity claim is available.

Profile repeated slot searches, validation and zero initialization
separately in the optimization pass. Test a single scan with counts for
every slot and compare error order before measuring it. Reusing an
already validated immutable span could avoid rescans if its lifetime
is tied to its owner. The current results do not isolate compiler cost.
No language change or sub-RFC is proposed. A clearer cutpoint location
and an example of lending an Arena of integers would help authoring.
Keep bounds, alias and UTF-8 checks intact.

## Earlier misses

On the intermediate 268-case replay, eight template comparisons failed.
Redirect selection was consuming the else branch of an embedded literal
choice. Preserving the literal block until the literal pass restored
268 of 268. The fixed boot scratch of 4,900 bytes applies only to the
known templates. General callers supply the input length for allocation.
An early test retained a slice loan across initialization of its backing
array (LSR1003). Initializing first made the loan valid. Stable insertion
can take quadratic time on reverse-ordered edits. Neither this case nor
the wider cost of the activation owner has been profiled.

## Earlier integration record

[Integration results](integration.json) separate the earlier broad runs
from the final adapter. The sanitizer group's stock logs at the same Rust pin
name all 43 web failures and 73 of the 74 session failures. The extra
reader A7 conformance failure passed with the short temporary directory. That is a comparison of test names only. For example,
the stock browser harness in that group stopped earlier than the one in
this lane. For the routes dependent this lane ran its own stock control
in the same workspace and observed the same five failed tests. All 562
private observations matched again after adopting the routing selector
and updating the digest and escaping dependencies. A fault injected in
the K marker lookup made the unchanged Rust hook test refuse the first
data slot. Restoring the original library restored the passing test.

The first broad Rust runs failed to link documentation tests. Passing
both the library search path and the regions_k extern to rustdoc fixed
the separate reruns. The full crate and session-dependent test results
remain failures. The figures in integration.json precede the expanded adapter.
See the later records for the two compiler reruns.

The adapter skip probe returned a default result before one K call at
a time. Of 42 referenced bindings, 23 changed an observed result and
two caused a caught Rust panic (direct guard and loader substitution).
Seventeen bindings were outside the private harvest, including the
literal and draft paths. See skip_probe in integration.json for their
names. They have no integration claim from that probe. The deterministic
K faults separately require an explicit failing test without fuel
exhaustion. No skipped binding that the probe reached retained identical
observations.


## Update 5 integration checks

[observed] The scope is the regions group of the experiment in
[LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md#how-the-work-is-organized).
The imported types use the [shared schema](../../../../llp/0040.001.000-native-record-imports.rfc.md#schema-only-revision).
The region API uses u32 byte spans and indices. A span too large to
marshal on the host, a deeply recursive host value or allocation
exhaustion could still fail differently from shipping Rust. The
differential supports the tested domain. It leaves those limits open.

[observed] The [update 4 record](integration-update4.json) contains
712 replay cases. The updated decimal capacity test brought update 5
to 713. Both broad runs started before the final supplemental probes.
The original skip test falls back from the private harvest to the
unchanged region tests. That path missed eighteen bindings on update 4.
The [expanded test](bypass.json) exercises all 61 referenced calls.
The stock and adapted builds compare ten additional results. These
include both published HTML documents and region metadata for a form,
route and alias decisions, two timer settlements and three stack variants.
The first expansion detected 60 skips. The form can consume a false
cover decision without changing any published byte. The final probe
copies the exact local cover statement from each build into its own
test and varies the joined, already covered and dynamic flags. This is
a local decision comparison. The reference branch uses the unchanged
Rust expression. The adapter branch calls the binding at runtime.

[observed] An early return before each binding changed 53 observations,
failed five tests and caused three caught panics. Returning zero for
a pending VM request would ask for node zero again, so this binding
returns the terminal -1 instead. Each negative control runs after a
passing control. A mutation that exits before visiting the chosen
binding cannot count as a detection.

[observed] The typed input generator in [values.rs](oracle/values.rs)
calls the unchanged stock loader in a nested test module and the
adapter in its parent. One million comparisons per function covered
rows, continuation declarations and the full loader. Inputs include nested maps,
arrays, integers, finite binary64, control bytes, script delimiters,
long strings, depth 160, all loader flag combinations, embedded marker
text and optional press rows. This adds three million comparisons to the
seven million in the broader run. These checks measure equality of
emitted bytes on native code. They do not test arbitrary VM graphs.


[observed] Both compiler runs on the expanded adapter produced the
same 43 failed web names and the same 74 failed session names. The
session library ran into a macOS socket length limit. A path that
fits when a temporary directory is allocated may be too long after
the session appends its PID and timestamp. The [retry](session.json)
passed a 54-byte scratch path to Cargo for the dependent. This removed
the socket length messages and restored the reader A7 relaunch test.
The other 73 names all occur in the stock log. Browser launch still
requires a dependency absent from the reference checkout. Shortening
a socket path does not address that. No missing test was treated as
a pass.
