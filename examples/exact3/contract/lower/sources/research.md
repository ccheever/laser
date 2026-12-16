# Source lowering experiment

## Pointer slice

Workload and rule are fixed in the README. Each batch checks 250,000
pointers through Rust str or K byte slices. The K ABI validates UTF-8
again. Neither pointer loop allocates. The process peak includes both
implementations and the harness. Shared-machine noise and different
boundary work preclude a performance conclusion. Keep shipping Rust.

The slice uses explicit indices as in directory and layout_graph.
Lean leaves the lookahead bound checked dynamically. Mutation of the
escape alphabet exercises the otherwise valid path.

[Raw pairs](oracle/bench.txt) show K slower on this small workload,
with 1,536 KiB joint process peak RSS. The original build failed with
`error[E0463]: can't find crate for contract_lower` using only release/deps.
The harness now takes artifact paths from Cargo's JSON output.
The first evidence writer read a nonexistent laser-pin. It now reads
the pin from the build environment and hashes the executable.

## Root names

base 004 table uses byte comparison on collisions. The caller lends a
zeroable table and dense index list. The Rust adapter projects that list
back to the required HashMap type. 22 oracle cases include every split
of duplicate, empty and Unicode names. The group vendors Ct shared and URL
from contract/types and base 004 table unchanged. Foundation provides the
other base imports. Use one copy of each on assembly.

## Request text

The first 137 vectors include every inline fetch test input. The private
Rust helpers are compiled verbatim. Public calls link contract-lower.
The K template scan validates the entire line before emitting its first
secret. Statement projection retains lexical order and span identity.
A preliminary kmutate invocation could not run the bash source builtin
under sh (exit 127). The standalone runner uses the inherited environment and Python.

## Pages, signatures and schedules

The Rust driver links exact-plan and contract-types, uses the pinned
pages and timers modules unchanged and supplies literal expression
completions. A load_item instruction supplies a failing query key.
The K request dispatcher stops on the original scope or query-key
failure and retains the full cap. The timer vectors compare name lookup,
all schedule fields, gate selection, defaults, offending option and exact
error bytes, including infinity and NaN. The base 007 number renderer
supplies milliseconds. Sequence vectors compare all eight code requests
and the ended action. The signature stack visits ordered record fields
and handles a shape referring to itself. Borrowed payloads require a
live Ct generation until the builder copies them.

The first adapter build failed with `error: missing documentation for a
function` for header_secrets and send_using. After documenting those
functions the default contract-lower suite passed 205 tests. These tests
exercise source loading and the name map. They provide no timing claim
or guarantee that every surface and timer branch was reached.

## Tool reach

Forty additional cases link the pinned tools module with a real PlanBuilder.
They exercise skipped, pure, impure and unknown commands, recursion, direct
before indirect order, mutation continuations, conditions, child tools and
duplicate names. K uses three words per action for seen state and the
suspended caller. The syntax projection flattens nested bodies in source
order. First run of the fixture failed with E0451 on private surfaces.
Constructing ComponentTypes through Default then setting derives works.

## Request construction

Request rows borrow UTF-8 ranges and keep the first secret. Template
failure precedes a header newline. The ordered error stream can carry
both a fragment failure and an invalid origin. Local Plan projections
implement field pointers and form query decoding including malformed
UTF-8 replacement. Neither API was in the available Plan snapshot.
The first replay of the extended corpus failed test_cl_sources_230 on
all arms. The wrong unmatched-brace message was selected for a closing
brace. The Rust vector identified the differing bytes. The first page
fault campaign found a surviving invalid-stage/short-buffer guard, so
the K tests now exercise both conditions. No oracle answer was changed.

## Modules and declarations

The borrowed module index is sorted by UTF-8 bytes. The first matching
module stays distinct from the signature that won insertion. Direct uses
are frozen before declaration expansion. The admission vectors compile
the original selection block with a supplied set of view extensions.
The JSON vectors use the original effect marker on a real Plan. The
group copies base 007 pull and json unchanged. Owner and scheme lookup
uses the key tape and effect rewriting uses the canonical JSON writer.
This avoids retaining a parsed Rust value across the call. Insertion
moves a suffix of the output and conflict detection compares pairs.
Both have quadratic worst cases in the number of declarations. This
workload has no claim of matching BTreeMap performance.

