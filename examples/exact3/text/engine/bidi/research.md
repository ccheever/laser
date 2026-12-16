# Directional analysis

These notes describe successive experiments. The current results are in
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) and [REPORT.md](REPORT.md).

The first replay moved the visual cursor initializer into K.
The private visual recorder captured 144 Rust traces, including seeks,
hyphen levels and exact step counts. The three native/Pilot arms and
Wasm passed 47 tests over 3,524 records. The cursor threshold mutation
failed as expected. The stock and staged engine passed 81 tests each
with seven ignored, and balance passed three. This checkpoint retained
Rust paragraph construction and flow orchestration.

A native TeDirectionOwner now builds the paragraph. The same functions
ran on 1,267 additional Rust vectors, including all 968 paragraph modes
in the two checked-in Unicode bidi fixtures. The tests compare the number
of yields, residual charge, original and resolved types, levels, checkpoint
bytes and values and compaction. All 88 replay tests passed on three arms
and Wasm. The staged stock suites still passed 81 and 3. The local report
printer looked for a nested tests key in the raw suite result and raised
KeyError after the suites passed. The check now assembles the same runtime
audit and result structure as the lead.

The private job borrows only immutable text for each call. Arena indices
hold PDI links, level runs, sequence rows and output. Dropping the generated
session cancels a pending job. In the Rust mirror a final conversion pass
copies the rows into the public Vec fields. That pass does uncharged work
proportional to the result. The K job preserves the original charge counts.

The CSS session keeps its token, source, language and break tables across
polls. The two projections use the lead’s FlowSlot, column, checkpoint,
break and projected byte helpers, and the flow group’s wrapping predicate.
No additional table or libm port was needed. A Rust Flow mirror supplies
graphemes and the borrowed string for Shaper. The adapter retains returned
provider and version strings. The group uses stock core and flow dependencies
where the parent installs their K replacements.

On 189 tailoring vectors the native, checked and Pilot builds agreed on
both snapshots of every emitted break, order and scheduled work. Another
644 vectors compare projected offsets, hanging positions, left-out cell
reads and restoration under place policies. The 81 engine and three balance
tests passed with both owners installed. A visual mutant that treated an
absent level as present survived. Adding an explicit RTL embedding followed
by a space and a removed soft hyphen exposed the lost trailing reset.
All five sampled visual mutants then failed.

The first nine-pair measurement at 80f35d670f took a median 16.20 ms in
Rust and 33.54 ms through K including ABI conversion, with maximum process
RSS of 2,555,904 and 2,637,824 bytes. This measures whole processes on
a shared machine. It cannot isolate allocator effects or show parity.

The visual job now holds its two arenas until completion. The Rust mirror
allocates typed vectors after K publishes a result. The owner probes
cancelled 16 paragraphs and 16 CSS jobs while pending, checked refusal
before publication, destroyed the slots and checked fresh sessions.
All ten implementation files have five sampled kmutate edits each in
mutation-sample.tsv. The CSS read guard needed a short destination and an
index at the length. Owner survivors exposed missing checks on repeated
visual initialization, restore before admission and the projection branch
at finalization. A fourth change bypassed the exact lookup and still passed
for sealed Flow projections because the fallback finds the same lower bound.
A direct text input has no projected flow length. Querying byte zero on
that input distinguishes the exact lookup. The expanded checks refused
each of these edits. The sweep is a sample and does not establish
exhaustive branch coverage.

## Before the shared-interface audit (684b3df7fc)

The eight vector sets total 5,640 records. Fresh recordings agreed byte
for byte with the committed data. All 117 tests per arm passed with
optimization, sanitizers and forced checks, Pilot, and a separate Wasm
replay. The driver rejected 52 targeted changes. The group Lean counts
were 791 approved and 487 residual per target. The separate native owner
builds had 820 and 491 for direction, 840 and 491 for CSS. These builds
share code, so their site counts overlap.

The native audit observed 37 distinct returns after generated binding
status checks. The former missing-return list was set
subtraction and supplied no experimental evidence. It has been removed. Behavioral differences are checked by
the stock tests and vector replay. The native probes compared 1,427
directional results and 189 CSS results. A supplemental scratch test
also invoked the public css_breaks adapter with empty, Latin, Thai,
mixed Latin and Thai, Han and Lao input, each with empty or character
boundary replies. All 12 break lists and Shaper call counts matched stock.

A separate parent join of all nine groups built both targets with
1,595 Lean approvals and 998 residual checks each. The parent stage
linked its native helpers and both group owners. Stock and staged runs
each passed 81 engine, 3 balance and 12 typeset tests. The parent join
and direct CSS probe are supplementary observations outside the group
check. The group check also ran the two streaming tests and walk
benchmark in release. Four larger Unicode tests need external files.
The bundled Unicode subset is included. Scripts harvest representative
cases plus boundary and generated inputs. Whole-engine interactions also
run through the original tests. No claim of exhaustive input coverage
or independent review is made.

The nine pairs in bench.json at that revision have median elapsed times of 29.16 ms
for Rust, 129.17 ms for K through the adapter and 39.33 ms for the repeat
Rust control. The median of the paired K/Rust ratios is 3.70. Maximum
process RSS was 2,572,288 bytes for Rust and 2,703,360 bytes for K.
Both the control variation and the change since the earlier run make
the size of the regression uncertain. K was slower in every pair at that revision.
Inputs, checksums and charges agree. The benchmark times the work inside
each process including ABI copies. It does not attribute the cost to
individual operations. No platform floating point or additional external
crate implementation was required here.

