# Contract lowering port notes

## Identity and operand limits

The initial check replayed 101 Rust vectors as ten tests on all three
arms. Seven seeded changes failed their output tests. The three wasm
calls cover identity, the last local and refusal. Native compilation
imports ClOperand from the frozen declarations. The portable build joins
the same files because --target=wasm32 needs one module. No dependency
function has been reimplemented here. Vendor includes the K sources at
c1d03708 and base snapshot 002, with licenses where supplied.

The [12 raw pairs](oracle/bench.csv) measure one million calls via opaque
function pointers on each side, alternating first caller. Both sides
can fold the hash. K includes its checked ABI. On this shared x86-64
host K took 2.41–2.68 ms and Rust 1.34–1.61 ms. Checksums matched every
time. Both bodies use scalar locals and static bytes with zero heap
allocation. GNU time reported 1,536 KiB peak RSS for the combined process.
This measures call overhead and gives no integrated throughput or memory
comparison. Keep shipping Rust.

The Rust toolchain varies by working directory. Running the harness
compiler in scratch first gave E0514 (rustc 1.93.1 reading 1.100.1
artifacts). The driver runs rustc in the supplied Rust workspace now.

## Warning and error vectors

The diagnostic pass uses a borrowed text pool and nine-word descriptors.
K owns admission, output cursors, duplicate detection and all order
decisions. Searching earlier selected rows costs quadratic work for an
uncapped all-distinct list. The ordinary limit is 20. The Rust ABI still
needs to project borrowed strings and occurrence handles. The templates
passed to operand by each caller stay with that caller.

The first replay failed five groups, including
`slice.eq_at(0, len=6) out of bounds (slice len=5)` and
`slice.eq_at(166, len=37) out of bounds (slice len=186)`.
An explicit remaining-length check corrected the search. An escaped
newline in a mutation selector then failed the single-hit assertion.
Correcting the selector gave 25/25 replay groups and 25 refused mutations.
The portable checks include base text 002. Identity timing remains the
baseline. No time comparison for formatting or large error lists yet.

## Style names

The K vocabulary is stored in declaration order. A 512-slot read-only
index resolves the name by probing and comparing bytes. K owns lookup,
full target records, press validation and token search. The table uses
the bit numbers of StyleId at the pin. The kernel/style lane is absent
at this revision, so the 17 named mask constants in style_table.lsrk
locally represent the positions needed for applicability and press
checks. There is no substitute kernel function. All table bytes are
checked against the linked crate. No Rust source is read during K
compilation. The ABI projection can decode the two constant arrays
into Rust const references.

Lookup vectors include all 292 declarations, their provenance, ordered
IDs, misses and seeded insertions. Token tests cover priority, whole-word
boundaries, suppression inside URL arguments, the following URL's space,
case folding and author-defined names. Numeric comparisons include signed
zero, a subnormal, infinities and NaN. The first provenance mutation
selected five strings and failed the single-hit guard with
`AssertionError: css CSS Filter Effects 1`. Including the name filter
in the selector targets one entry. All 39 seeded mutations then failed
the checks. No full lowering or platform claims follow from these rows.

## Dependency refresh

At 4c2a6677 all eleven direct dependencies have at least some K source.
The snapshot includes the new contract/analyze, contract/types, kernel/style,
host/svg-file and forma files. The style snapshot has no public StyleId
mask constants. Keep the table's pinned mask bytes, cross-checked through
the Rust enum, until that interface lands. No transitive dependency is
joined twice. Separate plan subcrates have their own Cargo manifests and
are outside this snapshot.

## Integrated test path

The first scratch integration removed the four implementation bodies,
kept their original test suffixes and passed 205 default tests and the
three normally ignored operand_limits tests. The dependent
exact-engine-origin passed 177 default tests, including its doctest.
This is a dev dependency in engine/origin/Cargo.toml. The tests parse,
check and lower collection applications through contract-lower, including
the height and width rows in tests/support/mod.rs. No lowerer is linked
into a shipping origin engine.

The earlier exact-explore-engine run passed 20 library tests and failed
all six census tests. The stock reference reproduced all six via
`cargo test --offline --locked -p exact-explore-engine --test census`.
The failed assertions in four cases include a second or unexpected
`EnvViewport::resize_with_sample: missing step mapping or named exception`.
The remaining two report the parser error and the unmapped method directly.

```
a_durable_input_recorded_as_a_gap_is_refused
  census.rs:551:58 called Result::unwrap() on an Err value
  Error { message: "unexpected content, expected nothing", ... }
a_new_durable_input_requires_revisiting_the_gap
  census.rs:592:5 assertion left == right failed
a_synchronous_press_receiver_requires_revisiting_the_gap
  census.rs:468:5 assertion left == right failed
census_refuses_an_added_method_and_a_removed_mapping
  census.rs:505:5 assertion left == right failed
durable_gaps_match_the_engine_and_explorer_input_lists
  census.rs:569:5 assertion left == right failed
host_methods_have_exact_step_coverage
  census.rs:457:5 no-synchronous-press-receiver: EnvViewport::resize_with_sample: missing step mapping or named exception
test result: FAILED. 0 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out
```

An additional `cargo test --offline --locked -p contract-difftest` failed
in its library. The fixture packages are unavailable in this checkout.
No package was installed and the tests were left intact.

```
observe_tests::a_module_read_is_a_host_fact_and_its_source_a_module
  observe_tests.rs:351:10 [contract-use-package] package @fixture/location is declared in an enclosing package.json but not installed
observe_tests::a_polled_module_answer_that_moves_is_outside
  observe_tests.rs:470:10 [contract-use-package] package @fixture/motion is declared in an enclosing package.json but not installed
observe_tests::an_unanswered_module_read_is_no_fact
  observe_tests.rs:445:10 [contract-use-package] package @fixture/location is declared in an enclosing package.json but not installed
suggest::precision_tests::caltrain_suggestions_survive_without_existing_property_suppression
  suggest_tests.rs:211:25 not suggested without existing block: caltrain: chooseScheme writes only none
  suggest_tests.rs:222:43 called Result::unwrap() on an Err value: Any { .. }
test result: FAILED. 91 passed; 4 failed; 10 ignored; 0 measured; 0 filtered out
```

## Timing protocol for base 003

Rerun the identity workload. For the style path, warm the reference map
and both call paths, then alternate all 292 declarations with one miss
each, the name plus a hash sign. Run 1,024 passes per sample, 598,016
lookups per arm. Compare every target once before timing and include its
variant and all style IDs in each timed checksum. Use the same projection
from K constants as the adapter. Exclude the harness trace. Alternate the
first arm, keep all 12 pairs and repeat with Rust on both sides as a
noise control. Report the median paired ratio and full observed range,
combined process peak RSS and allocation scope. A range across one
does not establish a win. Neither workload can qualify a production
replacement by itself.

[Raw samples](oracle/bench003.csv) on the shared Linux host include
all 36 pairs and their matching checksums. The process peaked at
1,536 KiB RSS. A mutation run was active on this host during measurement.

| Workload | Median Rust ms | Median candidate ms | Median paired ratio | Observed ratio range |
|---|---:|---:|---:|---:|
| Identity, 1 million calls | 2.26 | 3.31 | 1.67 | 1.07–2.36 |
| Style lookup, 598,016 calls | 24.84 | 62.80 | 2.52 | 2.01–2.76 |
| Lookup, Rust control | 24.54 | 24.47 | 1.00 | 0.78–1.11 |

K was slower throughout both workloads. The style path includes UTF-8
validation and the generated checked ABI. Rust starts with a validated
string. Both sides return the same typed variants and slices. The Rust
map allocates once on first use, outside the samples. K queries an
immutable index without allocating. The driver owns the names on both
sides. Combined process RSS cannot isolate the map or static tables.
No claim about whole-plan cost follows. Keep shipping Rust.

## Base 003 and dependency results

Stock `cargo test --offline --locked -p contract-difftest --lib`
reproduced the four failures listed above with 91 passes and 10 ignored.
The other stock failure, the census, also has the same six failing names
as the adapter run. These experiments remain separate from the passing
consumer suite.

At a4758abd the lead refreshed all eleven direct dependencies and adopted
snapshot 003. Foundation uses base_fnv64, base_padded and base_append in
place of local loops. The cl_decimal and cl_put functions translate
the shared failure codes and cursor representation. The static style
index keeps its 32-bit hash and compares actual names on collision.
The shared mutable byte map would require a separate population step.
StyleId mask positions are still pinned in the K table. No local
replacement dependency functions remain in foundation.

The shared declarations load natively as a sibling for the operand
build. The remaining cross-file diagnostic calls and portable target
use one module. The portable import probe reported
`--target requires a standalone K or Beam source file`. A whitespace
audit of the vendor update reported `new blank line at EOF` in 11
contract/analyze files. Those copies are byte-identical to their source.

## Evidence boundary

The lead owns the shared schema, aggregate map and first group.
The partition audit checks the SHA-256 of the 143 shared declarations against
PLAN.md. It checks each Rust path and newline count, one owner per file,
and the order and readiness of dependencies. The source pin has 164
implementation files, 21 test files and a build script. Four modules
account for 799 lines. The other 160 implementation files account for
70,691 lines. The tests account for 5,147 and the build script for 312.
At a4758abd the other groups are awaiting their writers or predecessors.
The 13 ready groups cover 92 files. The 14 waiting groups cover 90.
A test of a mixed lowerer cannot certify the unimplemented stages.

The adapter converts unsigned operands used at this pin. A successful
conversion is checked again by the target type when reconstructing the
typed result. A failure invokes the supplied text closure with K's
maximum. The only standalone distinct_errors caller passes an owned
vector and an unlimited cap. The adapter materializes that argument.
K selects and caps both error lists by ordinal. This does not test lazy
production of a hypothetical external iterator. The K ABI uses u32
indices with 0xffffffff reserved. The vectors and integrated tests
cover representable loans, not multi-gigabyte text buffers.

The joined base 003 library passed all 95 tests on optimized native,
ASan/UBSan and Pilot. The Wasm replay exports those same 95 tests.
The harness checks each status and boolean and probes identity and two
local transitions separately. All 58 single-site source changes produced
failed test results. Lean approved 283 of 425 production sites with
142 checks left at runtime. The Wasm test module including scaffolding
has 1,453 approvals and 150 residual sites. This is a check of portable
claims. It is not a proof of equivalence or of the unported pipeline.

## Integrated result on base 003

[Evidence](evidence.json) records 387 passing tests. The default runs
passed 205 in contract-lower and 177 in exact-engine-origin. Separate
runs passed all three full-width operand_limits cases and both
origin_model cases. One model case used seed 1245. The other generated
200 sessions against the independent model. The trace recorded a
successful K style lookup in all four invocations. Each suite used the
same static library from the joined source. Comparing the scratch copy
with the pin found just the four replaced source modules in contract/lower
and zero changed files in engine/origin. The adapter verifies the inline
test suffixes verbatim. This establishes rung 3 for the four named source
files. The full crate remains open.

## Shared imports and combined build at e1c90be60

The 378c10b8 compiler accepts the full frozen record file. The native
consumer constructs 143 records using all 647 fields. Its 143 tests
passed on all arms. The same records cannot cross a native function
boundary as arguments or results. The portable target still requires a
single file. The first combined build joined 13 source files with 283
approved sites and 142 residual checks. The six old unchecked loop
clauses are in two unused route snapshots. No route body is needed by
foundation or tag lookup. The snapshots remain byte-identical to their
respective producers. No shared layout changed. The launcher can start
the original independent groups and expressions. The tags group has
seven direct consumers and is now the lead's second group.

The compiler has no version subcommand. The driver reads the deployed
compiler pin and records the executable hash before and after the check.
The environment's older K_PIN disagreed with the deployment file, so
the deployment file is authoritative on this machine.

## Foundation mutation follow-up

The wider kmutate sample found missing checks of private operand refusal
values, the even overflowing local count, an empty ID at the pool end,
a colour insertion at the start of a message, a JSON hint at the end
and a short final repair buffer. Additional Rust examples exercise
token boundaries with leading digits and letters and near-miss URL
prefixes. Private checks cover the case-folding endpoints. The capacity
guard now excludes the reserved all-ones cursor before writing, using
a predicate testable without a 4 GiB allocation. The two operand
survivors were both refused in the second 40-fault pass.
[Equivalent mutations](mutation-survivors.tsv) lists redundant length,
cursor and digit tests and a search that cannot start at zero.

## Tag group

The [tag study](tags/research.md) covers the literal tables, role and
spelling traversal, diagnostics and host-transform selection. All
implementations use the common prefix. The first differential slice
checked 2,349 vectors. Its integrated run against the native joined
library passed 205 default crate and 177 default dependent tests plus
all three operand cases and both model sessions. Both default suites
reached tag, attribute, valued, rows and role calls. Spelling needed a
separate adapter probe. The expanded group records the subsequent
validation and tree results separately. A source snapshot must stay
fixed across the positive and mutation runs. One early run re-read
a changing foundation length during mutation generation and produced
a truncated module. The driver now captures the prefix once.

## Joined library on base 004

The full tag library, the combined build and the adapter input have the
same source digest bc94c6db89239e404db15efb98bc98755e91c41898927c357a90bb7030b58f2e.
The tag driver passed 2,581 fixtures and 61 seeded mutations. Its own
coverage stops at rung 2. The root adapter adds rung 3 for all four
tag files. All 205 default crate tests and 177 default dependent tests
passed with tag, valued, role, row, validation, link and recipient calls
observed in both. The 3 ignored width tests and 2 ignored model tests
passed separately. One additional adapter probe reached spelling.
The original driver has 224 three-arm and portable tests. The private
spelling boundary case later increased both counts to 225 in separate
replays. Five unused Rust declarations in other modules generate
warnings because K now selects the literal descriptors.

## First styles projection

The partial files and new local state_attr projection are listed in
[styles](styles/research.md). The group reuses the tag stream and
shorthand descriptors. The first five partial rows passed 21 seeded
mutations. State admission then increased the suite to 2,216 Rust
fixtures with 145 three-arm and Wasm tests. The word baseline K/Rust
ratio is 1.60. Styles has no complete file. Its partial runtime adapter
is installed alongside the tag and foundation adapters for the next
combined check. The Rust job still owns expression emission, folding,
typed bindings and collection publication.

## Coordinator merge d45a2a5d3

Seven new group drivers landed. The initial joined build has 65 files
and 8,532 lines, proved with 2,417/4,260 sites and 1,843 residuals.
The release static library and generated ABI built. Dependency order is
in oracle/groups.py. Term uses the vendored plan reader and decoder,
assets the portable path rule and digest, sources the shared URL
projection and base table, locales the common number module. The
initial aggregate projection adds 20 claims from those groups, five
complete and fifteen partial, at their own evidence rungs. The
standalone assets driver excludes confined.lsrk and that file has no
coverage credit. The aggregate builds it. The sources and assets
host calls remain outside the end-to-end overlay.

The styles harness originally failed to locate crate::theme and the
first K verification rejected shift precedence. The corrected harness
replays the original helper with a root import and explicit parentheses.
The first scratch aggregation command imported an unrelated local
groups.py and failed to locate BRIEF.md. Running with the safe Python
search path loaded the crate driver and passed.

## Base 005 and syntax

The next joined build uses 70 files and 10,173 lines. Lean approved
2,524/4,404 sites with 1,880 residuals. The native release library
built with the same frozen types. The tag prefix scanner and style key
formatter use the producer's cs_state_of and cs_state_attr now.
Direct base imports are from 005. Nested vendor snapshots stay as their
producers supplied them and are omitted from this join. Group checks
run on a scratch copy to avoid writing another owner's evidence and
to prevent a passing run from recycling a stale evidence file.

## Joining the first seven group implementations