The first sample of module faults accepted three changes. A seed
duplicate and an unused package with a matching scheme were missing.
The third change compared equality after already returning on equality.
The previous redundant equality check was removed. The seed
and unused-package probe covers the current branches. The declaration probes also cover 127 as a control code
and the enum to string exception at the unification boundary.

## Resource arguments

The resource pass produces operation pairs, including a terminal
refusal after any preceding publication. This preserves the order of
fallible expression compilation. K uses one seen word per expression
and three words per live launch frame. Restarting with more frame
space clears seen. The cross-language projection represents bindings as
enclosing nodes and links derive and function references after indexing.
A helper call checks its depth before checking the arguments and walks
its body after them. The generator exercises GraphQL quoted and block
strings. The launch_set token scan is local because the Plan snapshot
does not publish it. The reference walk and keep_identity are compiled
directly from the pin. The projection is eager and serializes unused
derives and helper bodies too. It increases allocation and can exhaust
the Rust call stack on unusually deep syntax before K gets control.
No timing claim covers this adapter.

## Integrated observations

The Rust projection code is large relative to these small modules.
It crosses a slice ABI into K and translates the returned indices,
request tags and spans to the actual checked tree and builder. It is
test scaffolding. Most state in an integrated run still belongs to the
rest of contract-lower. A port of the whole job would share its checked
generation and builder instead of packing them for each call.

Native record imports suffice for scalar functions in isolation. Here
the foundation, Plan types, contract-types and base code exchange
records internally. The build uses PLAN's one-source order and the
lead's frozen declarations once. A duplicate PLAN_STATIC_PAGES in the
aggregate arose from two paths for the same Plan file. The two groups
now list the identical vendor path. At the earlier 1a87b8946 integration the merged
source verified 7,914 of 13,844 sites. The remainder stay checked.
This check is independent of the standalone evidence.

An early Wasm build failed with
`error: wasm32 Lean certify gate failed (2058/4137 sites Lean-certified)`.
Separating success from error replay left
`wasm.cl_sources_packet (function 268) ... Lean cutpoint check failed`
and a similar failure for the header loop. Extracting the page and
header loops and the keep comparison and unrolling the two lengths
gave the same 81 outcomes on Wasm. See BLOCKERS.md for the reduced
shapes. The build still checks every generated vector.

The initial benchmark is preserved in [baseline.txt](oracle/baseline.txt).
The repeat checks 250,000 pointers per sample.
Median Rust and K times were 1,385,690 and 20,593,573 ns across nine
alternating pairs. All pairs accepted 150,000. K repeated UTF-8
validation at the ABI. The repeat used child rusage from a fresh Python
launcher and recorded 10,752 KiB peak, including inherited pages. The
initial 1,536 KiB was measured with time. These process totals cannot
isolate the two implementations' allocation costs. There is substantial
timing variation and no evidence for replacing shipping Rust.

## Generated inputs and mutation evidence

The native generator uses seed 0xc0ffee11620001. Each iteration
composes a pointer, request template, URL, GraphQL document and
substitute. The Rust private functions are copied verbatim at test
time. Header and request comparisons check the names, codes, ranges,
spans and error text. JSON comparisons cover owner and scheme
extraction and the effect edit against serde_json. The native run
uses 1,000,000 iterations. It also checks all 256 one-byte pointer
tails and native context lengths on both sides of 65,535.
Rust strings preclude malformed UTF-8. Invalid byte inputs exercise
the separate admission status at the K boundary. The generator is
bounded and biased toward delimiters. It leaves large JSON numbers,
the full language of URLs and arbitrary graphs as weak evidence.

The private stage and signature probes compare scratch capacity,
first failures and traversal order. Twenty individual changes in
oracle/seeds.tsv must fail a test on every normal run. The
kmutate campaign runs 40 seeded changes per file. A fresh copy of the
unchanged program must pass before any score is recorded. The driver
uses the checkout's checked Pilot interpreter and prunes unrelated
cases for each file. The full CLI run keeps every case. The first
expanded campaign reported 49 survivors. They included shape limits,
the 127-token pointer bound, a fragment following a query, header
operand ranges, a short action stack and empty signatures.
The current campaign rejects 475 changes. The five remaining changes
are explained individually in [mutation-survivors.tsv](mutation-survivors.tsv).
The earlier launch campaign on the old vendor layout stopped with
`FileNotFoundError` on vendor/plan/semantics/sources.lsrk and produced
no score. The final path is vendor/plan/sources.lsrk.