See [BLOCKERS.md](BLOCKERS.md) for the borrow failure, generated ABI
limit and harness corrections. The native bridge makes additional
uncharged passes to register inputs and reconstruct typed results.
A direct consumer of the K arenas could avoid those copies.

## Direction owner audit

Shared level rows, status stack, linked isolates and pending work already
belonged to K. The visual policy flags now live in the session alone.
The reader sends one setting per call. An absent input row now causes a
K refusal where indexing the Rust level array panics. The owner defers
the invalid base assertion until the pure LTR paths have declined, as
stock does, and distinguishes a supplied byte 255 from no requested base.
The native check compares panic outcomes as well as successful results.
The visual loan mutant survived with a dummy valid input during steps
that needed no input. Supplying the adapter's actual absent row sentinel
made it fail. All 15 edits across owner, paragraph and visual then failed.

The additional comparison build places the unmodified stock modules next
to the staged ones only after the integration suites. One million seeded
inputs per text API agreed on full paragraphs, resumes, both line methods,
tailoring, segmentation calls and CSS breaks. One million malformed inputs
were refused at the three byte entry points. A separate control build
rejected 40 skipped calls, 40 substituted refusal results and 11 wrong
successful returns. The early version of that build picked up the ordinary
owner libraries and failed with E0463. It now passes its own crate search
directory to the scratch build script. A standalone build with RUST_TREE
unset verified both targets and built both owners.

## CSS owner audit

The input now populates the shared columns with actual source bounds and
style IDs. K exports projected UTF-8 from its visible cells. Rust lends
that string to the grapheme and Shaper interfaces. K retains segment ends,
charges each restored boundary across suspension and publishes offsets.
Only the external provider and version strings and ABI lengths cross back
through the host. A wrapped provider offset is signalled to Rust so its
native overflow-check setting governs the panic.

The 117 replay tests and the 81 engine tests passed. One million generated
flows matched on break rows, both snapshots, segmented boundaries, service
call counts and residual charge. The negative build caught 42 skips, 42
substituted refusals and 11 corrupted answers. The first K owner build
reported 'duplicate method or parameter hides owner state' for dst.
Naming the byte and offset loans separately kept the break arena private.
Two CSS owner mutants admitted calls outside the legal word and poll
phases. A third treated a failed byte lookup as an exact match. Tests now
cover premature and late calls, interior UTF-8 bytes and a byte past u32.
Each of the ten sampled faults in these two files was then rejected.

## Sequence and joint build audit

Sequence collection reads TeLevelRow directly, follows the mate in
TeIsolateLink and borrows TeSchedule across resumptions. Scatter applies
the implicit increment to the row's explicit level and publishes through
te_level_resolve. The owner retains the active and sequence arenas. No
sequence work is in the Rust adapter.

The final five sampled edits in each of sequence and paragraph failed.
Of the ten implementation files, six changed in this audit. Those six
have fresh samples. The four retained samples use the same compiler pin
and their original vectors and tests. The previous sample listed
the revisions, source and test hashes and vendor trees. These are sampled
faults. The targeted mutations run independently in every full check.

The nine-group join in GROUPS.tsv order built both targets, with 1,473
symbols, 1,663 approved sites and 1,066 residual checks on each. The
joined K SHA-256 is
`71bdc316ac477dcfb7e9293f4d423710bb79cd6046bfa4a3b4232045c008a52f`.
The parent native stage passed 81 engine, 3 balance and 12 typeset tests
on both stock and staged trees. The separate inventory assertion requires
a change from the lead to accept physical line counts. See NOTES.md.

## Updated baseline

The final direction and CSS owners have 845 approved and 505 residual
sites, and 886 approved and 505 residual sites, respectively. Each
owner build includes the same private supporting functions. Their
counts overlap. The standalone K build with RUST_TREE unset succeeded
for both targets and native owners. All three vendored base files match
published snapshot 007.

The nine new paired observations in bench.json use the same 256
paragraph workload. The maximum process RSS for the primary Rust and K
runs was 2,572,288 and 2,670,592 bytes. Their median elapsed times were
47.21 ms and 147.61 ms. The second Rust control had median 54.04 ms.
The nine K/Rust ratios ranged from 1.05 to 6.84 with median 2.36.
All processes produced the same checksum. K was slower on this workload.
These samples do not separate K computation from copying through the ABI.

## Clean checkout evidence

The full group check ran from a git archive of text/engine and the
published base snapshot at 9adc2088e0, with fresh build and compiler
caches on macOS arm64. The archive retained all 63 original group files
and the committed evidence stayed byte-identical. The refreshed evidence
came from scratch. Linux remains untested here. The portable targets
each had 811 approved and 499 residual sites. Both native owners
compiled, and the integrated runs reached all 39 required returns.

Each of the seven generated entry comparisons passed 1,000,000 inputs.
The UTF-8 admission checks rejected 1,000,000 malformed inputs per byte
entry point. The additional fault build compiled the actual staged
adapter against bindings that can skip one call or replace one return.
All 42 skips and 42 substituted refusals failed the selected caller's
test. The 11 additional value changes also failed. The refusal campaign
checks consumption of Result. Only the successful value campaign tests
silent corruption directly. Neither campaign establishes exhaustive
coverage. See REPORT.md and evidence.json for suite totals.