On the d45a2a5d3 merge, the independent locales, term, assets,
sources, params, sites and transforms drivers passed 20, 62, 80,
8, 33, 2 and 10 three-arm tests on the base 004 snapshot. The base
005 join includes the syntax state operations. Its 70 files built
with 2,524 of 4,404 sites approved. The overlay passed all 205 and
177 default cases, all three width cases, both session cases with seed
1245 and the spelling probe. The trace includes style field checks
and longhands in both default suites. This covers helpers only.
The root evidence keeps that library digest and those invocation
records under base005_helper_integration, separate from the earlier
full base 004 run and its own source digest.

The 74-file join extends the previous overlay with the num decimal
producer and the direct string path in shorthands::sides. Lean accepted
2,670 of 4,652 sites. Both default suites reached sides_literal. All
208 crate cases, 179 dependent cases and the supplemental spelling
probe passed. See literal_sides_integration for the recorded commands
and digest. The eight styles files remain partial.

## Joining 57ddbe47c

The asset, termination and parameter passes brought overlapping copies
of Plan and exact-num. Group paths in base.txt included Plan entries
also supplied by the lead. The assembler now normalizes those paths
and checks every repeated vendor entry against its first source.
The two Plan path files have different filenames and differ by an empty
line. Import removal and final newlines aside, all duplicate source
bodies agree. The new 115-file native build retained 4,146 checks out
of 9,995. The computed shorthand pass raised the build to 116 files
with 4,238 checks out of 10,165 retained.

The group ledger now accepts manifest-listed vendor directories and
refreshes files for an equal rung. A publication still needs manual
review. At this merge the termination and params ledgers cover work
beyond their last committed test results. The aggregate adds six
previously untouched production files at rung 1 based on the joined
build. The earlier tags and foundation integration result remains
separate. No extra test rows inferred from a successful build.

The [styles study](styles/research.md) records the new graph projection.
The first private stack test failed with LSR0105 when take returned a
shared slice. The mutable test now uses take_mut. The aggregate coverage
projection initially rejected vendor/num as a directory. Only its
manifest members now enter the row. The previous base 005 combined run
ended during sites. The new full driver started on a separate copy at
57ddbe47c with the joined dependency fix.

The 116-file library passed 205 default and three ignored lowering
tests, 177 default and two ignored exact-engine-origin tests and the
separate spelling probe. Both default traces include computed_list.
The operand and generated session traces reach other helpers and do
not independently cover computed_list. See join_57ddbe47c in evidence.
The literal-choice and text-box passes came later and are excluded
from that integration result.

The styles group uses cl_styles_timeline_axis until kernel/style
provides TimelineAxis::from_name. The four schema names are compiled
into the K implementation. The oracle uses the upstream Rust decoder.

The subsequent font pass replaced the temporary axis table above
with sc_find over the unchanged schema ROM. cl_styles_font_role and
cl_styles_same_role stand in for kernel/style text_style until its
K implementation lands. The [style notes](styles/research.md) detail
matching, diagnostics and the 60-test replay.

## Compiler 2f0700f0 and merge 9a723f226

The three-module check in oracle/records.py imports each declaration,
constructs a local value, checks every field, checks a record returned
by a second module and passes the local record to a reader in that
module. All 143 tests passed across the three engines and on Wasm.
The compiler now permits these argument and result types. The earlier
standalone restriction is resolved.

The initial 149-file join built with 7,706 of 13,357 sites approved.
Removing the inlined declarations and importing just the seven records
in use gave exactly the same Lean counts. The production library and
foundation builds now use that layout. Keep the helper bodies joined
for their private cross-file references. Older consumers of library()
and assemble() still receive complete standalone text. The foundational
111 tests plus three Wasm ABI probes were repeated using the committed
reference vectors. The full Rust recapture runs separately.

The coverage projection uses the stronger claims in each group's
evidence. Term reaches its pass through the CLI. Assets uses the core
evaluator. The params adapter reaches only three operations in that
evaluator and records broader CLI failures in its study. The combined
library alone does not establish that the group overlays run together.