The earlier early-return experiment counted missing traces even when
the test passed. Both audits reproduced that false positive. A trace
now identifies a test binary to run. The driver requires a successful
positive run and a failed negative run with the bypass marker and an
actual failing test name for each host entry. The supplemental probes
run through the same crate. They also import its private root_names
module to inspect duplicate positions and state precedence directly.
The baseline imports the unchanged Rust module.

The first sequence probe failed with `type-sequence-play` because
`play([])` lacked a tempo. The corrected probe supplies `bpm=120`.
An intentionally incomplete checked page type first caused
`lower-not-a-record` in an unrelated derive. The narrower fixture
keeps the paged resource and uses a constant view so the original
and replacement reach `lower-pages-type`. A Rust baseline compiled
with `rustc --test` failed with `requires panic strategy abort` on
the release dependencies. The release driver now calls the same
supplemental functions directly with `-Cpanic=abort`. The two
default suites continue to run under their original Cargo harness.

## Refusals and limits

The adapter checks counts before narrowing, reserves the missing
ordinal and checks the end of the packed byte buffer before extending
it. Native probes exercise the last usable ordinal, the reserved value
and one beyond. Rust and K check resource context at 65,534 through
65,537. K also checks an identity at the argument count and past it.
Missing timer actions and sequence completions return CL_NONE before
the adapter restores the Rust panic. For an untyped parameter K returns
the first missing ordinal. Earlier type resolution errors still win.
The request vectors cover all 38 reason codes. The native driver
records ordered combinations, and three-arm replay checks their exact
messages, IDs and spans. Additional cases include lengths 64 and 65
for secrets, 256 and 257 for query names, 127 and 128 pointer tokens,
page caps 0, 1, 1,000 and 1,001, and method versus cap precedence.

## Supplemental limits

In the temporary integration copy I also ran
`cargo test --offline --locked -p contract-lower --test operand_limits -- --ignored`
with `RUST_TEST_THREADS=1` and the same library flags as the default
suite. All three full-width probes passed in 200.76 seconds. They
cover the 65,537-field collection, the large set and the ordinary
field read. These are supplementary to the default Cargo counts.

To reproduce supplementary tests after the main check, use the
integration copy with the generated library in its parent. Set
`work` to the physical path of `$CARGO_TARGET_DIR/sources-check`,
`RUSTFLAGS` to `-L dependency=$work --extern cl_ffi=$work/libcl_ffi.rlib`
and `RUSTDOCFLAGS` to that same string. Run Cargo in
`$work/integration`. The bridge only changes the copy. A fresh
check replaces it.

## Supplemental history

Before this audit the two original suites passed 208 and 179 cases
including separate runs of their normally ignored tests. The default
commands still leave three lower tests and two dependent tests ignored.
The ignored origin model tests passed in 65.79 seconds with
`ORIGIN_MODEL_SEED=1162 RUST_TEST_THREADS=1 cargo test --offline --locked -p exact-engine-origin --test origin_model -- --ignored`.
The first replayed one session and the second exercised 200 seeds and
validated the case floors. See REPORT.md for the current audit run.

## Archive reruns

The first archived audit used 741 vectors. The final rerun included
30 additional request cases. Both runs compared manifests of 30,221
files, including their SHA-256 digests and nanosecond modification
times. Neither changed its archive. The native K source hash matched
across runs. The extra request cases changed the two affected focused
suites, so I repeated both campaigns. Both rejected 40 of 40 changes.
That 771-vector run predates both independent reviews.

I also copied the two ignored-test binaries from the first archive
with its integration tree and ran them with --ignored and one test
thread. The two origin cases passed in 57.40 seconds with seed 1162.
The three full-width operand cases passed in 160.53 seconds. This
brings the respective totals to 179 origin and 208 lower tests when
including those separate invocations. The two archived runs used
identical adapter and production sources.

## Independent review on 91ed8193

The old join paired 006 radix with JSON readers that allowed a leading
plus in a Unicode escape. The seven new malformed substitutions failed
the saved join in batches 190 and 200. Snapshot 006 uses strict hexadecimal
digits and merge-sorts the key tape. The native driver checks both projection
and canonical rewriting with 1,000 through 16,000 keys in both orders,
nesting depths 125 through 131, large integers, malformed exponents,
duplicate keys and long strings. The adapter now starts with an output
buffer equal to the input length and retries a short write. The compiled
effect probe uses 500 expanding numbers and compares the complete Plan
string. The input, temporary JSON and final output must fit the u32 ABI.

The paging differential also enumerates 65,536 encoded byte pairs. The
first driver build reported `error[E0616]: field paging of struct Fetch is private`.
The standalone reference exposes that field to the harness. All Rust
function bodies are unchanged. The comparison includes cursor, query
name and page limit as well as ordered refusal text and spans.

The first new kmutate run exited with
`ValueError: Unresolved mutation ('module_sources.lsrk', '125', 'or', 'and') (SURVIVED)`.
Together with lines 133 and 174 this exposed missing checks for one bad
range table, a nonzero served argument count and empty versus absent
schemes. All three are now rejected. The supplemental adapter trial also
reported `cl_sources_substitute bypass did not fail a test: 0`. Two packages
with an explicit empty scheme and an invalid substitute now expose the
wrong collision in that trial. Two further scratch controls called K on
real or empty inputs and replaced the answers with Rust HashMaps. Each
failed the new gate with `cl_root_names_first bypass did not fail a test: 0`.

The [latest paired samples](oracle/bench.txt) measure the pointer
workload on the new pin. See REPORT.md for the medians and the current
test counts. These wall times are sensitive to other jobs on this host.

The first 006 archive passed 101 three-arm tests, all 16 deliberate
CLI faults and 34 negative adapter controls. Wasm refused the four-case
test loop with a Lean cutpoint error. The [reproducer](BLOCKERS.md)
and exact diagnostic are preserved. I unrolled that loop and reran
the Wasm export build and Node checks. All 101 tests passed.

The final rerun used a fresh archive of 9db634396. All 49,094 files
retained their contents, sizes and modification times. The independent
K-only build, default suites, generated comparison, CLI faults, Wasm
exports and freshly executed kmutate sample all passed in that archive.
I verified each failed test name in evidence.json against its corresponding
negative-control log. REPORT.md gives the per-rung inventory and counts.

## Third audit on compiler 3214567e

I reproduced A2, A5, A6 and R3 on the previous 802 vectors. The focused
Pilot suites passed all 20 module tests and all 26 request tests with
the relevant mutations in place. Rust selection now supplies 11 more
module vectors. A lone module isolates the view, served arity and schema
guards. Rust parses both served collections and supplies the argument
counts. As in the other selection vectors, the caller supplies the set
of extensions already reached by the view. Rust check supplies 12 more
request vectors, including exact diagnostic text and offending line.
The first 802 vectors are byte-identical to the previous run.

All four changed programs now fail Pilot. The three module mutations
return a spurious row and the header mutation rejects a valid token.
I also linked the native comparison against the R3 library twice. It
failed at the fixed X-Build-9 packet. When I restored only the old
vectors in scratch, it failed separately at the generated request
comparison with one issue where Rust returned zero. The random header
choices include digits 0, 8 and 9 and the adjacent slash and colon.
Module selection uses fixed vectors, outside the eight generated entries.

The snapshot check found identical bytes for all nine base inputs
in 006 and 007. The current join uses 007. The new vectors change the
focused tests for module_sources, request and request_messages. Both
request files replay operation 6. The check strips only final newlines
left by empty test batches when hashing each focused program. It keeps
the previous compiler pin for each unchanged implementation and replay.

The 3214567e compiler is Update 7. The test driver invokes one file
per command and checks exit status. It requires the complete three-arm
summary for the positive case and a named failed test for each deliberate
fault. The 103 positive tests also match the number of Wasm exports.
Lean approvals rose from 1,788 to 1,791 of 2,958 sites. The clean
archive had 60,626 files before and after both checks. The new
per-file hashes match the final focused programs, so an unchanged run
can validate all twelve samples without invoking kmutate again.
The three fresh samples reproduced all prior outcomes, including the
two equivalent edits to the compiled effect guards. The full command
and [compiler pins](oracle/kmutate-inputs.json) are recorded with
the [evidence](evidence.json).