The [text-decoration replay](styles/research.md#text-decoration) uses
a small local implementation of the non-colour role hint. Replace it
when values exposes edits::role_hint. No edits.rs coverage is claimed.

The imported 149-file library passed 208 lowering tests, 179 origin
tests and the separate spelling probe, including every ignored workload.
The trace includes columns in the default lower suite, font and font_clear
in the dependent, and check_text_box and computed_list in both.
See import_2f0700f0 in evidence.json. This overlay predates the new
decoration, state choice and constant budget helpers.

The numeric keyframe helpers use the existing num sources and
vendor/base/libm/remainder.lsrk copied unchanged from base. The
[style study](styles/research.md#numeric-folding) records the oracle
and signed-zero, NaN and exponent checks.

## Merge aa1a78cb3

The combined library now builds from 180 files on 2f0700f0. Lean
approved 9,670 of 16,371 sites. See join_aa1 in evidence.json.
Integration on the preceding 156-file budget snapshot passed 205
lower and 177 origin tests, their three and two ignored cases and
the spelling probe. Both ordinary suites exercised fold_charge.
The earlier aggregate at 9a723f226 stopped the term check after
91 passing cases because the mutation shell returned 127 on its
unchanged control. See LEAD-NOTES.md. No termination faults were
counted from that run.

R6 supersedes the earlier procedure for promoting group rows.
The root CSV holds the four foundation rows. Tags now cites the
root adapter for rung 3 in its own directory. The inventory reads
the ledgers directly. Unpublished groups contribute zero by default.
The aggregate counts each path once, checks the published line count
against the file and reports the brief's newline-split count.

## Foundation generated comparisons

On 2f0700f0 the seed 0x108111161245 exercised a million cases apiece
for lookup, renamed_token, press_refusal, web_only, information,
one_scheme_site, one_scheme_close, rank and one_scheme_line. The
generator composes token, quote, URL, punctuation, diagnostic and site
fragments, whitespace, control characters, UTF-8, numeric boundaries and
long strings. The Rust str comparison includes refusal messages. An
additional 499,968 ill-formed sequences tested raw lookup, token, press
and rank rejection against Rust UTF-8 validation.

All 19 foundation adapter calls reached their ABI exports. Injecting
an early default return into each binding in turn failed the same
driver. See foundation_generated in evidence.json. The initial Rust
probe failed to compile because AttrTarget is not Copy and StyleId::ALL
is an array. Indexing the original table and borrowing the array fixed
the probe without changing any Rust oracle. This scope leaves adapter
bypass and generated-input work for the other groups.

At 9a723f226 the sources group passed 39 native cases before
`wasm unexpected status 1` with `Calls cl_sources_packet, whose cutpoint
check also failed`. The updated group at aa1a78cb3 reports 81 Wasm
passes after extracting the loops. See sources/research.md.

## Portable retests

The evaluator snapshot (162 inputs, 8,240 of 14,068 sites approved)
passed 806 three-arm and 806 Wasm tests on 12,286 style answers.
This precedes the bundled face change. On the newer aa1a78cb3
sources tree the unchanged committed vectors passed all 81 three-arm
and 81 portable tests locally. The retest used the group's replay,
parity, Wasm export and Node steps in an isolated target. The fresh
Rust capture and integration for that group are separate checks.

The 162-file evaluator overlay passed 205 lower tests, 177 origin
tests, three operand workloads, both origin sessions tests and the
spelling probe. K executed fold during the default lower suite. The
first ignored session used seed 1245. The second exercised 200 seeds.
The subsequent 181-input build approved 9,748 of 16,486 sites. See
join_eval and join_faces. The repository checks passed on aa1a78cb3.

The 188-input library with the named token check approved 10,218
of 17,319 sites on 2f0700f0. It vendors Forma's core and measure
helpers and deduplicates Plan sources by resolved path. The earlier
9,748/16,486 build excludes these additions. See join_named.

The 189-input stack build approved 10,275 of 17,442 sites. The next
190-input build approved 10,291 of 17,464. The lower suite passed
205 cases and the origin suite passed 177. Both reached type_bindings
and tokens_named in the new K library. The three separate lower operand
workloads passed too. The full style suite passed 981 three-arm and
981 Wasm tests on 14,998 answers. These results used the 005 shared
prefix. See join_stacks, join_bindings and styles/evidence.json.

## Base 006

The initial R13 audit found an unpublished text table nested inside
contract/types/vendor/engine/stdlib. The lead tree now uses the
published bytes without edits, including its transitive copies.
There are 88 lead-owned K files under vendor/base paths. Of those,
57 changed and 31 were already current. Historical version numbers
in upstream import paths are retained for path compatibility. The
root uses one shared copy per module. The 006 radix and JSON modules
enter this build together. No non-vendored K body calls base_hex4
or base_unhex directly.

The first audit after copying matched 89 of 92 files to snapshot 006.
The three remaining files are the sources group's older 005 JSON,
pull and number bytes. That writer has the refresh request. The
published audit spreadsheet associates those files with earlier
versions that had identical contents. The local check compares newest
first. See LEAD-NOTES.md for the request to repeat that group's check.

The separate 005 origin workload with seed 1245 passed both ignored
tests. The additional spelling probe passed. See the trace markers
in join_bindings, including both token selection and binding publication
from the default suites. This gives 208 lower and 179 origin passes
for the adapter slices. The 006 rebuild approved 10,302 of 17,486
sites on 190 inputs. Its aggregate check is a separate run.

The styles bridge requests BaselineShift admission from the generated
kernel StyleProps::set_dynamic. This external dynamic assignment is
still Rust. The K side owns vertical-align parsing, both diagnostics
and expression choices. See styles/research.md.

The 191-input vertical alignment build approved 10,335 of 17,524
sites. The class defaults probe extends the K side to comparing
unwritten rows and deciding when two arms need longhand projection.
The [style notes](styles/research.md) describe the remaining services.

The 192-input release verified 10,366 of 17,571 sites on 006.
The lower adapter passed 205 default cases and reached both class
operations. The lower trace must now contain both markers. The
corresponding 006 tag group passed its full standalone driver.

## Positioning and conditional classes on base 006

The f871cbfb9 aggregate built 193 inputs. Lean approved 10,562 of
17,844 sites. The adapter passed 208 lower and 179 origin cases,
including five normally ignored cases, plus the separate spelling
probe. The subsequent 195-input build passed 205 default lower tests
and its trace now includes class_absolute, class_find and class_select.
Require those calls in the stock lower suite. A direct longhand
projection is still covered by differential cases only. See the
[style study](styles/research.md) for what the projection retains
in Rust and which checkpoints have complete mutation runs.

The 195-input selection checkpoint also passed 177 default origin
tests. Both suites reached class_find and class_absolute. The
dependent did not call class_select. The style suite at this
checkpoint passed 1,231 cases on all three engines and 1,231 on
Wasm against 18,876 Rust answers. The next 196-input build with
paired class rows approved 10,654 of 17,961 sites. The calls to
class_pairs still need integration evidence on that revision.

The 197-input aggregate passed 205 default lower tests with both
class_pairs and class_merge in the call trace. The default origin
run passed 177 tests. The 198-input library built with 10,730 of
18,049 sites approved after adding declaration validation. Current
evidence for the newest helpers remains separate from the stock
tests.

The first mutation run for merging paired values exposed a hole in
the fixture. Removing either side's metric flag passed every case.
All 1,694 comparisons used false for both flags because the apparent
metric name was unknown to this kernel. Keep these cases and add
confirmed names and nested metric values to each arm independently.

All five adapter workloads on the class_merge library finished. The
205 lower tests, three ignored lower tests, 177 origin tests, two
ignored origin tests and spelling probe passed. The declaration
checkpoint passed 1,421 native three-arm and 1,421 portable cases
over 21,872 Rust answers. On f871cbfb9 the aggregate also passed
the tags and locales drivers. The latter exercised 145 native and
145 portable cases, 30,168 ICU comparisons and 19 adapter omissions.

The class covering build joined 200 inputs. Lean approved 10,761
of 18,089 sites. The default lower and origin suites exercised
class_index. The lower suite also reached class_check and class_publish.
Require these markers on subsequent builds. The covering rule has
isolated evidence in styles, including seven rejected mutations.
The new metric cases caught both original omissions of the metric guard.

The 200-input adapter passed all three operand limit cases, both
ignored origin model tests with seed 1245 and the spelling probe.
The f871cbfb9 aggregate then passed termination with 101 three-arm
tests and 1,858 Wasm sites. Its Rust overlay passed 205 lower tests,
three ignored lower cases, 177 origin tests, 110 CLI library tests,
12 termination tests and one extra service test. The next 201-input
build, with decoration paint, approved 10,794 of 18,122 sites.

## Compiler change during the 2cd2451f3 merge

The 201-file source and types have identical bytes on 2f0700f0 and
9d7587d8. Lean approvals rose from 10,794 to 10,801 out of 18,122.
Comparing the residual checks by function, source position and check
kind shows 16 removed and nine added. Four new arithmetic checks
belong to vendored base_exact and num_exact, one to svg_start. The
style changes are one addition in template display, two additions
in trim diagnostics and one stack index in computed expressions.
The template scanner and trim attribute decoder check lengths before
these readers run. The stack writer checks two free slots. Leave
the runtime checks enabled. The linked three-module test again
passed 143 native and 143 Wasm cases over 647 fields. Stop between
groups if the compiler binary changes during a run, before starting
another group under the new pin.

The 201-file adapter passed both default and ignored stock suites
and the spelling probe. No default test reached the new paint call.
Keep the labelled textarea probe separate from the stock test counts.
Compiler 9d7587d8 approved 10,835 of 18,185 sites on the 202-file
scope build and 10,849 of 18,199 after adding decoration bindings.
The latter passed 1,484 native three-arm style tests on 22,813 answers.

At 9d7587d8 the isolated foundation replay passed 111 three-arm and
111 Wasm tests plus three ABI calls, 58 mutations, 19 bypasses, and
one million generated inputs per text entry. The 1,109 Rust answers
matched. The integrated 203-file library passed 205 lower and 177
origin cases, the three and two ignored cases respectively, and the
spelling and decoration probes. The latter reached all four requested
decoration calls and reproduced the stock JSON byte for byte.
The later collections revision approved 10,875 of 18,248 sites.
The params ledger at 3b5476346 supersedes earlier rung totals.
The new combined run stages the latest group files.

Earlier checkpoint descriptions inherited the first 116-input
adapter command label. The individual records now state the number
of inputs for their own build. Test results and hashes are unchanged.

The 204-file library approved 10,918 of 18,301 sites. The adapter
passed 205 lower and 177 origin tests, all five normally ignored
tests and the two separate spelling and decoration probes. The latter
reached K JSON rendering. All 1,498 native three-arm and Wasm style
tests passed on 23,011 comparisons, including 198 rendering cases.

The 205-file library approved 10,963 of 18,346 sites. Unmodified
suites yielded 205 lower and 177 origin passes plus five ignored cases
run individually. The independent Markdown probe matched both property
flags and both JSON strings produced by stock Rust. Its trace reached
K form normalization and default state handling. The 206-file build
with atom face handling approved 10,969 of 18,352 sites.

The aggregate runner exports the non-LTO release profile for ordinary
Rust probes. The term driver in the 3b5476346 run failed at link time
because it explicitly requests ThinLTO. Both that driver and params
now receive the matching Cargo release setting in their own processes.
Retain the failing aggregate in the run log.

The 207-file build approved 11,040 of 18,494 sites. Native and Wasm
styles replay passed 1,534 tests over 23,563 answers. The first 48
resolver cases rejected all 16 independent edits to the list rules.

At compiler 9d7587d8 the 208-file build approved 11,051 of 18,508
sites. With the new style row functions the 209-file build approved
11,161 of 18,663. The 24,684 answers passed in 1,605 native three-arm
and 1,605 Wasm tests. The original Rust plan probe reports width 1,
padding 2px, text color ID 75 followed by border IDs 53 through 56.
The projected values use string "red". For the probe, build lower,
analyze and types in one Cargo invocation to avoid mixing ThinLTO
and non-LTO crate identities after the params check.

The corrected params rerun linked and rejected 46 adapter bypasses,
then failed three cases on all arms, resolve_0, shown_0 and shown_8.
See [the exact failure](LEAD-NOTES.md#params) in the integration log.

Repeating term with CARGO_PROFILE_RELEASE_LTO=thin passed 101
three-arm tests, 1,858 sites each in native and Wasm replay, 205
lower, three width, 177 origin, 110 CLI library, 12 CLI termination
and one additional adapter test. Twelve seeded edits were refused.
The documented equivalent comparison at coverage.lsrk:11 survived.
The branch includes the profile change and still records the original
link failure in the aggregate history.

The 209-file overlay passed 205 lower, 177 origin and all five
normally ignored tests, then four separate runtime probes. The
additional atom style probe used the stock output for a two-kind
Markdown declaration with a solid red border. It reached the form,
measurement, row and scope functions. The result includes both
properties, ordered JSON rows and measured width. The first stock
reference build used mismatched dependency profiles (E0308).
Rebuilding all eight dependencies together resolved it.

The 3b5476346 collections overlay passed the full origin suite on
an empty dedicated Cargo target with the same wrapper, flags and
unmodified source. This includes the doctest that failed with E0463
on the shared target. No isolated failure remains for the doctest.
The root runner now gives this group its own per-run target. Its
mutation selector at index 44 remains stale.

At 49a000de2 the revised params ledger raises three partial files
to rung 3. Across the crate the strongest published rungs are now
55 files and 20,940 lines at rung 3, 10 and 4,777 at rung 2,
and 121 and 51,232 untouched. No file is at rung 1 or 4.
The warnings layout group published its interface and ten untouched
rows. The collections driver now targets cache[found+1]. The fresh
combined check is pending. The 210-file adapter from before that merge
passed 205 lower and 177 origin tests, five explicitly enabled tests
and four probes including store and row publication. The 211-file
build approved 11,275 of 18,839 sites.

The 212-file build from 028e9bafa verified 11,353 of 19,077 sites.
The paint checkpoint passed 1,649 tests on both backends and all
seven faults were detected. K now stores atom declarations in the
lowerer's arena and gathers rows for aliases. The new registry adds
49 Rust answers with 42 focused tests. Integration is pending.
The 213-file library now includes the registry. Lean approved 11,450
of 19,240 sites. The standalone registry replay needed two test loop
extractions before the Wasm proof passed. See styles/research.md.

Rechecked the integration branch at 15:37 UTC. The coordinator tip
remains 49a000de2. The registry replay passed all 1,653 native and
Wasm tests with all 15 new mutations detected. The 213-file adapter
passed 205 lower and 177 origin tests in the default suites.
All three width and two session cases and four supplemental probes
also passed. The storage and row plan calls reached K at run time.
The 346-line atom style file moves to partial rung 3. At this
checkpoint the integrated count is 56 files and 21,286 lines.

The 160 new file-scope answers raise the styles ledger to 25,556.
All 50 focused tests passed. A stock Rust atom face fixture returned
property 288 with its written bit set, now checked in a fifth runtime
probe separate from the stock suites.

Decoration names, ordered insertion, duplicate replacement and
gathering now run in K. The new checkpoint has 25,581 answers with
43 focused tests passed. Integration and mutation checks are pending.
The 15:48 UTC sync kept 49a000de2. Lean approved 11,486 of 19,326
sites in the 215-file build. The visibility checkpoint passed 1,665
native and Wasm tests and the decoration registry passed 1,668 of
each. All ten new decoration registry faults were caught.
The state shorthand and press replay now has 1,427 additional
answers. All 133 focused tests passed. The 215-file adapter passed
205 default lower tests with the per-source atom resolver and
decoration registry.

The 215-file adapter passed both stock suites and five explicitly
enabled tests, with five separate probes. At 49a000de2 this brings
the strongest integrated total to 58 files and 21,712 lines, with
7 files and 4,005 lines at rung 2. Atoms and decorations remain
partial because the lowerer still supplies expression and style
services. The new state replay passed 1,760 three-arm native tests.

Both native and Wasm passed 1,760 tests over 27,008 answers on the
state expansion checkpoint. A later sync at 15:58 UTC left the pin
and upstream tree unchanged. During the multi-group run, debug
artifacts from repeated adapter builds occupied tens of gigabytes.
The combined driver now defaults Cargo's test debuginfo to zero.
It leaves debug assertions and checked arithmetic unchanged.

State choices add 750 expression trees and 91 focused tests. K plans
base substitution, capture avoidance and the missing-base chain.
The adapter supplies free names and materializes syntax nodes. A
helper for the condition loops resolved a failed cutpoint proof.
At 16:01 UTC the upstream revision was still 49a000de2. The state
expansion and press checkpoint detected all 26 changes, bringing
the cumulative separate slices to 588 mutations. The choice replay
passed 1,808 native tests over 27,758 answers.
The joined 218 files compiled with 11,601 of 19,532 sites approved.
The state choice checkpoint passed all 1,808 Wasm tests and all
twenty changed rules were caught. The separate targeted runs now
account for 608 mutations. Upstream was unchanged at 16:08 UTC.

The state routing checkpoint passed 63 focused tests. Its 275 new
answers use the original fold_states prelude with its pinned row
checker and a trace around the pinned computed-list checker.
All 1,827 routing checkpoint tests passed on native and Wasm.
The 218-file overlay reached the K state base, part, choice and
press operations in 205 passing lower tests with three ignored.
The route mutations all failed, bringing the cumulative targeted
total to 622 across distinct snapshots.

Upstream remained at 49a000de2 at 16:20 UTC. The 3b5476346 run
passed its 1,484 native and Wasm styles tests and 405 mutations.
Its foundation passed 111 tests on each backend, three Wasm ABI
probes, 58 mutations and 19 adapter bypass checks. In the 218-file
overlay the dependent passed 177 tests with two ignored. Press
placement added 204 Rust answers and passed 59 focused tests.

The 49a000de2 locales check passed 147 tests on each backend and
205, 177, three and two stock cases. npm run check passed with 299
LLPs and 1,889 references. Placement passed 1,841 native tests.
Wasm rejected the two loops of cl_styles_test_state_place at lines
15385 and 15398 of the generated portable suite. The first helper
was retained in scratch with the original failing log.

## Layout warnings at 74a884c05

Merged at 16:30 UTC. Neither compiler nor host guidance changed.
The only group change was warnings_layout. The ordered manifest
adds sixteen inputs after coalescing nine identical dependencies.
Its source, vector and frozen record hashes match the published
evidence. The group reports 275 native and 275 Wasm tests over
9,741 distinct calls, 18 refusals, 205 contract-lower and 25
exact-core-eval cases and five supplemental cases. Marked the group
done. The combined check remains separate. Before this landing
the 220-file placement library built with 11,675 of 19,675 sites
approved, preserving the other checks.

Moving the press slot body to its own helper left both cutpoints
unproved. With the header checked explicitly and a separate traversal,
1,841 placement tests passed in Wasm on 28,237 answers. No vector or
expected result changed.
Native replay also passed all 1,841 tests with the split traversal.
The 3b5476346 integration reached 205 lower and 177 dependent passes.
The five additional ignored cases and probes run separately.
The placement checkpoint caught all twelve mutations. The separate
style checkpoints account for 634 changed rules in total.

Upstream remained at 74a884c05 at 16:42 UTC. The 218-file choice
overlay passed 205 lower, 177 origin, three limit and two session
cases and all five supplemental probes. Its lower trace includes
state_base, state_choices, state_choose, state_part, state_press and
state_refusal. There were no state calls in the other eight traces.
The evidence header refers to that tested adapter snapshot. The
newer layout and placement work still needs integration replay.

Upstream stayed at 74a884c05 at 16:42 UTC. npm run check passed
299 LLP documents and 1,978 references in 43,417 files. The
236-file library verified and built with 12,918 sites approved
out of 21,252. The group run includes the placement helper repair.
The first new class filter fixture could include two class rows
with the first one unset. The Rust lowerer refused it with
lower-class-name at line one. The direct-row driver now supplies
identifiers for every class occurrence. The separate invalid class
selection vectors still run.

The next state and direct class checkpoint passed 170 focused tests
using 1,888 additional answers, including 1,024 source selection
results. The expanded Rust adapter requires the new state calls and
class_single on the mixed-state probe.
The state and direct class suite passed all 1,965 tests natively and
in Wasm with 30,125 captured Rust answers. Upstream was unchanged
at 16:52 UTC. The older 3b5476346 integration passed its three limit
and two session cases.

## Completion of the 3b5476346 run

The staged root check finished at 16:58 UTC with three group
failures. The group statuses and all six adapter suite results
are in join_3b5.root_check. Term and params lacked linkable bitcode.
Collections failed a selector mutation and a doctest dependency.
See the recorded isolated reruns and subsequent group changes above.
The seven other group drivers passed. The root check retained
partial.json. It did not replace any published full-run evidence.

The 49a000de2 combined run accepted term's fresh evidence after
enabling thin LTO for its group. The adapter passed 205 lower, three
width, 177 origin, 110 CLI library, 12 CLI termination and one extra
surface test. The invoked_pass flag was true for lower, CLI and the
extra surface case. It was false for origin and width. Group driver
success here does not imply a termination call in the dependent.

## Joining 0b618a2e6

The 17:12 UTC merge supplied the expression and values manifests,
updates to params, transforms and warnings_layout, and initial
ledgers in anatomy, graphics, warnings_content and warnings_navigation.
The assembler selected 277 distinct inputs across 38,455 lines. The
inventory accounts for 186 Rust files and 76,949 lines. Two partial
values files have no verification rung yet. The initial ledgers do
not publish production paths. No frozen declaration changes.

Expressions takes the Plan assembly files, the contract types width
projection and its other dependencies in manifest order. The existing
base and vendor path checks admitted these copies without changes.
The live checked occurrence map and shared builder are still required
for the whole visitor. See LEAD-NOTES.md for the handoff contract.

## Supplemental probe scheduling

The 240-file adapter spent several minutes blocked at Cargo's build
lock between spelling and decoration checks. After both stock suites
and the five ignored cases, build all supplemental cases together with
cargo test --lib --no-run. Select the contract_lower test executable
from the compiler artifacts and run each exact name in the package
directory. Each case must still pass alone, with its own trace and the
same required K calls. This preserves the separation from stock counts.

The 240-file library built on 9d7587d8 passed the 205 and 177 stock
tests, three width and two session cases, and six probes including
the mixed-state plans. The per-suite results are in join_co. That
build predates the new groups and the palette lookup change.

The compiler binary and pin changed at 17:17 UTC to 91ed8193. The
older 49a000de2 combined run stopped on its provenance check after
sources. Its group log records 205, 177 and 13 passes and 33 refused
early returns. Keep these separate from a new-pin group check.

Update 5 changes the Lean checker with the compiler. The runner now
records checker_sha256 and verifies both binaries and the pin before
publishing results. The 17:21 UTC merge check still found 0b618a2e6.
Nested record imports remain unsupported according to the new notes.
The public shared record declarations are unchanged.

## Compiler change during the group replays

The 74a884c05 snapshot stopped after locales when the pin changed.
On 91ed8193 the 244-file library verified with 13,226 of 21,645
sites certified. The record test checked all 143 records and 647
fields on native, sanitizer, Pilot and Wasm. Its source hashes match
the earlier import experiment. The first 244-file dependent build
failed on the shared scratch volume with OS error 28 before the
origin tests could run.

## 277-file library on 91ed8193

The combined library at f456d45e3 built with 14,825 approved sites
of 23,982. Its imports and the fresh foundation checks are in
join_0b6. The latter passed 111 native and 111 portable cases,
1,109 Rust vectors, 58 mutations and 19 bypasses, one million generated
samples and 499,968 ill-formed byte cases. The foundation library
approved 305 of 458 sites. Its Wasm suite approved 1,630 of 1,791.
The repository gate passed 299 LLP documents and 2,028 references
in 45,964 files. The staged combined run also includes a new family
order regression in styles, added before the driver started.

The disk retry of the 244-file adapter passed both stock suites,
three widths, two sessions and the style-values probe itself. The
trace assertion then failed. Literal padding reaches sides_literal.
The supplemental test now also projects a ternary over two different
padding literals and requires both K paths. It checks each resulting
row, condition, branch value and span. The two remaining probes
passed separately on the same binary. A full rerun follows.

## Joining the values adapter

The combined harness now runs the values group's installer in an
isolated Python namespace, after the tag and style projections.
It reads the same seven two-row families from CL_VALUES_PAIRS
for the static borrow in shorthands. A source scan found 138 distinct
K calls in the resulting Rust modules, all present in the 277-file
binding output. The driver requires a separate values trace for the
lower and origin tests. Standalone group test counts remain separate.

## Shared role and class adapter

The 277-file library at 4c62020ef approved 14,815 of 23,973 sites.
The adapter passed 205 lower and 177 origin cases, three width tests,
two sessions with seed 1245 and all nine separate probes. Both sides
paths ran. The class probe reached projection, pairing, merging,
covering and the four-sided predicate. The stock run reached keyframe
substitution and the limit probe checked function lookup, folding and
the diagnostic. These two source rows remain partial at rung 3.
They depend on Rust expression storage and style services. The
root evidence now points to this run and the 91ed8193 foundation
and record import checks. The group run remains separate.

The separate run at c6718e522 used the same K binary with the values
installer enabled. The 205 lower tests reached arms, box_transform,
metric, overflow, positioned, prop, role_hint, syntax and value_edit.
The 177 origin tests reached all of those except role_hint and
value_edit. The three width cases, both seeded sessions and all
nine supplemental probes also passed. See join_values for the
per-suite calls. The values group's ledger remains authoritative
for which portions of each file those calls cover.

## Joining the name index

The 278-file library at 710998f59 added the K index for function bodies.
It verified and built with 14,843 of 24,010 sites approved. The standalone
native run passed 2,317 cases. The new merge at 513a16a27 brings code
from expressions, params and values. The published design, anatomy
and warning visitor interfaces and the frozen records permit borrowed
fixtures for design_rows, controls and diagnostics. See LEAD-NOTES.md.

The run against the 278-file library passed 205 lower tests, 177 origin
tests, three ignored widths, both seeded sessions and all nine probes.
The last probe reached fold_link, fold_grow and fold_reuse. It checked
a first definition in the presence of a duplicate, a missing function
twice, six calls across five distinct names and a cycle. The trace
and the callback counts both matched the single lookup per name rule.
The inventory includes the newer 513a16a27 ledgers, whose groups keep
their own results and pins.

## Installing locale and expression adapters

The combined driver installs expression projections first, including
the collection width check in contract-types and the Plan interning
boundary. Foundation then installs the error module with its original
tests and the same K local counter. The locale installer uses the same
media constants as the values projections. A dry installation over a
copy of the pinned tree referenced 233 distinct exported functions.
The new trace inserts one observation after successful status conversion
in each generated lower binding and the collection shape binding. The
test counts are pinned to 205, 177, three and two. The probes run after
these stock tests. The standalone group replays remain mandatory.

## 513a16a27 and the class registry

The first join after the merge used 284 files with 15,391 of 24,692
check sites approved. The version with the registry used 285 with
15,424 of 24,778 approved. Both libraries were built against the same
shared records on 91ed8193. The native registry suite passed 2,325
tests. The offline repository check passed 310 LLP documents and
2,089 references in 47,010 files. Group checks are still separate.

## Style syntax after the values update

The 285-file stock run passed all 205 lower tests, then stopped at
`integrated did not reach values calls ['syntax']`. The updated
cl_values_check_style_value calls cl_values_row_syntax inside K.
The Rust forwarding function no longer needed the separate query.
The combined adapter now checks both syntax-bearing responses, 10
and 11, against the standalone API on the same rows. It retains
the syntax requirement and adds both property and style validation
markers. This additional observation is part of the oracle only.

## Media payloads in the joined adapter

The first wider overlay could not compile. Seven E0599 errors arose
when the values adapter attempted to construct the pinned media enum
after the locale adapter had installed a packed Literal. The parent
now asks cl_media_literal for that name and checks the packed result
against the values response. A separate probe covers all eleven known
names and an unknown name. Neither group's files changed.

## Selection and the class registry

The sites projection previously looked up the ordinal of a name in
Rust map order. In the combined adapter K returns the stable handle
from cl_styles_class_read. The projection iterates the borrowed rows
in the same handle order. Inserting a name before another name in
UTF-8 order leaves the earlier handle valid. A dry installation reached
259 distinct binding references, all present in the joined source.

## Joining sources and termination

The standalone drivers construct their own crates. The parent installs
their forwarding files into the existing scratch workspace instead.
It retains declaration types from fetches and surface_signatures,
both termination test files and the test input helper. Termination
uses the parent bindings in place of its standalone term_abi crate.
A dry installation found 292 direct cl_ffi references across lower,
types and Plan and another 16 termination calls through its alias.
All 16 were in the 285-file generated bindings. The adapters must
also pass the stock suites and trace checks before claiming a run.

## Provenance of long runs

Foundation, tags and styles now take the same snapshot of the compiler,
Lean checker and both source pins before running. The group drivers
check again before publishing. The root also checks after each group
and the joined build. An isolated control passed with equivalent
copies of the pins. Changing either pin or either binary caused all
four scratch checks to stop before publication.

## Installing the remaining standalone projections

The parent now stages the asset and SVG provider projections, the
transform modules, layout warning calls, collections and parameter
adapters. The combined library is the sole generated binding crate
in these builds. Layout's vector test and the eight collection work
copies plus four boundary tests enter only after the stock suites.
The driver checks the eight original names from Cargo against the
eight copied names from the test binary.

The independent termination results for 49a000de2 recorded no pass
in origin. Origin lowers plans, while the CLI exercises the termination
analysis. Require completion in the 205 lower tests, 110 CLI library
cases and 12 dedicated CLI cases. Keep the 177 origin checks and both
seeded session cases. Require core evaluation to exercise parameter,
asset and warning operations in its 25 cases.

A dry installation on 8d67536ac found 369 distinct cl_ffi references.
Seven are the error type, module and parameter helper names. The
rest matched production exports. All 56 collection calls, including
the ones via the k alias, were present. The standalone params installer
and the parent produced byte-identical Rust for all five modules. The
first comparison script omitted Path from its private execution
namespace. Adding that import sufficed. The 51 parameter bindings and
their call multiplicities match required.tsv. This comparison checks
the installed sources only. It cannot establish runtime coverage.

## Overlapping aggregate runs

A group-specific lock in the Cargo target encloses the run and its
evidence lookup. Several standalone scripts derive the same fixed
output name from CARGO_TARGET_DIR for every run. The old parent
already staged sources separately, but that did not separate the
output directories. A nonblocking second lock on term failed, assets
remained available, and a raised exception released the lock. The
parent also records CL_FIXTURE_ROOT before assigning TMPDIR under
target. The params gallery checks paths outside that component.

## The 285-file adapter at dc2263c22

The stock lower and origin suites passed 205 and 177 tests with
148 and 84 distinct completed bindings. Three additional operand
cases reached 62 bindings. Two origin sessions with seed 1245
reached 63. The ten separate probes passed, including the first
joined media probe and the tests of class handles and missing or
recursive keyframe references. The join_wide3 entry retains the
installed source hashes and call lists. The subsequent join_computed
library approves 15,425 of 24,781 sites. It contains the second
graph entry and the isolated class publication step. Its build
and the earlier runtime results have distinct records.

## Preserving original test inputs

The staged workspace at 8d67536ac and the border component staging
at e7fadb5df each preserved 105 original inline lower tests and 282
external Rust files under the four packages' test directories. These
are source counts. Several files provide helpers or fixtures. A control
added a space to a test attribute in operand_limits.rs, then independently
in keyframes.rs. Both comparisons failed. Restoring those files restored
the counts. The parent now checks before the stock runs and separately
hashes the modules used only after these runs.

## The intersect trace after collection installation

At 8d67536ac the 285-file adapter passed 205 lower and 177 origin
tests, then stopped at `dependent did not reach locale modules
['intersect']`. The two suites completed 333 and 182 bindings. The
origin trace includes cl_col_reach. Before collection installation
the Rust implementation of reach_margin called intersect::css_number
through the public binding. The installed collection K calls
cl_intersect_margin and its number parser internally. This removed
the Rust-side trace at that boundary. In the combined adapter each
accepted reach margin now also goes through the public K margin
service. Require identical normalized bytes and check each number
through the public K number entry. Require all three completed
bindings in origin, alongside the previous locale trace requirement.

The border slot change at e7fadb5df linked in the same 285-file
order. Lean approved 15,431 of 24,793 sites in that library. The
join_part entry covers verification and library generation only.
It predates the class declaration cursor. The assets driver in the
earlier 0b6 aggregate passed 250 native and 250 portable tests plus
205 lower and 25 evaluation cases on compiler 91ed8193.

The wide11 adapter added the public intersection cross-check to the
8d67536ac overlay. All 205 lower, 177 origin, 25 evaluation, 110 CLI
library and 12 CLI termination cases passed. The three width cases,
two model sessions and 20 supplemental cases passed. The limits
probe failed before the media and layout probes. It incorrectly
unwrapped computed_list on a cycle. The pinned function returns
lower-css-shorthand at the outer call when expanding another body
would exceed depth eight. The captured padding vector for a
self-recursive two-node graph matches the returned ID and every
diagnostic byte. The new probe requires this error and its span and
still checks all three lookup traces. See join_computed.wide11_partial.

### 7ed7c602af

This merge added graphics predicates and updated expressions, values,
layout warnings and the termination audit. The 288-file build at
0232a8c5e4 verified 15,684 of 25,119 sites and emitted the library.
Its entry in evidence.json is join_7ed. The repository check covered
310 LLPs and 2,120 references in 49,066 files. The parent inventory
initially failed because the reopened termination rows still belonged
to a done group. The open state now agrees with the reduced claims.

The temporary expression evaluator also needs the shared class registry.
The adapter initially failed the omitted_styles assertion on the new
default initializer in asserts.rs. The installer now recognizes both
pinned and generated constructors and retains the stale-field check.
Preflight after installing all four graphics predicates found 105
unchanged inline lower tests and 282 external test sources. The group
supplies content and membership decisions. Rust renders the error
text and span from the numeric content code. A scratch-only probe
compares 440 tag inputs with the group's Rust capture and distinguishes
an absent parent, an empty parent and an invalid placement.

The earlier 0b6 aggregate reached params and failed snapshot preflight
with FileNotFoundError for stage/num/records.lsrk. The stage carried
the base snapshots and omitted the independent shared number files
required by params/vendor.txt. The parent now copies each listed file
from the repository's num directory. The staged audit passed and then
rejected a one-byte change in its independent records.lsrk. No group
file or comparison was changed.

Compiler 335a4d45 passed the 143 record constructor and reader probes
on three arms and Wasm. The 288-file assembly at d7cd6e005e certified
15,699 of 25,145 sites. Foundation at 9feb704a47 passed 111 native
tests, 111 Wasm tests and three ABI calls, with 1,109 harvested vectors,
one million generated inputs per text entry and 499,968 malformed byte
cases. All 19 bypasses and 58 mutations were detected. The previous
compiler's 205-test lower replay was stopped during the dependent
build to release disk and the Cargo target for the new compiler.
See previous_91ed in evidence.json. Both the targeted adapter and
combined group checks on the new pin are pending.

The subsequent style revision moves the state shape rows, bindings,
path and command allocation to K. At 18c8588d1c 207 focused tests
passed and Lean certified 5,316 of 8,367 sites. The short output and
full output cases use the same Rust oracle. The diagnostic projection
is optional and the adapter passes no traversal work buffer.

The aggregate run at 9feb704a47 completed the tags driver. Its 2,600
Rust answers passed in 228 native and Wasm tests. Lean certified 882
of 1,507 library sites. The generator detected all 22 bypasses and the
test suite caught all 76 mutations. The staged report was copied to
tags/evidence.json after comparing the complete staged group with the
working tree, rebuilding the source digest and checking both tool
digests and the pinned inputs.

### Writing atom and decoration JSON into the result

The style adapter previously allocated two byte buffers of the same
size for each attempt. The only consumers of the second buffer were
base_quote and base_display. K now checks the output cursor and lends
each formatter the remaining suffix. The Rust output allocation becomes
the returned string. For a capacity of C bytes this removes C bytes of
requested scratch space per attempt. It does not measure process RSS.

All 385 atom and 198 decoration JSON vectors now test every capacity
below the expected length, a guard byte outside each loan and the exact
fit. Four batches of 16 atom cases ran out of Pilot steps. Batches of
four fit the same limit. With atom publication, decoration tables and
private tests included, 233 native and 233 Wasm tests passed. A separate
seeded comparison against serde_json matched a million inputs per entry
and caught all 21 skipped bindings. See styles/evidence.json under
direct. The runtime adapter and the stock suites still need a new run.

### Packing atom declarations

K counts each text reference in the packed record. This matters when
one color serves four IDs. The three counted pieces consume 13, 26
and 12 fixed bytes. Each paint state adds a five-byte header. The
packer writes the rows into the remaining output, then closes the
header with the tag and count. The adapter no longer supplies a
second copy of the largest row stream or calculates the size.

At 798adc6ec1 the 197 native and 197 Wasm tests passed, including
the registry checks for exact fit and a single missing byte. With
seed 0x11212032, the independent Rust encoder and K agreed on one
million declaration sizes and byte streams. All 23 binding bypasses
and 23 registry mutations were detected. The previous direct JSON
writer also caught all 25 selected mutations. The adapter checks now
require calls to both sizing and packing in the two atom probes.

### Atom paint keys and declaration order

The qualified paint keys live in a K byte arena. A second arena keeps
packed key and row offsets in byte order. Binary search finds equal
keys, including the collision between a literal name ending in :hover
and a hover state, so the latest rows replace the earlier value.
All 84 focused native tests, 84 Wasm tests and 11 paint mutations
passed. The generated BTreeMap comparison used seed 0x11212033.

cl_styles_atom_declare now owns form and role selection across the
attribute list. The Rust adapter projects fields, calls the requested
style service and supplies the span selected by K. It lends the output
to the packer and applies the map reply after insertion. With the
original Rust declare_atoms body and a recording style service, 730
new vectors check requests in order, normalization, role replacement,
missing forms, diagnostics and the failing ordinal. All 140 focused
native and 140 Wasm tests passed, including the older 332 single-step
form cases. With seed 0x11212034 the same Rust body matched a million
generated K calls through the declaration protocol. The driver refused
all 25 individual bypasses. This does not cover live color validation
or prove that the entire file is integrated.

The standalone mutation driver omitted fold_link and class_store from
its file map. Both the main replay and the driver now check the same
map. All 69 files and 88 fixture families are present. Removing one
file or one family from that check was refused. This validates the
selection of tests. Independent source mutation results are separate.

### Paired parameter CLI on 335a4d45

The combined run at 9feb704a47 failed the extra parameter CLI
suite after 146 native and 146 Wasm tests, 51 mutation detections
and the 205 lower and 25 eval cases passed. I used the group's
control recipe with a byte-checked copy of the reference beside
the adapter. The control had the same test profile, fixture root,
Cargo flags and thread count. Its trace remained empty.

The earlier comparison pattern dropped test names containing spaces,
including a failing should-panic case. Capturing the whole name up to
the result separator gave 2,395 distinct results per run, matching
all 26 target summaries. Both processes exited 101 with 2,274 passed,
117 failed and four ignored. They shared 116 failures. The reference
alone failed the fourfold growth case at 4.7x against a 4.6x limit.
The adapter alone exceeded 10 ms on the breaking write in the Forma
budget check, taking 12.718733 ms. Running the two stock binaries with
those tests selected individually passed growth but took 12.243499 ms
on the breaking write. The original failures remain in params_cli_b6a
in [evidence](evidence.json).

## Checked shared services on 335a4d45

The 143 frozen projections remain unchanged. The additional exported
records and lifetimes are in [EXPORTS.md](EXPORTS.md). A direct import
test borrows each arena across sibling calls. Flattening the functions
verbatim made their loans public Wasm host entries and the compiler
refused cl_occ_add. The join now keeps the shared helpers internal
while the sibling checks compile their unmodified public definitions.

The first cross-file occurrence replay passed four three-arm and four
Wasm cases (14 of 28 Wasm sites approved). Keyframe scheduling uses
the store in the joined lowering path. The 290-file library approved
15,877 of 25,475 sites for both targets and the joined Wasm check
requested a name, accepted the returned function body and folded the
call to the expected bytes. The new typed-body replay imports the
expressions group's actual assembler and uses named operations for
whole bodies and single instructions. Four three-arm and four Wasm
tests passed with 2,041 of 3,017 Wasm sites approved. A test with a
short scratch buffer observed no published body or bytes.

The initial kmutate sweeps of the shared files exposed under-tested
preconditions and arena error returns. New probes call those entries
with reserved handles and check Wasm status 4. In isolated copies
[service_faults.py](oracle/service_faults.py) also substitutes the
reported arena length or a failed push at a precise point. The tests
inspect the production return value and the remaining stored rows
and bytes. They do not allocate four billion entries or claim to
exhaust native memory. These tests run inside the combined check.

| Source | Tried | Refused by parity tests | Additional refusals from fault probes | Equivalent |
|---|---:|---:|---:|---:|
| shared/occurrences.lsrk | 134 | 120 | 12 | 2 |
| shared/typed.lsrk | 40 | 33 | 4 | 3 |

The probes replayed each surviving change to a precondition or
capacity branch individually. The other typed survivor removes a
second copy of an index bound already enforced by the caller.
[The equivalence ledger](mutation-survivors.tsv) records those cases.

### Function lookup on 335a4d45

`Lowerer.fns` zips declarations with rewritten bodies and collects
into a map. Direct file lookup stops at the first matching declaration.
[The K index](shared/functions.lsrk) keeps both answers, including the
case where a declaration has no partner. Each value carries the
declaration whose parameters belong to that body. The job owns the
rows and lends the original name pool to base's byte map.

`./check.sh shared` passed 11 sibling and 143 schema cases on each
target, 15 contract refusals, three capacity tests and the three joined
Wasm calls. Both 292-file builds approved 16,038 out of 25,528 sites.
Of 40 mutations 37 failed directly and the contract probes rejected
two more. The redundant invalid-argument check is in the equivalence
ledger. Four partial rows with 4,561 group lines need the index.

### Ordered bindings on 335a4d45

Plan exposes its real binding table in the private source join.
[The lowerer cursor](shared/bindings.lsrk) uses the unchanged records,
code range, descriptor validation and append operations. It keeps an
accepted prefix across later refusals. The first sibling check used
the flattening helper and lost the public functions. Staging the raw
service with its private dependencies preserves them.

The 296-file `./check.sh shared` run approved 16,982 of 26,517 sites
on both targets, with 14 sibling tests and 143 frozen tests on each,
18 guard refusals, four capacity checks and three joined Wasm calls.
The three Wasm cases caught 39 of 40 mutations and an invalid-kind
probe caught the weakened precondition. Attachment to the active
builder remains an exact-plan request. Five rows (2,850 group lines)
can use these staged cells.

### Theme entries on 335a4d45

[The shared store](shared/theme.lsrk) uses the frozen entry record
and the vendored Forma kind. It keeps the base and ordered per-mode
values in K, resolves names and aliases in declaration order, and
maintains the maximum mode count for window margins. Three waiting
rows have 2,724 group lines. The 297-file join approved 16,989 of
26,529 sites on both targets and passed the three Wasm calls.
All 16 sibling and 143 frozen tests passed per target, along with
21 contract probes and five capacity tests. Of 40 mutations 36
failed the Wasm tests and three more failed the contract probes.
The last writes the existing maximum when the counts are equal.

### Merged design inputs on 335a4d45

[The token cache](shared/design.lsrk) uses the frozen source and
tokens records, the Forma owner's designs and foldings and the params
group's fold-selection function. The snapshot before the merge of
549c1a092f passed the 298-file build on both targets with 16,990 of
26,531 sites approved. Eighteen sibling and 143 schema cases passed
on each target, with 24 guard and six capacity checks and the three
joined Wasm calls. The Wasm replay caught 39 of 40 mutations using
the exact fold selector from params/tokens.lsrk. The full params
module passed both target checks and its guard probe caught the last
mutation. Three rows with 2,562 group lines still need owner calls.

### Style sources on 335a4d45

[The style store](shared/classes.lsrk) retains raw and partitioned
attribute lists behind the existing style index. Rebinding a duplicate
keeps the original source available by span. The pre-549c1a092f
299-file snapshot passed both targets with 17,011 of 26,556 sites
approved, 20 sibling and 143 schema cases per target, 27 guard
refusals, seven capacity checks and three joined Wasm calls.
An invalid part initially slipped through for an empty omitted list.
A nonempty omitted list exposed it. The rerun caught 38 of 40
mutations and the guard probes rejected both remaining changes.
The revised inventory lists six waiting rows with 4,945 group lines.

### Coordinator merge 549c1a092f

The new group manifests conflicted at the moved ColorTriple record,
the color number conversion, motion math and a private design helper.
The reviewed replacements in oracle/vendor-aliases.tsv use the owners'
current K sources. All 17 original hashes and 16 replacement hashes
were individually changed in memory and rejected. The joined source
was identical before and after adding those digest guards.

The 443-file join on 335a4d45 approved 26,034 of 40,686 sites. All
20 shared and 143 frozen tests passed per target. The interrupted run
had completed verification and native compilation. I repeated the
portable build and Node probe on the identical source and got the same
site counts and three successful calls. The earlier combined group
driver stopped during params. No all-group pass is claimed.

## Original sources after expansion

A private index preserves the first location for each distinct owner
and structural expression at one span. A separate index per purpose
keeps one file's original style membership independent of its class
ownership and of per-instance thunk reuse. Three native parity and
three Wasm tests passed, including repeated and differing owners.
The 40 sampled edits produced 37 ordinary refusals, two more on
contract probes and a timeout on accepting a self-link. The timeout
is separate from refusals. The 444-source assembly verified, then
archive creation failed on a missing cache object during concurrent
builds. Subsequent aggregate checks use an isolated scratch cache.

## CLI sibling modules

The CLI asks for three operations with overlapping coverage. Generate
siblings with oracle/cli.py. The source selector starts at the imports
and includes the complete declarations they call, including generated
schema data. It uses the group's existing dependency recipe. The
aggregate checks the corresponding original source bodies once.
The sibling build also exposes the chrome, accessibility and swipe
operations used to fulfill plan requests. Separate helper modules keep
schema constants off the assertion and resolver compilation paths.

Plan publication requires a successful checked-file and builder
completion in the same generation. The app scheduler owns pass order
and fallback, and the temporary evaluator calls the K bytecode writer.
The entry and elements groups still own the body of general view
lowering. Likewise a source-linked row is no evidence for the
design-wide verdict, and a resolved token is no evidence for a
whole-file rewrite. No Rust row changed status for these exports.

## Joining the CLI requests

The first consumer importing all three services rejected duplicate
BaseCursor layouts. After importing the canonical base fields, the
compiler still reported duplicate native exports for base_compare,
base_reserve and five other shared helpers. Stripping @export_abi
alone left those functions public. The generator now retains public
visibility on the explicitly requested operations and keeps their
internal callees private. Bodies and layouts come from the same
source files as the crate join. The combined consumer passed all
20 tests on native, sanitized native, Pilot and Wasm. The portable
compiler approved 1,707 of 2,818 sites with 1,111 residual checks.
The five app tests cover early stops, root shape, state ownership,
sorted distinct action writes and duplicate displayed warnings.
All eleven changes missed by those five cases were refused by
additional malformed-input, contract and capacity tests.

## Differential check of the vendored CLI interfaces

The direct checks establish that all four modules can be imported
together. The same consumer now checks selected rows of the existing
Rust vectors via the public CLI calls. These cases reuse the committed
answers, including bytecode, bounds and diagnostic text. There are 520
valued attributes, 44 name lookups, 9 parameter line batches, 14 ranges,
4 assertion batches, 58 expression trees, 2 route selections, 7 warning
orders and 4 refusal merges at the entry limit of 20. The other refusal
limits are covered by the foundation check. On compiler 335a4d45,
46 batches covering the 662 comparisons and 20 direct tests passed
on both targets. Wasm approved 2,396 of 3,537 sites. No additional
Rust rows are counted.

## 448-file verification on 335a4d45

The native and portable release builds agree on 26,123 Lean approvals
and 14,688 residual checks. The joined portable probe passed three
calls. The 143-record probe exercised all 647 fields on both targets.
The generator changes affected sibling imports and helper visibility.
I compared the final aggregate source and path inventory byte for
byte with the verified build and reran all 12 sibling suites on the
generated modules. They passed 43 cases on each target, 39 contract
refusals and 12 capacity tests. The combined CLI check also passed
all 66 tests per target. Twenty of these are the individual CLI
tests. The 46 differential batches are additional.

The Rust adapter evidence in join_549c1a covers the 443-file build.
It passed 534 stock cases and 25 supplemental probes, including the
normally ignored operand and origin runs in the stock count. The new
entry services are exercised separately in join_cli_app. These runs
do not establish a passing whole-crate check. The earlier parent
run was interrupted in params, and the 117 failures of the prior
broad params CLI run remain recorded separately.

## Joining e8e8008207 and Update 7

The compiler changed during tags. The 335a4d45 run reached 228 native
and 228 Wasm cases, 22 bypass probes and 76 fixed refusals, then the
identity guard rejected the result. No credit for the mixed run. The
first 3214567e full attempt stopped on a previously unlisted controls
color file. Six additional controls and diagnostics paths matched
already reviewed hashes. The joined design module now qualifies the
private publish helper as well as reuse. The native build accepted
524 files, with 30,536 approvals out of 47,734 sites. Standalone group
snapshots were left intact. The full rerun began with that join.

The earlier 451-file source snapshot passed both targets on 3214567e
with 26,194 approvals and 14,690 residual checks, three joined Wasm
calls, 143 record probes on all 647 fields, 50 service cases, 46
contract checks, 15 capacity cases and the combined 66 CLI tests
covering 662 Rust answers. That snapshot preceded the added immediate
diagnostic rollback assertion. See join_3214567e_first in evidence.json.
The shared runner now reacquires its Wasm return view after each call
because growth detaches the old byte view. The old runner produced
undefined after the traversal suite grew memory.

Each positive lead test invocation already names a single file.
With Update 7 the lead driver checks exit status, report version 2,
ok, all three arms, the exact complete entry, every test name and
its passed status. The explicit negative foundation replays still
require an actual named test failure. A synthetic missing path, an
invalidated entry, an empty suite and a shortened test list were all
rejected. No native timeout has been observed in a positive lead suite.

The shared_mutations_by_file section pins each edited service separately.
For the first seven services 253 of 280 faults were refused by direct
Wasm cases and 26 by isolated contract, short buffer or rollback cases.
Removing the early return after refused checked emission writes the
already absent pending ID back unchanged. The equivalent variant is in
mutation-survivors.tsv. The first messages rollback loop mutant timed
out on an empty arena. Checking the immediately preceding rejected ID
now catches that fault without a timeout. No unchanged file was selected
for a new kmutate sweep.

## Checked providers and the Update 7 join

The 526-file snapshot after e8e8008207 is in join_e8e8008207.
Verification, native release and Wasm release agreed on 30,556 Lean
approvals and 17,208 residual sites. All 143 record layouts with 647
fields passed both targets. The 19 services ran 61 parity and 61 Wasm
tests plus 65 contract refusals and 19 capacity cases. Three joined
Wasm calls and 66 CLI tests covering 662 Rust answers passed. The
foundation_3214567e run passed 111 parity and 111 Wasm tests with
three ABI probes, 19 bypass refusals and 58 fixed negative tests.

Later changes use contract-types lexical, inferred, checked,
checked_shapes and ternaries and contract-syntax document unchanged.
The consumer now associates authored nodes with a distinct ID per
use. A replacement keeps the old site. Failed outer inference can
keep typed child answers until the visitor exits. A duplicate answer
or wrong scope rolls back the import. These modules own storage and
lookups. Actual inference, checking and expansion still require their
producers. No additional Rust path has been promoted from these tests.

## Stage the base checker with its snapshots

The lead2336 aggregate passed tags and locales, then term could not
open ../../../base/refresh.py. Its snapshots were present. The lead
recipe omitted the helper. The corrected stage passed the library
driver with 13/13 base files matching snapshot 007, 1,405 of 3,029
Lean sites and 21,461 Wasm sites with 17,790 retries. This is a library
recheck. It supplies no new Rust integration claim. The previous
term evidence uses a different joined source. Term and navigation
still need per-file campaign reuse in their full drivers.

## 2026-12-16, CLI mapped sites

The pre-merge 536-file snapshot passed the import checks, 73 sibling
cases on each target, 66 CLI tests covering 662 Rust answers, three
joined Wasm probes and 30,989/48,613 Lean sites. That snapshot stopped
before publication of the sites lease. After the 03cc742837 merge the
first CLI stage stopped at `AssertionError: CL_TAGS_BAD`. The updated
design_rows provider already supplies the tag constant. The CLI stage
now uses that definition and leaves out the unneeded validator.
The design sibling also imports only the parameter policy it uses.

The standalone CLI package now stages five modules for the four
operations in EXPORTS.md. All 71 parity and 71 Wasm cases passed.
Of these, 23 are direct and 48 group 690 Rust answers. Sites adds
eight capture results, six written origin decisions and fourteen
region diagnostics. The region counts use u64 to retain Rust's wide
test inputs. Tags, rows, expressions and parameters retain all their
original vectors. The consumer retains source IDs even for two link
ordinals with identical token keys in separate designs.

The first sites sweep refused 35/40 directly. Invalid span and path
tests were missing. With wide region counts and the new tests, 38
were refused directly. The independent append and origin guards
refused both survivors. For the sixteen services in
shared_mutations_by_file the results total 640 seeded, 543 direct
refusals, 87 additional refusals and ten equivalent variants recorded
in mutation-survivors.tsv. The tests cover the published services.
They do not establish adoption in the downstream CLI.

## 557 production inputs after 03cc742837

The corrected pre-sites join is recorded in join_557_03cc.
The same source passed verification and both release builds at
31,809/50,072 Lean sites, with 18,263 residual. The 27 service
consumers passed 85 tests per target, 94 contract refusals and
27 capacity cases. The import probes passed for 143 records and
647 fields. Three joined Wasm calls and all 66 CLI consumer cases
passed. This snapshot precedes the additional sites and expression
visitor modules. No Rust suites ran in shared mode.

## 559 production inputs with the mapped CLI lease

Run `./check.sh adapter` on the 559-file snapshot before the
installer fix 7afde93724. Verification and both release builds
reported 31,865 of 50,207 sites certified and 18,342 residual.
On the three parity arms and on Wasm, the 28 service consumers
passed 88 tests, plus 96 contract refusals and 28 capacity probes.
The CLI passed 71 tests including the 690 Rust comparisons. The
import probes covered all 143 records and 647 fields. Three calls
through the joined Wasm passed. See join_559_sites in evidence.

The Python installer then failed with `ModuleNotFoundError: No module
named 'adapter'` in expressions. Exposing its import path uncovered
overlapping edits to code interning and to the function lookup used
by collections. The lead installer now keeps the expression projection
and uses the shared lookup and already installed interner. The stock
test manifest covers 105 inline tests and 282 external source files.
The retry uses the same combined K source, static library and Rust
ABI, with only the two lead installer files replaced in a fresh tree.

## Plan code and binding admission

[Admission](shared/admission.lsrk) uses the Plan owner's builder
for interning complete bodies and committing ordered bindings. It
keeps one index per live code pool. For sibling builds we compare
all 97 overlapping assembler declarations and 94 binding declarations
to the Plan records before importing them once. For the aggregate
we select the two builder operations and their dependencies and check
the common declarations against the existing library.

All five direct admission tests passed on three arms and on Wasm.
The fault driver checked the reserved handle and short storage. The
direct suite refused 38 of 40 mutations. The new guard checks the
code pool even when the fragment response is a refusal. One change
at the end of the code pool is equivalent because a binding needs a
nonempty body fitting in the remaining bytes. See mutation-survivors.tsv.
Across the 17 modules in shared_mutations_by_file the 680 seeds yielded
581 direct refusals, 88 more from the guards and 11 equivalent cases.
This count excludes earlier independent campaigns.

## Forma input publication

The four files in vendor/forma/shared were produced by Forma's
`python3 -B oracle/vendor.py DEST` at 03cc742837. Its types file
matches the existing vendored copy. The sibling design test uses
actual parsed sources, app priority, line bands and aliases, then
materializes the chosen probe and tests short storage. The final
duration response is a fixture. The checker still has to produce
real fold results in the lowering job. All three design cases passed
on the three parity arms and on Wasm.

### Installer retry on the 559-file build

I compared the old and new snapshot trees and the SHA-256 digests
of combined.lsrk, libcombined.a and combined_abi/combined.rs. Only
oracle/adapter/run.py and oracle/adapter/group_projections.py changed.
The retry passed 534 stock tests and 25 separate adapter probes.
The unmodified lower suite passed 205 and origin 177 including its
doctest. They reached 393 and 233 K bindings respectively. The other
suites passed 25 core-eval, 110 CLI library and 12 termination tests.
The separate ignored runs passed all three operand limits and both
origin sessions, including the 200 generated sessions. The receipt
retains the original installer failure and the successful retry in
join_559_sites. The original source SHA-256 begins 7adffaea77ec4669.
The later Plan admission operations were outside that library.

This measures the operations replaced by the adapters. Some providers,
outer visitors and Rust state remain. No group row changes status on
the strength of this integration check alone.

## One consumer of the four CLI interfaces

The [mapped consumer](oracle/cli_handoff.lsrk) exercises the private
handoff between a package parameter, its row and its sites lease.
The caller supplies the checked handle, token and spans, builder
reply and actual table lengths. An unfinished plan cannot publish
the sites. The published lease rejects a generation differing only
in the high word. The CLI helper sources are byte-identical to the
71-test build. The new suite in cli_handoff_3214567e passed 72
cases on each target, 24 direct and 48 groups of 690 Rust comparisons,
with 2,766/4,241 Lean sites certified on Wasm. These checks cover
the published interface. The live CLI still owns its call sites.

## 562 production inputs with Plan admission

The `./check.sh shared` snapshot at 864ba5b32c passed all 94 direct
tests in 29 service modules on the three parity arms and on Wasm,
97 guarded refusals, 29 capacity cases, 143 record probes for 647
fields and three joined Wasm calls. Its CLI suite was still the
71-test version. The 72-test consumer ran separately. Verification
and native and Wasm release builds all reported 31,912/50,298 Lean
sites with 18,386 residual. See join_562_admission.

The 562-file build has the same Rust ABI except for the Lean count
in the provenance comment. The two archives have different member
names and internal symbol IDs. I linked each archive in full with
an empty main and compared the stripped executables byte for byte.
Both had SHA-256 c39de94f397ef2a67e3dbdb2aba6e7d756829ad12b4e94d71096cc7c0d975627.
The two joined Wasm files also matched. This is a build comparison.
The Rust test receipt is for 559 files. The new private builder
operations have separate direct tests.

## Linking literal color rows

The kernel style bundle was generated unchanged at 03cc742837 with
`python3 -B shared/vendor.py DEST value scale shadows`. The first
consumer had an unparenthesized shift. After correction, the duplicate
base_Decimal definition prevented loading both modules. The staging
step compares both shared declarations with the vendored base fields
before importing them once in the generated sibling. The source copy
in vendor/kernel/style/linked.lsrk remains unchanged.

[The consumer](oracle/linked_style.lsrk) asks for a hover color, four
border sides and a malformed background color. It checks physical
IDs from the CLI against the atom planner and the kernel. A refusal
publishes no paint row. A successful result retains its authored bytes
even when the CSS renderer uses a different spelling. All three tests
passed on native, sanitizer, Pilot and Wasm, with 2,787 of 4,428
Wasm sites certified. See linked_style_3214567e. This tests the
handoff on literal colors after substitution. The Rust adapter still
uses the existing style service. The atoms/style.rs ledger stays
partial pending full checked expression and color integration.

## Lowering decisions and retained asset data, 2026-12-16

The 03cc742837 ledger still has 49 partial paths. The six new service
modules publish seven boundaries in descending waiting-line order after
the requests in NEEDS.md. They leave the group's adoption work and
all original claims unchanged. See EXPORTS.md for sibling imports.

| Module | Native parity and Wasm cases each | Contract refusals | Capacity cases | Wasm Lean | Mutations refused directly + additional | Equivalent |
|---|---:|---:|---:|---:|---:|---:|
| row_check | 6 | 4 | 1 | 62/70 | 37 + 3 | 0 |
| equality | 4 | 2 | 1 | 105/152 | 38 + 2 | 0 |
| component_names | 4 | 1 | 1 | 157/217 | 40 + 0 | 0 |
| asset_windows | 6 | 1 | 1 | 102/151 | 37 + 1 | 2 |
| asset_catalog | 4 | 2 | 1 | 72/100 | 37 + 3 | 0 |
| asset_read | 4 | 1 | 1 | 97/119 | 34 + 5 | 1 |

All 28 cases passed on each target. Each production module received 40
seeds. The failed-allocation and contract probes ran in separate Wasm
builds. All 240 seeds finished. The two window comparisons have identical
effects on the added equality case. Replaying all three possible sites
of the error-bound mutation in asset_read isolated the third. The
underlying assets reader rejects that same invalid class before state
changes. See mutation-survivors.tsv and the per-file hashes in
evidence.json. Earlier unchanged modules keep their own campaigns.

The row job uses the original design_rows service, including defer on
an unreadable ancestor and first error publication against physical
styles. The comparison job consumes the component projections and
retains a syntax equality request for each candidate pair. Package
membership and export checks use different inputs. The naming checks
include the component group's sixteen spelling vectors.

The asset index keeps distinct ordinal domains for bare names, SF
symbols, usage, refusal, targets and four font lookups. The window
reader can lend a selected subrange, a complete row prefix or a UTF-8
prefix. Its provider must retain the backing storage. The separate file
reader uses the actual assets descriptor protocol, records returned
page IDs in K and transfers the accumulated result only after close.
These module tests use deterministic provider replies. Live file and
builder integration, canonical name interning, font observations and
streaming consumers for wide assets remain with the corresponding
producers. The frozen 143-record schema is unchanged.

## Checked Plans and source-linked results, 2026-12-16

The 565-source join completed before the next group merge. It ran
108 cases from 32 shared modules on each target, 104 refusal and 32
capacity cases, 143 record layouts with 647 fields, 72 CLI cases
including 690 Rust answers, three linked style tests and three joined
Wasm calls. Verification and both releases certified 31,953 of 50,359
sites. See join_565_components in evidence.json. Two later attempts
at 568 and 580 inputs were interrupted during coordination. Neither
counts as a passing join.

The route, termination and parameter services now have direct evidence
in shared_mutations_by_file. The triplets below count direct refusals,
additional contract or capacity refusals, then equivalent changes.

| Service | Cases per target | Guard | Capacity | Results of 40 seeds |
|---|---:|---:|---:|---|
| route_lower | 4 | 1 | 1 | 36 / 3 / 1 |
| term_emit | 3 | 1 | 1 | 30 / 5 / 5 |
| param_ranges | 4 | 1 | 1 | 38 / 1 / 1 |

The route job calls the unmodified typed path expander. It needs the
original guard's resource names from syntax. The warning writer appends
site IDs, consecutive handler payloads, original spans and both message
strings as a batch. Written parameter probing keeps declaration errors
separate and orders new range and unit diagnostics by source location.
An early mutation in the probe scheduler stalled after a phase change.
The two transitions and tail rollback now have explicit iteration
bounds. The recorded version had zero timeouts.

At aa4e82d684 the assemblers share four records with Plan. The CLI
generator compares the declarations before importing them from
records.lsrk. The flat build uses one copy of each selected builder
declaration. Its nine shared helpers agreed after removing the leading
host annotation on the already exported version. The frozen lower
types and checked record files did not change. Both refreshed Plan
modules match the published sources byte for byte.

The new phase-13 implementation consumes a sealed checked file and
looks up each compiled expression by occurrence and lexical scope.
Temporary plans enter at shape declaration and skip application surface,
effects and selection. Both assertions and pages use the expression
group's actual assembler. The private code pool interns identical
bodies. The Plan owner validates the populated tables, flushes delayed
strings and encodes the refreshed loan. The byte offset is private
until the outer error merge, and a mapped result has to satisfy the
Plan table counts and region checks first.

Six fixtures passed native, ASan/UBSan, Pilot and release Wasm. Three
contract refusals and an injected short label write passed separately.
[The Rust vector producer](oracle/cli_bytes.rs) builds a delayed accent
theme value and a query parameter using the pinned PlanBuilder. Compile
the file against the same exact_plan rlib as the reference build. Its
stdout is [the wire ledger](oracle/cli_bytes.tsv). Web and terminal
give distinct surfaces. The two temporary plans have identical bytes,
since the two assertion sides reuse the same boolean body. In the
combined consumer oracle/cli_vectors.py inserts a byte comparison in
the successful test path before the private output arena goes away.
The Wasm development build matched all four byte strings in full.

These tests supply checked rows, shape completions and application
body replies. They establish the K result path and retry behavior.
They do not run the full checker, fold an arbitrary source or supply
the callbacks that populate every declaration, view and selection
program. No consumer file was promoted from these cases.

## Selection inputs and syntax comparisons

The new state history uses the unchanged styles source decision and
sites selection walk. The last occurrence of a longhand controls
output order. Each earlier contribution remains addressable, including
an earlier row in the same state. A compiler metric drops written
attribution while preserving an available selection. The new condition
precedes the inputs and the false branch numeric leaves move by the
number of true branch candidates. The standalone styles adapter still
builds the conditional expressions in Rust.

The syntax owner now supplies expanded.lsrk, document.lsrk and
equality.lsrk. The last module stages as syntax_equality.lsrk so
lower's existing equality.lsrk keeps its name. For every sealed thunk
cl_thunk_index computes the four public span coordinates from the
expression, ignoring the declaration span and the private occurrence.
The two index passes retain separate inline owners and use cs_expr_equal
on the selected expression pair. The first direct expectation grouped
one arm with the root. All three native arms rejected it. Reading the
Rust owner predicate and inspecting the resulting triples showed why
the arm needs its own class. The corrected four cases passed on all
targets. General use substitution and lifting are still syntax work.

| Service | Cases per target | Guard | Capacity | Direct / extra / equivalent |
|---|---:|---:|---:|---|
| cli_result | 6 | 3 | 1 | 36 / 2 / 2 |
| fold_sources | 4 | 1 | 1 | 37 / 1 / 2 |
| thunk_index | 4 | 1 | 1 | 34 / 4 / 2 |

The additional checks exercised each disjunction in the two builder
lines, a broken source chain, missing expression sites, distinct owner
arms, short buckets and an invalid document on a stale view. The 29
archived campaigns total 1,160 seeds, 1,015 direct and 118 additional
refusals and 27 equivalent changes. Each equivalence has a row in
mutation-survivors.tsv. No timeout occurred on those recorded inputs.

The first package with complete Plan wire vectors passed 78 cases per
target with 4,703 of 7,055 Wasm sites approved. CLI generation also
selects the exact module effect callback from sources and the selection
program from sites. These are existing production declarations. The
additional consuming tests use a Plan string pool and table replacement
and order a mapped winner, guard and input.

## Checked temporary plan comparison

The CLI package with effects and selection passed 80 cases on both
targets, with 5,885 of 8,555 Wasm sites approved. The [three additional
inputs](oracle/cli_checked.rs) parse, check and lower complete files with
contract-syntax, contract-types and contract-lower at fa6a2bcc. The route
comes from the empty pages case in contract/cli/tests/it/static_data_pages.rs.
The assertion cases distinguish a lone boolean from two different sides.
Each file also checks that the other compile operation returns no plan.
Compile the producer as a Rust 2024 binary against those three libraries
from a single release build and compare stdout to [the ledger](oracle/cli_checked.tsv).
Using a stale types library from a different build initially failed
with E0308 on the syntax File type. Relinking with the types dependency
of the lower build resolved it.

[The K consumer](oracle/cli_checked.lsrk) gets the literal tags,
kernel digest and compiler identity as inputs. It prepares the two
small tables, seals the checked file, emits the selected bodies,
checks both item ranges, finishes and encodes the builder and publishes
through phase 13 and the refusal merge. It compares the bytes only
after looking up the final result. The first release Wasm replay
matched 158, 161 and 161 bytes. The two sides of the second assertion
occupy separate ranges at offsets 0 and 3. The fixture constructs
the input leases directly. Parsing, type inference and arbitrary app
bodies remain outside this comparison.

At ec1291a434 all 83 consuming cases passed three-arm native parity
and release Wasm. Lean approved 5,897 of 8,588 Wasm sites. See
`cli_rust_lower_3214567e` in [the evidence](evidence.json) for the
case names, producer hashes, selected sibling hashes and full counts.
The checked lowerer comparisons are distinct from the four constructor
comparisons and the 690 group answers. The latest local merge remained
at aa4e82d684 with the same compiler, checker, delivery and filesystem
contracts. The path audit still covers all 186 files and the ledger
retains seven owner requests.

## Joining the checked builder and the asset projections

The first flattened 612-source check still marked ClCliBuild public
after hiding PlanError, which it contains by value. The static build
and verification both reported LSR0203 at line 13266. The verifier
reported 124 function cutpoint failures and a fail-closed count of
32,749/54,680. Its sibling and record cases had passed. In the
[flat join](oracle/join.py) the record now has the same private
visibility as PlanError. This removes one `pub` from the generated
source. The [public sibling](shared/cli_result.lsrk) is unchanged.
The fixed independent static build reached 34,404 of 54,680 sites.

The first Rust adapter using this archive had eight unresolved
references in the asset projections. I stopped its dependent
compilation after the lower compilation failed. The [combined
installer](oracle/adapter/group_projections.py) now copies
[the group's document adapter](assets/oracle/document.rs) just as
its own driver does. This and the module declaration in lib.rs
account for the entire overlay change. The input audit compared
105 inline tests and 282 external files. The retry uses the same
source, tool, ABI and archive hashes. The separate shared rerun and
the adapter build both produced combined.lsrk with SHA-256
`b7270a0d3827e0df88d6e61ef302f1f7de34305a4a133d0d73d8d2312e815b97`.

## 612-input verification at a1650ee834

The corrected `./check.sh shared` passed. Its 41 services ran 147 cases
on native O3, native ASan/UBSan, Pilot and release Wasm. They rejected
116 contract violations and 41 allocation or capacity faults. The
combined CLI consumer passed 83 cases and the linked style consumer
passed three per target. The 143 frozen records and 647 fields passed
import and access probes. The full verify, release static library and
release Wasm build each certified 34,404 of 54,680 sites. The remaining
20,276 keep runtime checks. Zero function cutpoint failures remained.
Three joined Wasm calls passed.

The independent static build used the same assemble and import_records
steps and the same release flags and generated ABI as the shared check.
The source, archive and Rust binding hashes match. With this archive
`python3 -B oracle/adapter/run.py` in the scratch output directory
passed the following stock tests.

| Suite | Passed | K bindings reached |
|---|---:|---:|
| contract-lower | 205 | 412 |
| exact-engine-origin | 177 | 249 |
| exact-core-eval | 25 | 103 |
| contract library | 110 | 408 |
| termination_coverage | 12 | 198 |
| operand_limits, explicitly rerun | 3 | 167 |
| origin_model sessions, explicitly rerun | 2 | 176 |

The default runs ignored the last five cases. The stock total of 534
counts their explicit runs once. Another 25 probes passed. See
`join_612_checked` and `adapter_612_checked` in [the evidence](evidence.json).
Each installed adapter still covers only its listed K operations.
[The outstanding requests](NEEDS.md), group-specific adoption and the
incomplete all-groups run prevent a whole-crate claim. The earlier broad
params CLI comparison with 117 failures is separate from the passing
library and termination tests. The 186-row audit and the seven partial
style rows retain their prior rungs.

## Production build mode and independent measurements

The fleet's clean run at aa4e82d684f rejected `./check.sh build` as
an unknown argument. The new [driver](oracle/build.py) stages the
frozen types and complete production assembly before running two
release commands with Lean. It shares the compiler options with
[the combined check](oracle/groups.py). It skips the separate verify,
ABI generation, tests and Rust setup. The first local archive attempt
used a subdirectory prefix twice and staged no check.sh. Using the
repository root for the archive corrected the path.

| Snapshot | Inputs | Compiler cache | Time | Peak RSS (KiB) | Lean on both targets |
|---|---:|---|---:|---:|---:|
| 2b15bddab0 tracked archive | 612 | Empty | 258.64 s | 1,494,624 | 34,404/54,680 |
| 2b15bddab0 clean clone | 612 | Warm native | 166.54 s | 1,492,672 | 34,404/54,680 |
| bbd765a851 clean clone | 614 | Empty | 262.84 s | 1,500,200 | 34,455/54,831 |

For each local clone I checked out aa4e82d684f and fast-forwarded to
the lane commit. The tree was clean before and after each build. Both
cold runs used an empty cache, no Rust tree setting, and disabled
Cargo, rustc, rustdoc and Node. The 612-source artifacts match between
the two runs. The 614-source list adds the folded index and Forma's
folding module. All 26 groups with production files are present.
The elements and entry directories had yet to land. See
`fleet_build_3214567e` in [the evidence](evidence.json) for the source
and output hashes. Three separate failure probes confirmed a nonzero
exit and no success manifest on native failure, missing native output
and Wasm failure. No compiler substitute contributed to the timings.

## Finished parameter probe lookup

[The parameter index](shared/param_folded.lsrk) uses the frozen
ClFolded fields to split token and icon buckets. It reads a completed
probe from Forma, preserves the first row for each name and tuple,
and exposes the original numeric bits and CSS by byte offset. The
override index retains the first written span by reverse insertion.
A separate written value takes precedence over that span and restores
range checking. These operations replace the maps and range-site
decision in Folded::new and folded_in. Materialized design checking
remains with Forma. No consumer row has been promoted.

Three focused cases passed three-arm parity and release Wasm. They
include direct comparison to forma_folds_find, two tuples, duplicate
spelling, an icon with the same name, a negative zero, a refused
probe and visibility before and after sealing. The fault consumer
rejected the reserved span and a short table. A single-job 40-fault
sweep used the direct dev Wasm replay for `--fast`, followed by the
fault consumer on survivors. The first 35 were rejected directly.
The additional collision and malformed row cases rejected four of
the remaining five on replay. The remaining equivalent is recorded
in [the ledger](mutation-survivors.tsv). Across 30 recorded campaigns
the totals are 1,200 seeds, 1,050 direct refusals, 122 additional
refusals and 28 equivalents with no timeouts.

## 614-input shared check

A separate `./check.sh shared` at 145559d91e passed 150 sibling
cases across 42 modules on the three parity arms and release Wasm.
The 117 contract refusals, 42 capacity probes, 83 CLI and three linked
style cases per target, 143 record probes for 647 fields and three
joined Wasm calls passed. Verification, the native archive and Wasm
each certified 34,455 of 54,831 sites, leaving 20,376 runtime checks.
The frozen types, complete source, native archive and Wasm module
are byte-identical to the cold production build. See
`join_614_checked` in [the evidence](evidence.json). The 534 stock
tests and 25 additional Rust probes above apply to the 612-input
build. The newer shared check runs no Rust suites.

The 04:22 and 04:38 UTC fetches were current at aa4e82d684f.
The compiler, checker, host contracts and frozen record file remained
unchanged. The ledger contains 42 published and 12 adopted operations
and 27 open requests. All seven external requests remain.

## Build mode on the integration snapshot alone

A fresh local clone at aa4e82d684f with only 2b15bddab0 applied
passed `./check.sh build` on 589 production inputs in 263.06 s.
The peak was 1,409,152 KiB RSS. Each release target certified 32,882
of 52,222 sites with Lean, retaining 19,340 checks. This run used an
empty cache, no Rust tree or Cargo target variables and disabled
Cargo, rustc, rustdoc and Node. The checkout stayed clean. The only
outputs in the scratch directory were the staged pair of K files,
native archive, Wasm module and receipt. Independent reassembly
matched the recorded paths and source, and all four hashes matched.
See `fleet-aa4-build` in [the evidence](evidence.json). The additional
25 inputs in the earlier lane measurement are absent from this base.

## File tokens on 3214567e

[The token file](shared/file_tokens.lsrk) uses the params ordinal
selection, original syntax span coordinates, Forma kind spelling,
tags expansion and kernel style admission. Four tests passed on
native, ASan/UBSan, Pilot and release Wasm. They exercise the name
loan through a real rewrite and diagnostic, reused and mismatched
fold lengths, state-prefixed special rows, mixed physical kinds,
duplicate literals, a wrapping collision and stale leases.
The Wasm contract and capacity checks cover the reserved handle,
truncated loans, allocation failure and rollback before publication.

Of 40 mutations, 31 failed the fast Wasm cases, four more failed the
full stage, and four of five survivors failed the new boundary cases.
The sole [equivalence](mutation-survivors.tsv) has the same result at
the end of a cell slice. The 31 recorded campaigns now total 1,240
seeds, 1,085 initial and 126 additional refusals, 29 equivalents and
no timeouts. Results describe their own recorded inputs. No group
coverage was promoted on the strength of the shared tests.

A clean clone with the lane changes through acbf973a45 passed
`./check.sh build` on all 615 inputs in 235.07 s, peak 1,498,636 KiB
RSS. Both release builds certified 34,493 of 54,914 sites with Lean.
Their remaining 20,421 checks stay live. The latest fetch at 04:59 UTC
was unchanged at aa4e82d684f.

## Element attribute callback on 3214567e

The [writer](shared/element_attrs.lsrk) now enumerates Element attributes
in view order. The callback keeps local ordinals, spans, approved edits
and fallback names until publication. Refusals discard proposals.
Publication updates a copy of the entries and retains the original
document. The fixture shares expressions across duplicate attributes,
walks through a component use to its children, and releases a checked
loan before one failed publication. It checks alias conflicts and
rollback after a malformed fallback. The params group owns the
expression rewrite and has to pass replacement Attr nodes to the writer.

Four direct cases passed native, ASan/UBSan, Pilot and release Wasm,
plus the reserved ordinal and capacity probes. The mutation campaign
used one job and stopped at 40 faults. The fast cases rejected 30.
The ten remaining variants failed the additional guards. Across 32
campaigns there are 1,280 seeds, 1,115 initial and 136 additional
refusals, 29 equivalents and no timeouts. Each result applies to its
recorded source and compiler. The three recent publications bring
the ledger to 45 published, 12 adopted and 24 open requests across
81 entries. File coverage and group states are unchanged.

## Joined production build on 616 inputs

A clean local integration clone fast-forwarded through 5546229b70
passed `./check.sh build` on all 616 sources in 247.99 s from a cold
cache. Peak RSS was 1,500,872 KiB. Both targets certified 34,514 of
54,954 sites, retaining 20,440 runtime checks. Source reconstruction
and the four recorded hashes matched. A separate Node invocation
passed three calls against the production Wasm. See `fleet-616` and
`joined_smoke_616` in [the evidence](evidence.json).

The [mutation input manifest](oracle/mutation-inputs.tsv) covers
the three recent services. The shared driver follows their imports
and compares all 26 identities, including the generated params and
token_ops siblings. A changed token_ops in a private copy correctly
failed verification. The initial campaigns rejected 96 mutations in
their fast stages. With the final fault runner, the same staged K
and three successful controls, 22 of the other 24 variants failed.
Two were the documented equivalents. No unchanged file was swept
again. These 24 replays are included in the original totals.

## Shared and combined validation

The `./check.sh shared` run on 615 inputs passed 154 cases across
43 modules per target, 118 contract refusals, 43 capacity probes,
83 CLI cases and three linked style cases per target. The CLI
consumer included 690 Rust comparisons, four Plan wire comparisons
and three checked lower outputs. All 143 record layouts with 647
fields passed on the three parity arms and Wasm. Three calls against
the joined module passed. The verifier and both builds agreed on
34,493 of 54,914 Lean sites with zero function cutpoint failures.
The four production hashes matched the independent cold build.

The 616-input source adds only shared/element_attrs.lsrk. The
eight direct tests for file_tokens and element_attrs all passed
together in a fresh staging directory, with two complete entries
in the compiler's JSON test report. Both consumers also passed
their separate release Wasm runs. The aggregate 615-input report
predates the writer. The 534 stock tests and 25 Rust probes remain
evidence for the earlier 612-input adapter.

## Joining the 9103dc16d5 groups

The first 639-input production join after the merge failed LSR0102
on plan_builder_empty, plan_builder_new, plan_bindings_of,
ks_scale_lookup, ks_style_value_new, ks_style_value_set and
ks_style_validate. The collections helper added the Plan declarations
and a private API sibling. Its original imports failed LSR0202 and
LSR0203 for ks_scale_column and ks_scale_evaluate. The params source
already defines them. The root now compares all 85 declarations in
the original dependency sets before keeping the params definitions.
The first native build then passed. Wasm refused an exported
forma_materialize with arena arguments. Keep that helper and
forma_probe_fold private in the assembled module. Asset builder
sources use their own group's projection and the parent supplies
the Plan rows, tables and component operations.

At 38ddf6731b the resulting clean 645-input build took 262.86 seconds
and peaked at 1,611,916 KiB RSS. The fresh local clone started at
9103dc16d5 and fast-forwarded to the lead fixes. Cargo, rustc, rustdoc
and Node were disabled. Native reported zero cache hits for the three
modules. Both targets approved 38,941 of 61,819 sites. The standalone
driver left only the three staged K sources, two outputs and manifest.
Independent assembly matched the ordered input list and all five
hashes. The separate Wasm smoke passed all three calls. This evidence
predates the additional Plan roots and the pool.

The shared manifest caught a reordered token_ops dependency. Keeping
the schema helper in the original styles dependency order restored
all 26 identities. The direct shared control-role test then failed
on all three arms. It still supplied a seven-word element to the new
eight-word reader. The updated case covers the exclusive end of the
positional range and a malformed range. It passed all three arms,
release Wasm and the guard and rollback probes.

## Shared theme spellings

The new pool uses a five-word metadata row per distinct UTF-8 string.
Bucket heads share the fifth word of the first power-of-two prefix.
Rebuilding the chains at each doubling preserves the original IDs.
The index compares bytes after checking the hash and length. The
strings cb628ab1a7e and 14e1f45a694 both have low FNV word 8aa33d21.
The tests keep both reachable through several resizes. Invalid UTF-8,
a stale generation and a short destination leave prior data intact.
The direct theme consumer resolves a role, reads the constant default
and distinguishes a tuple. Graphics still owns wiring this to svg.rs.

Four cases passed on the three parity arms and release Wasm. One
reserved ID trapped and two interrupted additions preserved the prior
row. The one-job sweep used the direct dev Wasm vectors first. They
refused 29 of 40 changes. The capacity and contract checks caught two
more. Nine targeted replays after adding boundary and damaged-directory
probes caught the remaining nine. The capacity probe substitutes a
virtual metadata length and stops before touching that address.
It exercises the last five-word allocation without allocating 16 GiB.
The guard observes a self-link at the back edge so a faulty walk cannot
spin indefinitely. All 31 staged mutation input identities match.

## Parameter source callbacks

At a2160accd3 the consumer uses indexed syntax occurrences and the
existing params actions. It maps a source branch to a half-open range
and dispatches one text visit with a checked generation, component,
template flags and original span. It selects the scanner, token names
and scope formatter from params for sibling builds. Both the explicit
empty identity and the unqualified component identity have fixed
expected bytes. The view and all-reads modes differ for URLs.

Four cases passed on all three native and interpreter arms and release
Wasm. The refusal stage caught a reserved handle and two interrupted
appends. Thirty of forty seeded changes failed the direct Wasm cases.
The second stage caught five with malformed input and a further two
with a nested branch pointing at itself. The three equivalent edits
are in mutation-survivors.tsv. The combined manifest matches 37
identities and rejects a deliberately altered generated token module.
The group still supplies the expanded argument mapping, authored
syntax lease and expression edges. The isolated occurrence fixtures
establish the callback semantics only. No Rust row advances.

## Selection and publication of collection diagnostics

At 8ec02a7f68 a pending ClCollectionArgs keeps a packed refusal,
generation, axis and both key classes. The K writer selects the
container, key or authored attribute before rendering. It sends
edge wording to vocabulary and all other wording to collections.
It then commits the original span and UTF-8 bytes with the shared
message store. Retrying an interrupted write is safe. A consumed
code cannot emit twice.

Three cases passed on the three parity arms and release Wasm. They
cover the 34 adapter IDs, five span fields and origin, a real check
on a non-list edge and malformed input. The first isolated attempt
hit LSR0203 for duplicate base text exports and LSR1005 for arena
construction inside a test loop. The direct projection keeps base
helpers private and allocates one pair of arenas per case in a helper.
The reserved code and failed store checks passed. The one-job sweep
refused 37 changes with the fast Wasm vectors and two with the full
stage. A non-final attribute with different spelling and span caught
the last one. The manifest now checks 42 identities. None of these
cases is evidence of a complete collection job in K.

## Joining the checked builder and live element targets

The full shared run with 646 inputs linked the group selectors and
the real Plan builder. Its 45 siblings passed 162 cases per arm,
120 reserved values and 45 capacity cases. All 83 CLI and three
linked style cases passed on all four arms. The CLI comparison
included 690 Rust answers, four Plan wire cases and three checked
lowering calls. The frozen import visited 143 records and 647 fields.
All five production files, including the archive and Wasm, matched
an independent cold build. The separate verify of the combined unit
covered 36,988 of 58,804 sites. Both release builds also counted
the kernel API, reporting 39,076 of 62,004.

Integration 31a620780c did not include the build driver. Clean clones
at this base fast-forwarded to 5c289226fb and c7c7e6e848 passed the
648 and 649 input builds in 523.63 and 489.55 seconds respectively.
Both used fresh cache directories with Rust tools and Node disabled.
The latter used 1,618,700 KiB maximum RSS. Both targets approved
39,156 of 62,132 sites on that run. Three exported calls passed
separately after the manifest and binaries were checked.

The active element test at c7c7e6e848 borrows pool entries for control
and tag, enters a child on the same builder, refuses the old choice,
then restores the parent. Three tests passed on all four arms.
The one-job sweep refused 24 changes with direct Wasm cases and
two more with allocation probes. Fourteen surviving changes failed
after adding mismatched frame lengths, wrong builder, malformed
names, early attribute dispatch, an empty reset, undersized event storage,
stale selection and a non-text input placeholder. No record changed.

## Projecting layout and style host inputs

At 02eb692c73 the sealed component walk links the group's original
Rows::all and the assets origin and description writers. The input
uses separate design and tags expressions joined by attribute ID.
Three cases per arm checked an SVG root with a conditional and a
following box, duplicate matching classes, attribute provenance,
origin order and exact output capacities. The direct import and
capacity checks passed. The one-job sweep refused 30 changes with
Wasm cases, one at the guard stage and seven with extra probes.
The two remaining changes to the private copy routine preserve the
result for all validated attribute IDs. See mutation-survivors.tsv.
The input audit checked 51 identities including the view dependency
and rejected a changed token selector. The walk still needs the
caller's checked file, spans and expression leases. The slot filter
has different precedence and remains a separate operation. Neither
this projection nor the isolated target tests advance a Rust row.

## Jobs, bindings and diagnostic providers at 31a620780c

The adapter run using the 646-input archive passed 534 stock tests
and 25 extra probes. It included 205 lower tests, 177 in the origin
dependent, 25 in evaluation, 110 CLI library tests, 12 termination
tests and five explicit runs of ignored cases. The initial sparse
checkout omitted the syntax codec. Using the full tree fixed the
installer. The run did not exercise the later shared services.

The next shared run included 651 inputs. It exercised the origin
lookup and named write callbacks with a checked file lease. The
50 sibling services passed 178 cases per arm, 127 reserved or
out-of-domain inputs and 50 capacity checks. All 143 record layouts
and 647 fields passed again, plus the 83 CLI and three linked style
tests, 690 Rust comparisons, four Plan wire cases and three checked
calls. The three joined Wasm calls passed. The main module proved
37,154 of 59,107 sites. Both release builds certified 39,242 of
62,307 with the API. The three K sources, archive and Wasm matched
an independent cold build at 7037607d8b. That build took 304.86 s.

The dataset writer uses PlanAsm to publish NativeProps. The first
flat build kept the writer public while enclosing a private PlanAsm
and failed LSR0203. The assembler now gives the enclosing record
matching visibility. The sibling interface stays public. The test
that stages the two data attributes needed a bounded loop with an
early break to pass the Lean cutpoint check. The 652-input cold
build took 246.76 s. Both targets certified 39,273 of 62,343 sites.
Three cases per arm, three contract refusals, one capacity check
and all 40 seeded changes passed their checks.

The hint provider compares eight vocabulary messages byte for byte
with the pin's vocab::refusal. It also checks tag selection, class
diagnostics and the migration precedence. The guard adds a ninth
message for style, corrupt request flags, missing diagnostic IDs
and migration target boundaries. Three cases per arm and all 40
mutations passed their checks, seven after adding those probes.
The 653-input cold build at 768a52aada took 222.67 s. Both targets
certified 39,296 of 62,378 sites. All these builds disabled Rust and
Node and ran the three Wasm calls separately after verification.
The snapshots include lane commits on top of the integration base.

## Clean production builds over 31a620780c

The integration tip at the time still lacks build mode. The local
recipe check isolated only check.sh and oracle/{build,groups,join,shared}.py
from 231b9125f9 on a fresh checkout of that tip. The K diff was
empty. Command lookup for cargo, rustc, rustdoc and node went to
/bin/false. LANE_ROOT, RUST_TREE, KPORT and CARGO_TARGET_DIR were
unset, with a new cache and TMPDIR for the run. The two Lean builds
took 390.51 s together for 653 inputs and peaked at 1,631,260 KiB.
They certified 39,533 of 62,603 sites. The clone remained clean.
Manifest verification reconstructed all inputs and compared the
five hashes. Three Wasm calls passed separately. The scratch commit
ID in the receipt identifies this local experiment only.

On this branch the scale job validates column tuples and runs the
kernel evaluator. The Rust pin supplied seven expressions. An
imported precondition using a nested generation gave LSR0203.
A runtime check keeps both generations explicit. The Wasm fixture
bounds its loop at five and stops at the actual count. The frame name
pass registers the Plan keyframes and checks duplicate definitions.
The timing visitor handles quoted and pending template bytes, loans
the rewritten attributes and publishes ClMotionSite rows. A staged
comment moved when the frame module was first added. The mutation
manifest detected the change and a stable module order restored
the previous dependency bytes.

The dataset projection includes the vocabulary motion provider.
Of 203 declarations, 70 were new or needed their own names. svg_trim
and num_utf8 have different private implementations. The nine native
ABI cases cover transition, gesture and shadow answers. The rebuilt
archive with ABI files matched the production archive byte for byte.
The atom job now keeps measures in one arena and checks paint,
generation and source. Short output, a failed push and stale handles
leave the previous span, paint and measure rows readable.

| K inputs | Seconds cold | Peak KiB | Lean sites |
|---:|---:|---:|---:|
| 654 | 215.96 | 1,637,012 | 39,337 / 62,441 |
| 655 | 347.09 | 1,632,168 | 39,360 / 62,488 |
| 656 | 388.37 | 1,633,128 | 39,380 / 62,561 |
| 667 | 393.79 | 1,651,064 | 39,949 / 63,405 |
| 668 | 337.29 | 1,660,824 | 39,970 / 63,430 |

## Vocabulary and editor operations

The pinned build script produced seven declarations in 17,461 bytes.
The new K renderer takes the original tags.rs and the same schema
image as the vocabulary scanner. A generated native binding compared
every byte, a one-byte shortage and the exact-size retry. A second
tags.rs with four tiny matches, including an empty candidate list,
gave 7,734 bytes in both Rust build profiles. All three K tests passed
on the three native arms and release Wasm. They cover output, a
complete editor pass and the four failure paths. A forced failure
on the second diagnostic preserved the old prefix. The owner still
supplies live source, file, typed program, analysis and Plan handles.

The first image loop used the missing row as its only useful bound.
One changed check timed out. Use the actual schema row counts and a
three-host maximum per authored host now. The second sweep refused
36 changes, plus one with a DEL spelling. The last three retain the
same result on the pinned schema. Across 45 current shared sweeps
there were 1,800 seeds, 1,542 initial refusals, 218 on replay, 40
equivalent and no timeouts. The previous timeout is excluded from
that replacement total. The mutation manifest checks 89 identities.

## Dependency audit at 31a620780c

A second review of the producers' export tables found four requests
whose K implementations had already landed. The component lookup
module passed three cases with the same lexical, checked and inferred
modules. The theme provider passed eight. All 217 resolve declarations
are also in the collection kernel bundle. The Forma vendor command
reproduced the existing parser, design, folding and materialization
sources. Its probe tests passed 32 cases with the materialized rows
and checker. The Plan suite generated by the four owner Rust fixtures
passed 57 cases, including envelope projection, short storage and
origin order. All 100 checks covered native, sanitizer, Pilot and
release Wasm. These are provider checks. Each group must still supply
its real generation and consume the resulting handles before it can
claim the full row.

The three Plan save roots reached 626 declarations, with 465 in the
parent already. All overlaps matched after accounting for visibility,
export attributes and comments. Of 734 Forma declarations, 346 were
already named. motion_math_exp, motion_math_expm1, motion_spring_basis
and num_utf8 differ. The join renames those four and every shared
caller that depends on one. This keeps 26 helpers local to the Forma
implementation. The unchanged generated forma_probe_kernel.lsrk keeps
the final blank line emitted by the owner's vendor script.

## Source expansion and guard names

At 0648ddcc66 the 673-input library included the checked component
lookup, Plan collection codec and Forma probe. It took 352.71 s to
build cold and peaked at 1,880,704 KiB. Lean certified 43,856 of
71,070 sites for both targets. The previous 668-input shared run
passed 196 tests in 56 modules on each target, 141 contract guards,
56 storage tests, 143 records and the CLI, style, dataset and joined
probes. All five outputs matched the cold library.

For syntax I kept the document, equality and expanded siblings
already used by lower. The newer document schema adds serialized
expansion rows. The live view uses its own arenas. The owner's
source-vendor.py produced the grammar and source reader. The source
suite ran 14 cases through Native, ASan/UBSan and Pilot and certified
8,394 of 12,899 sites on both release targets. The Wasm probes
covered 459 Rust projections, six refusal and component checks,
six source expansions, 14 expanded operands, six ordered refusals,
16 action hygiene cases and seven region visits. The 514 native
results matched the complete Wasm buffers.

The first flat join found two different CsAmbiguous records.
The syntax consumer needs only cs_call_host from calls.lsrk.
Keep the other declarations in that sibling out of the flat join.
The complete expand_views.lsrk and the host classifier bring the
library to 675 inputs. The cold run at ac9d3ac52d took 315.80 s
and 1,897,636 KiB. Both targets certified 44,049 of 71,751 sites.
The unsupported expansion cases in NEEDS.md still require the owner.

The normalizer's guard reader operates on graph offsets. Its input
translator cs_norm_read creates a row-to-offset list at the initial
bump cursor. Lower now looks up the original expression in that list,
calls cs_guard_root_resources and writes the sorted names as opaque
attributes for cl_routes_guard_row. Admission rechecks the file and
expression kinds, the generation and revision, the exact backing
prefixes and the document index. The test passed the names directly
to the group operation, which selected Plan positions 0 and 2 and
the pending and hold fields. A duplicate available name did not
produce another position.

The guard vectors use a 117-row file produced by cs_source_read.
The Rust pin returned z for a and b in a derive cycle, p and z
for a repeated reference and an empty list for the unknown name.
Three tests passed on all four arms. The first development Wasm
fixture exceeded its stack limit with a 79,856-byte frame. A
2,304-word workspace covers the full file, including the final
name list. Reducing the fixture loan left the production allocation
policy and all cases unchanged.

The guard campaign initially caught 29 of 40 mutations. Replays
added five refusals. Of the six equivalences, one comparison could
refer to either of two positions. Both were replayed and the result
is counted conservatively. Through this file the 46 shared campaigns
cover 1,840 seeds, 1,571 initial refusals, 223 additional refusals,
46 equivalents and zero timeouts. The fixture and guard results are
separate from the groups' file-level status and the stock adapter.

## Verifying the foundation mutations on 3214567e

The archived foundation directory retained all 58 individual K inputs
and the matching three-arm logs. Each log has a failing named test and
a matching failed-test count. Both binary hashes and both pins matched.
The earlier wrapper predates build mode and the join has since gained
more shared services. I rebuilt every mutant from the current wrapper
and required byte equality with its old input, including the selected
vector replay, before recording the named refusal and log digest. The
staged record file and generated Rust vectors also matched. The
[manifest](oracle/foundation-refusals.json) fingerprints the current
generator, driver, all K inputs including base, vectors and binaries.
A changed compiler digest, source or fault each required new evidence.

The fresh foundation run passed 111 cases on the three parity arms,
111 Wasm cases, three ABI calls, one million generated inputs per text
entry, 499,968 ill-formed byte cases and 19 bypass checks. It verified
all 58 prior refusals and generated zero new mutants. The scratch
manifest exactly matched the committed one. Lean certified 306 of
458 sites in the main unit.

The optional random audits now take explicit changed file stems. The
fast stage uses the existing declaration selector and the numbered
Rust vector blocks. For atom_store, selecting the reachable functions
reduced the development Wasm build from 27.17 s to 2.32 s on this
machine. The unchanged controls passed all six foundation fixture
combinations and all 67 style combinations. The runs executed 201
and 2,689 Wasm tests respectively, with overlap. The original full
stages also passed 20 operand tests on three arms and 90 atom-store
family and boundary tests on Wasm. No K or vector changed for these
scripts, so no random sweep was repeated.

## Cold build with guard resources

The 673-input shared run verified 41,768 of 67,870 sites in the
main module and passed 199 cases per arm, 142 contract refusals
and 57 capacity probes. All five staged and output hashes matched
the independent production build.

The clean clone for aba0403a40 started at integration 31a620780c
and fast-forwarded to the lead revision. Its manifest covered 502
production files outside vendor trees, including all 26 landed group
directories, plus 182 vendored files. The remaining 36 non-test
files outside vendor and oracle trees are reproducers. The cold
production run took 355.87 s with 1,908,784 KiB peak memory. Native
and Wasm certified 44,251 of 72,086 sites each, with checks retained
at the other 27,835 sites. That interval excludes tests and Rust.
Node and Rust tools were disabled. Three Wasm calls passed separately.

Six independent failure probes injected a nonzero compiler exit, a
missing output or an empty output at each target. Each returned 1
with no build.json. Only the three Wasm cases reached the second
compiler call. The probes did not count toward build successes.

The independent shared run matched the ordered list of 684 unique
inputs, all three staged K source hashes, the native archive and the
Wasm binary. Main-module verification certified 42,163 of 68,886
sites. Its scope excludes the separately built API. The 58 shared
modules passed 202 cases per arm, 144 contract refusals and 58
capacity checks. All 143 record layouts with 647 fields passed.
The 83 CLI tests and three linked style cases passed on each arm.
The CLI compared 690 Rust answers, four Plan wires and three checked
lowerings. Nine native dataset probes and three joined Wasm calls
also passed.

The adapter used the clean clone's K sources and compiler cache to
emit its ABI. The archive matched the cold build before any Rust
suite ran. The generated Rust ABI and archive matched the separate
shared run as well. The stock runs passed 205 lower tests, 177
origin tests, 25 core-eval tests, 110 CLI library tests and 12
termination tests. Three operand-limit and two origin-session cases
ran separately with the ignored selection. These total 534 stock
tests, plus 25 supplemental probes. Lower and origin recorded 425
and 252 distinct bindings respectively. The stock adapter still
uses Rust for unported operations.

### Remaining work at 31a620780c

The aggregate covers 186 Rust paths. The strongest recorded rung
is 3 on 154 files, 2 on 16, 1 on one and 0 on 15. Of these, 113
are complete, 47 partial, 11 replayed and 15 untouched. Entry and
elements have no group ledgers on this tip. Three collection test
files also lack complete replays. The syntax owner still needs to
extend checked expansion to the cases in [NEEDS.md](NEEDS.md).
The groups must connect the published operations to live visits,
builders and selection. Seven style rows still use external services,
including expression constructors and typing.

The earlier all-group check remains incomplete. The broader CLI
comparison had 117 failures on each side, with 116 shared by name.
The two timing limits differed between runs. The separate CLI
library result above covers a smaller suite. Continue shipping Rust.

## Fleet reproduction at 9103dc16d5

The clean integration checkout printed the last base 007 audit line,
the usage that omits build and exit 1. Its lower tree is identical
to that of 31a620780c. The fleet needs the lead's entry point and
the dependency join for the new group sources. The first entry
point commit by itself predates those dependencies.

Two independent clones started at the measured revision. The first
fast-forwarded to efb5cc9495. The second took only the build scripts
for that revision, with the original K, Rust, fixtures and groups.
The five files were check.sh, oracle/build.py, oracle/check.py,
oracle/groups.py and oracle/shared.py. The last two select the Plan
builder declarations and link the existing kernel style, asset and
motion dependencies.

| Change to the clone | K inputs | Cold seconds | Peak KiB | Certified per target |
|---|---:|---:|---:|---:|
| Full lead revision | 684 | 277.33 | 1,924,964 | 44,251 / 72,086 |
| Build scripts only | 653 | 240.94 | 1,635,152 | 39,533 / 62,603 |

Both runs of `./check.sh build` compiled the native archive and
wasm32 module with Lean and no test driver. Cargo, rustc, rustdoc
and Node were instrumented to record any invocation and exit 95.
None ran. Both working trees stayed clean. The ordered paths and
hashes for all three staged sources and both outputs matched the
respective earlier cold runs. See steer910-full and steer910-recipe
in [evidence.json](evidence.json). Six separately injected failures
of the script-only version exited 1 without a success manifest.

The historical shared check listed the dataset commands twice and
omitted the final Node call in its report. The execution log had the
correct order. The driver now records commands as it runs them. A
separate replay with the identical archive, ABI and Wasm captured
seven commands and passed all 143 native and portable record cases,
nine dataset checks and three joined Wasm calls.

## Coordinator build at 2eb275736a

The coordinator's branch now contains the build driver. I cloned that
branch locally, checked the full commit and a clean index, chose an
empty cache, unset LANE_ROOT, RUST_TREE, KPORT and CARGO_TARGET_DIR
and put failing Cargo, rustc, rustdoc and Node probes first on PATH.
`./check.sh build` completed in 334.40 seconds at a peak of 1,961,748
KiB. Native and freestanding Wasm each certified 45,181 of 73,485
sites. The tree stayed clean and no probe ran. I verified all five
artifact hashes, all 720 distinct paths and participation by every
group. A separate invocation passed three calls against the resulting
Wasm. The measured command contains no tests. See fleet-2eb in
[evidence.json](evidence.json).

### Testing group interfaces

The first shared run stopped when the staged predicates and scale
helpers changed. The scale difference was a comment beyond the final
declaration. The guard now validates the predicate offset and length
directly. The additional test covers the maximum end, overflow and
duplicate handling. The replacement 40-fault sweep rejected 28 on
the fast stage and six on replay. Six were equivalent. The next run
found a stale PlanCode import in the isolated route module. Removing
it passed all four three-way tests. Joining the syntax provider then
added one empty line in the extracted guard helper. Normalizing the
terminal separator restored the exact checked module and the 93
mutation identities.

The termination driver now reads prior mutation counts before writing
its external report. Its staged archive is retained as input. The
parent still requires a changed external stamp and matching source
and compiler hashes. A focused check rejected an unchanged stamp and
an altered source. The nine term ledger entries are complete or
replayed on their recorded pins. This does not upgrade the whole job.

### Expansion producer

I ran the syntax owner's shared/source-check.sh at this integration
revision. Fifty native, sanitizer and Pilot cases passed. All 2,385
native and Wasm projections matched, including 138 instance and thunk
tables, 51 prepared derive tables, 22 action roots with ordered cycle
errors and 17 checked and hygienic graphs compared with Rust. These
are provider results. Lower still needs the live caller.

The unchanged outputs of shared/action-vendor.py supply expand_views,
derive, action_roots and action_kernel. The existing expanded and
calls modules match the generator. The earlier document snapshot
supplies the same lease and live arena operations used by these
modules. It does not expose the newer serialized declaration tags.
The assembly compares every repeated syntax declaration after
normalizing visibility and standalone comments. A differing body is
an error. Keep one copy of each identical helper private in the join.

At 6af607bf61 the entire lower tree in the integration branch still
matched 2eb275736a. The cold build after importing the syntax producer
used 723 inputs. Both targets certified 46,035 of 75,952 sites. The
clean local merge took 553.44 seconds and peaked at 2,030,852 KiB.
The subsequent independent three-call Wasm replay passed.

The 720-input adapter emitted bindings using the cold build's exact
three staged sources and cache. I checked the native archive byte for
byte before running the Rust suites. Lower passed 205 with three ignored,
origin 177 with two ignored, evaluation 25, CLI 110, termination 12,
width three and sessions two. All 25 extra probes passed. The compiler,
checker, three sources, archive and ABI retained their hashes through
the run. See adapter_720_checked in evidence.json. This covers the
existing adapter calls. It does not connect the new live visitor stores.
