# Game core content experiments

LLP 0041 parallel handoff and LLP 0041.004 target widths apply. The private
record calls and explicit wasm target require the ordered join in PLAN.md.
Use the lead's vendored game data digest and text directly. No new dependency.
The source hashes a length-prefixed byte slice, including for empty input.
15 Rust Content.add vectors matched, including two lifecycle blobs of 1024
bytes. Omitting the length failed the comparison. The first rustc invocation
failed with E0463 because Cargo used a separate dependency directory. The
harness now reads artifact paths from Cargo.

Measure 20,000 calls over one 1028-byte encoded lifecycle Blob per sample,
alternating order for nine pairs after a warmup. Compare checksums. Count
borrowed bytes and process peak RSS. This is a shared-host baseline only.

[Observed] The first nine pairs in oracle/baseline.txt gave median Rust
6.05 ms and K 7.71 ms, with identical checksums. Peak RSS 10752 KiB
covers the whole paired process including launch overhead. Each side
borrowed the same 1028 bytes and used scalar SipHash state. No parity claim.

## Command shapes

[Observed] 229 command byte cases and 44 shape roots matched the Rust
decision categories on all three builds. Each of 16 independent edits to
the command or extent walks made its original case fail on all three.
The stack retains path steps on refusal. The ABI adapter translates the
typed result to Rust strings. Rust still owns the public description
projection and floating-point display. The iterative walker uses six u32
words per active level. The extent traversal has another three u32 words
per node and checks defaults before descending to siblings in reverse.
The first shift count written as 8 *% i inferred u64 and failed LSR0105.
Putting i first fixes the type.

## Presentation rows

[Observed] The two listing fixtures, missing key, asset and collision cases,
8 and 64 row replacements and 89 part vectors brought the total to 384
tests. Work counts were 32 and 448 initial probes, then 4 and 7 for the
changed reader. K stores 48 directory bytes per live row plus spelling and
canonical bytes. Replacement compacts the byte store, so write cost grows
with retained data. Rust's typed adapter retains an Rc slot per row. The
first integrated command-only run failed suite registration (558 passed,
one failed, 17 ignored) with "Bun 1.3.14 is older than the pinned Bun 1.4.5".
The runner now prefers the installed pin. The fixture macros need
CARGO_PKG_NAME set when invoked via rustc.

## Content lifecycle

[Observed] 403 passing cases, 48 rejected mutants and 105 wasm calls.
The harness reads Blob and Supplied from scratch copies of the test
modules, appends harvesters and supplies Cargo's package name to rustc.
The initial reproduction of the content tests also required passing
exact_game_store and exact_game_data to rustc for their counting allocator.
A local replay run passed the comparisons but had no native64.json for
the receipt. Full check.sh regenerated both Lean files successfully.

K owns the append-only bytes, duplicate checks, canonicalization, ledger,
resolved handles, stable queue and admission for the tested specialized
plans. The directory uses 48 bytes per source. A session adds 40 bytes per
active or pending handle. The admission test crosses tick 5 without an
extra decode. Repeated restores reuse the starting value. K supports scalar,
low-bit, text and blob codecs and the Blob resolver variants. Full Rust
integration still calls arbitrary registered maker and resolver functions
and retains the Rust world, session capture, fault hooks and Rc roots.
The 256 MiB threshold case uses directory lengths in Pilot. The original
Rust integration tests exercise the actual payloads.

## Description writer

[Observed] 405 cases and 52 mutations. The K writer produces the complete
tool export from separate word arrays and a text pool, including both
name modes. It matched the Rust asset game's 2857 bytes and the synthetic
command graph. Names are spans, including a separate array for vectors of
names and facts. It keeps enum tags in declaration order and normalizes
NaNs while retaining negative zero. A zero return discards the entire
scratch buffer. The development adapter has to project the generic Rust
description into words. This is extra copying outside the benchmark.

## Command diagnostics and decimal conversion

[Observed] The prior adapter formatted the structured error. K now produces
the complete UTF-8 diagnostic, including the numeric values and field path.
The adapter supplies spans for the field names alongside the tag/child
pairs. It returns the generated string or grows the scratch buffer and
retries. The 229 byte cases check the complete message in all three builds.
A first trial of a path punctuation mutation used a failure after leaving
the array. It survived as seed 59 in a 66-seed run. The nested truncation
case exercises both array indices and both record fields.

[Design] Display uses the exact rational represented by the binary
significand and exponent, with two margins to adjacent midpoints. The
stopping rule includes an exact boundary only for an even significand.
For equally close shortest decimals choose the greater absolute value.
The widest subnormal denominator is 2^1076. Five arrays of 36 u32 limbs
and 17 significant digits suffice. The Wasm linker rejected a checked
u64 product with an undefined __multi3. The factor and carry bounds prove
the product plus carry fits, so the limb code uses explicit wrapping
operators. No Rust decimal implementation or tables are linked into K.
The extra native harness checks both signs, all exponent fields and four
significands against Rust Display, including all-ones and a seeded sample.
This is sampling, with no claim of exhaustive IEEE coverage.

## Runtime integration

[Observed] The first complete adapter run passed 887 core and 127 scene
cases. The final pin check refused to issue evidence because compiler-pin
changed during the run, with "compiler-pin /dev/fd/63 differ: byte 1, line 1".
The subsequent fresh build uses 378c10b8 and records rustc --version.
Plain record sharing does not replace the required game core join. The
group relies on the lead's existing data text, FNV and hash implementation,
schema comparison and world resource and allocator code. Local functionality
that could be shared is decimal output, sorted byte directories, the
bounded command stack and the explicit little-endian description writer.
The codecs for single-field resources and the Blob fixture specialize the
game data contract. No additional external crate was required.

[Design] Integrated tests use production K at the native ABI for the
subsets listed in README.md. Only a disposable Cargo tree is patched.
The unmodified reference produces the data, including the order of
responses. Running its harvest again on the adapted library checks the
same byte stream. Coverage tracing records one production binding per
test thread, excluding calls to unrelated providers in the join.
It can establish reachability, not full ownership. Empty-game cases,
registration errors and tests that call a different group may have no
observed call. Generic callbacks, the value lifecycle, reflected metadata,
scope handling and actual histories remain Rust. Full details and minimal
language probes are in BLOCKERS.md.

## Supplemental mutation sampling

The initial content sample let three of six edits through. New cases cover
noncanonical low-bit and floating payloads, rejection before the second
encoding when a digest mismatches, and an invalid second queued slot.
That file's next sample refused six of six. In the six-file sweep, five
of 36 edits survived. The sampled source snippets and outcomes are in
oracle/sample.tsv. The K files changed after sampling, so line numbers
there refer to the versions sampled.

* The enum member test now exercises an exact-fit last tag and a maximum
  first offset. One widened addition checks the endpoint. Previously the
  left comparison could be changed at an empty range without changing the
  enum refusal, and the right comparison lacked an exact-fit case.
* Malformed UTF-8 passed through an untested branch of the description
  writer. The new span test checks failure code 5 and no advance. It also
  uses the exact ten-byte header accepted by the hint equality helper.
* Two bounds guards could be removed without detection. Short buffers on
  either side of row comparison, a bake offset beyond the store, a short
  suffix, an exact fit and a width mismatch now exercise these branches.
  The two guard mutations run separately because a bounds trap is a
  possible outcome. The compiler cannot be credited for a test failure
  unless the original passes.

The sample is bounded and non-exhaustive. It complements the targeted
seeds. It does not show that every difference a future auditor seeds will
be caught. The first adapter compile after adding tracing failed with
E0425 for observe_content_call and E0308 for the command result. Calling
through the generated module's parent and borrowing the result correct
these. The traced bindings are a separate scratch file.

## Resumed integration at 57ddbe47c

The interrupted check had no completed Cargo logs. I merged the new
provider manifests, restarted the check after exposing K registration
descriptors, and switched registration plus argument, source, start and
missing-digest gate decisions to those K routines. The closure index
feeds the actual typed initializer vector. Arbitrary game functions and
the mapping to concrete resource types remain Rust. The content build
uses each of the three data providers exactly once.

The earlier aggregate build passed on both targets at e1c90be60 with
3846/6974 approved. At 57ddbe47c the full ../check.sh build reports
`tree/batch.lsrk:114:4 (joined.lsrk:11624) LSR0105 type mismatch: expected
u64, found GcPoseCount`. This is also recorded by the lead. Standalone
content verification includes all its dependencies without Tree.

The initial repository check succeeded, but npm's automatic update
notifier made one unrequested GET to registry.npmjs.org/npm. This
violated the lane network restriction. No install or package update
ran. Subsequent invocations set npm_config_offline=true and
npm_config_update_notifier=false.

[Observed] The new pin produced 430 passing cases and rejected all 77
targeted mutants. A separate bench run in oracle/baseline-378c10b8.txt
gave medians of 22.47 ms for Rust and 21.81 ms for K. Each of the nine
pairs had checksum 9530260944857441600. Combined peak RSS was 10752 KiB.
The variation across runs on this shared machine exceeds the difference
between these medians. These samples cover hashing alone.

[Observed] The preparatory Cargo --no-run build failed at the native
link, `rust-lld: error: undefined symbol: laser_gc_registration_computed`.
The compiler reused an object from before two registration exports.
A fresh cache yielded identical binding bytes and included both global
functions according to nm. See BLOCKERS.md for the probe. I rebuilt the
native archive, relinked decimal and rebuilt Wasm on the same verified
join. The Cargo run uses the fresh archive. The driver now isolates the
cache for every run. Source and bindings can be regenerated in scratch
without rewriting byte-identical Rust files.

[Observed] The new Wasm build passed 108 calls including both descriptor
constructors and a short-buffer retry check. The fresh native archive and
the linked exact-game-core rlib both defined laser_gc_registration_computed
and laser_gc_registration_supplied. The separate short-row and short-bake
slices passed on the intact builds. Removing either guard yielded a bounds
trap in the corresponding test and a failing native result on both builds.

## Compiler 2f0700f0 and the combined build

During the 378c10b8 suite run the machine rolled out 2f0700f0. That run
passed 887 core tests (19 ignored) and 127 scene tests (2 ignored), matched
418 vector rows, and correctly stopped at the final compiler-pin comparison.
The earlier no-content checkpoint was the only one of 55 assigned tests
without a traced call. The branch now includes the updated compiler and
Tree's two checked Pose call sites. At 9a723f226 the 140-source production
join built on native64 and wasm32 with 4870/8962 Lean sites approved on
each target. The earlier type error is resolved. No changes were made to
Tree or Pose by the content group. The compiler now supports a checked
u64 product on Wasm. The earlier bounded limb operations remain valid.

[Observed] The 2f0700f0 benchmark in oracle/baseline-2f0700f0.txt has
nine matched samples of the same workload. Median Rust time was 24.51 ms
and median K time was 25.83 ms. The combined process peak RSS was
10752 KiB. No per-language RSS inference is possible from this harness.

## Final integration result

[Observed] On 2f0700f0 the complete group check exited successfully.
For each target Lean approved 1890 of 3421 sites and retained 1531
checks. The three builds agreed on 430 tests. A second isolated run
passed two bounds checks, one also exercised by the main run. All
77 targeted mutations and both isolated guard removals were refused.
Rust Display matched the 16384 native decimal results. Node checked
108 Wasm calls. The native reference and the runtime-adapted library
emitted identical 418-line streams. These streams include shape inputs
and several results on one line. They are not a count of Rust tests.

Cargo passed 887 core tests with 19 ignored and 127 scene tests with
2 ignored. No tests failed. The four assigned files contributed 55
passing tests and 54 distinct named test threads that reached this
group's K. The remaining no-content checkpoint does not invoke a
content initializer, a look reader or a description. It stays partial
pending integration with the checkpoint owner. Two allocation tests
included from game/store are outside these 55.

[Limit] The additional aggregate ledger command stops before reaching
this group. At 9a723f226, python3 ../oracle/ledger.py --groups reports
`AssertionError: ('delivery', '378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe')`.
The assigned group ledger and local receipt agree. The cross-group
compiler transition remains with the lead and Delivery.

## Follow-up audit on 2f0700f0

[Observed] The first silent-result scan found a variable needle in
the command replay generator. The compiler now handles that form.
The generator compares lengths and the complete byte span explicitly.
A private case distinguishes an exact match, an equal-length mismatch
and a longer string. The decimal generator compares literal needles.
No joined production declarations were duplicated. There were no
Slice[i64] arguments, arena budgets or f32 arithmetic literals in
the six sources. The largest production locals were five 36-word
arrays and a 17-byte digit buffer. The larger fixture buffers live
only in the native test join. Both release builds passed.

[Design] The new read protocol distinguishes listing, override and
delivery providers. The selected operation either decodes the chosen
byte span, clones a retained value or refuses without invoking either.
The typed payload itself belongs to the caller. The part transport
now uses K pack and unpack with indexed spans. Its adapter no longer
derives Data for Part or LookBytes. The unchanged in-module tests
construct those structures directly, so the driver still supplies
their field layout. The authoring pass no longer calls Rust's Node
encoder to intern a shape. It projects the arguments once and asks
K for the interned index. Rust's game metadata derives remain in
authoring. See the partial rows and source ranges in BLOCKERS.md.

[Design] The setup driver holds the game closures, consumes requests
and reports their results. K chooses the next action before any
further callback runs. It cannot execute a maker whose body and
captured values are defined by a future game. Static tag dispatch for
the fixture resolver and Blob remains separate from the open driver.
Native cross-file records do not remove the integration join because
the shared order belongs to game core and the typed payloads are not
plain integer records.

[Observed] The initial look_rows sample could not run because a test
named a local `out`. Renaming the binding resolved
`[LSR0002] expected binding name; found out`. Two of eight edits
then survived. Removing the used-byte check or removing the new-row
capacity check now encounters explicit refusal tests and separate
isolated mutation builds. The first targeted sweep reported
`AssertionError: {82}`. Inverting the decode predicate moved the charge
from the second operation to the first, preserving the final count.
An intermediate assertion now checks the count before the second call.

[Observed] A generator smoke build lacked CARGO_PKG_NAME for authored!.
The check supplies the same package name as the fixture harness. A
projection refactor moved asset strings ahead of node strings. The
committed comparison rejected `byte 58769, line 311`. The projection
now writes node strings first, preserving the original vectors. An
adapter smoke build reported E0433 for projection::Projection inside
the described module. The adapter now resolves its sibling through
super. No Rust test body or committed vector was changed.

## New differential and guard results

[Observed] The native64 and wasm32 builds each passed the Lean gate
with 1,947 approved and 1,562 residual sites. The combined 140-source
game core production join passed both targets with 4,927 approved and
4,123 residual sites. The K ABI returned stock results in 108 Wasm
vector calls and 68 more Wasm calls for the delivery providers. The
last group uses the two baked values and descriptions, a shared
directory for each read, and a spelling that differs in case. The
game supplies Data codecs on typed decode requests.

[Observed] The new seed 81d0da7391fc309b generated the following
one-million-input series using the unmodified Rust crate.

| Comparison | Success or present | Refusal or absent |
|---|---:|---:|
| Command result and complete diagnostic | 467613 | 532387 |
| Look part admission and decoded count | 566843 | 433157 |
| Look transport, error offset and re-encoding | 265864 | 734136 |
| Closed codec and canonical spelling | 626789 | 373211 |
| Declaration table membership | 500269 | 499731 |

The parser generator includes nested option, record, enum, sequence,
array and extent combinations, all one-byte discriminants, malformed
UTF-8, embedded control characters, empty inputs and maximal length
words. Look parts vary the description, checksum, ordering, reader
id, spelling hash and payload width. The admission comparison uses
one registered u32 row type. It compares codes on refusal and decode
counts on success. It does not infer a game's typed result from its
bytes. NaNs are tested by their canonical Data representation and
Display spelling. Other bytes, including signed zeros, compare exactly.

[Observed] Four isolated mutations each failed the intended test. The
three intact tests passed, including the two checks also run in the
main replay. The full replay now passes 439 cases and refuses 95
targeted changes. The first 436-case replay rejected 90 of 90 after
the counter assertion. Five more changes came from the supplemental
sample on the remaining partial sources. The three extra cases were
replayed on the same joined source and freshly captured vectors by
rerunning oracle/replay.py while the Rust tests ran.

* Suppressing setup's source limit reached the decoder with oversized
  data. The test uses directory lengths at 256 MiB and one byte over
  with no payload allocation. It checks which refusal occurs first
  and whether setup charged any resolution.
* A short member table must be rejected before examining a malformed
  default. An empty write at the exact end succeeds. An invalid name
  span wins over a short destination. Opposite signed zeros in the
  step field compare equal, and a truncated step cannot compare equal
  to itself. These are the four escaped edits from authoring.

[Observed] The supplemental samples in oracle/sample-2f0700f0.tsv
record the first failures and the matching final sample. Reproduce
them with `SAMPLE_SIZE=8 SAMPLE_JOBS=1 oracle/sample.sh command_value.lsrk display.lsrk look_read.lsrk look_rows.lsrk` and
`SAMPLE_SIZE=6 SAMPLE_JOBS=2 oracle/sample.sh content.lsrk authoring.lsrk`.
Each unmodified copy passed. The final samples refused 44/44 seeded
changes, with no timeouts. All seven earlier survivors in this sweep
have the same file, line and edit in the refused set. This is a bounded
sample. No equivalent-program waiver was needed.

[Observed] The runtime adapter and stock harness agreed on all 418
lines. All eight intentional no-op binding runs were detected. The
unmodified core suite passed 887 cases with 19 ignored. The scene
suite passed 127 with two ignored. The no-content checkpoint again
accounted for the only unobserved content call among 55 assigned tests.

The benchmark branch of check.sh was run against the new native archive
and the stock Cargo release rlib, with the same 20,000 hashes per side,
nine pairs and checksum 9530260944857441600. Median times were 5.79 ms
for Rust and 7.72 ms for K. Combined peak RSS was 9,984 KiB. The raw
data in oracle/benchmark-requests.txt and the earlier baseline differ
materially in absolute times even though the hash function is unchanged.

## Clean checkout audit at aa1a78cb3

[Design] The new group script uses the pin from the compiler environment
and rustc --version in the Rust workspace. It canonicalizes directories
with pwd -P, reads manifests with Bash 3-compatible loops and uses the
Cargo JSON search paths for both harness builds. The Bun location follows
the reference package's version, with an optional BUN_BIN_DIR. Evidence
is written in the run directory. The committed copy is updated explicitly.
The Linux host can exercise the portable commands but cannot certify a
macOS binary.

[Observed] The first archive from e62335d63 passed 442/442 K cases.
The later negative run failed with `AssertionError: {95}` and
`3-arm parity test mutant.lsrk: 1/98 passed`. Removing the row length
guard still rejected 2^32 at the sum check. A nonzero offset and a
u64::MAX length now isolate the removed guard in bounds5.lsrk. In the
preflight the mutant trapped on 18446744073709551616. The normal replay
also checks the inclusive u32 maximum and rejects changing > to >=.
Hashing every archive path, regular file and symlink before and after the
failed run showed no checkout change.

[Design] The projected record walk propagates a number only from a
single positional field. An extent over a named record and a two-field
positional record must refuse even when their last leaf is numeric.
The same extent accepts one positional field. Additional setup cases
supply truncated plans, starts and restore events independently, verify
maximum and overflowing slot, codec and resolver words, and check the
closed Blob maker at 255 and 256. The open driver uses a separate hook
index. It reserves u32::MAX for a missing hook.

[Observed] The fresh archive at b5cd771d0 ran 444/444 normal cases and
refused 106/106 targeted edits. All four isolated bounds cases passed.
Removing each of five guards failed the expected case, including the
original length-guard deletion. Two isolated cases overlap the main
replay. A second archive at 45e7dc3ee adds four tests and eight faults
in oracle/limits.lsrk and oracle/mutations.py. The independent replay
ran in a new directory with the same joined source and freshly captured
reference vectors. All 448 cases passed on native optimized, sanitized
and Pilot. The fault run reported `0/114 passed` as required.

[Observed] The six-file sample logs are in oracle/sample-audit.tsv.
The final lines per file use seed 1 and one worker. Run
`SAMPLE_SIZE=8 SAMPLE_JOBS=1 oracle/sample.sh command_value.lsrk display.lsrk look_read.lsrk look_rows.lsrk`
and `SAMPLE_SIZE=6 SAMPLE_JOBS=1 oracle/sample.sh content.lsrk authoring.lsrk`.
Each command runs a clean control before changing the implementation.
The final sample includes 43 refusals, one equivalent survivor and
zero timeouts. Samples are bounded. The TSV also keeps earlier attempts
on files that needed new tests. With the new maker check the sampled
positions in content.lsrk changed. Both initial survivors are now
explicit targeted edits in oracle/mutations.py.

* An absent default uses the largest u32 offset. Validate the child
  even for absent defaults. Overwide fields fail at the parent.
* An empty value ending exactly at the source boundary reaches decode
  and produces 493. A byte beyond the boundary produces 8. Cached slot
  and offset widths are checked independently before reuse.
* A declaration containing the same malformed UTF-8 bytes as its
  lookup cannot validate the key. A development reader without a
  listing ignores delivery constants.
* One extra diagnostic invocation selected all files by default.
  It was stopped during the redundant content sample. Repeating it on
  look_read.lsrk alone with the copied line logged confirmed that
  kmutate changed the first comparison on line 111. The normal and
  changed helper both produce 751 on empty input. See
  mutation-survivors.tsv. The generic read request still lets a game
  decode an empty payload, as tested separately.

[Observed] With RUST_TREE unset, a separate build from the clean
archive produced byte-identical joined K and 234,015-byte Wasm. On
both targets Lean approved 1,996 sites and left 1,600 residual. This
supersedes the previous site counts.

[Observed] The unmodified core and scene suites passed at b5cd771d0
but reached only 44 Content bindings. The additional harness alone
called several parser entries. The checker now also runs the library,
development and look_part test targets of exact-game-scene-text in the
same overlay. Their 27 tests passed in the supplemental run and called
five more bindings. The receipt requires a named test witness for each.
The K extent walk uses numeric_kind internally. Only the direct binding
for numeric_kind still has a harness-only observation. A separate K
case checks duplicate declaration against all seven tool roles. The
expanded replay at 06e26617a passed 449/449 and refused 115/115 edits.

[Observed] The aggregate at aa1a78cb3 built 170 files on both targets.
Lean approved 5,987 of 10,880 sites per target. The aggregate ledger now
accepts groups with newline counts. The probe in repro/checkpoint.py
confirmed the typed checkpoint implementation is unchanged in the
adapter. The old missing-function explanation is obsolete.

[Observed] The benchmark at b5cd771d0 used the same production join as
the final audit. Its nine checksum-matched samples had median Rust
5,897,685 ns and K 7,484,497 ns for 20,000 content hashes. The combined
process peak was 10,752 KiB. See oracle/benchmark-audit.txt.

[Observed] Final integrated run at 59be214a2. A clean archive passed
./check.sh on Linux x86-64 with all the above additions in one run.
The checkout digest before and after the final check was
708375334a804d3425be2aaa800e22c7929a1d78f926e405a85769fe757bb619
over paths in sorted order, including directory names, each
followed by a zero byte and either the symlink target or the raw
SHA-256 of regular file contents. The combined ledger and all nine
local path and newline checks passed. The copied evidence.json
matches the run's receipt byte for byte.

## Independent review and Update 4

[Observed] The independent review of f871cbfb9 identified a release
Wasm difference, a stock Rust fallback that passed the gate, two
untested boundaries and outdated join evidence. See AUDIT-RESPONSE.md
for the exact reproductions. The first release probe had undefined
symbols request and validate. Declaring the Wasm import module fixed
the link. The pre-fix comparison then failed with `1752 !== 1`.
The original Rust body substituted into the native adapter still
returned the correct output but now failed the skip check with
`AssertionError: ('gc_content_describe_request', b'')`.

[Observed] The M8 and M9 changes applied together to a private K copy
failed three tests in five. The single-field numeric record remained
transparent and the two-field record incorrectly returned 3. The
singleton and repeated-tick cases no longer admitted all due edits.
The new targeted mutation checks reproduce these faults separately.
The full text of every command extent error now comes from K and
is compared with the unmodified Rust tool's output.

[Observed] The new seed 19 samples contain two equivalent changes.
See mutation-survivors.tsv and the copiable commands in the response.
The previous rate of one equivalent survivor in 44 samples describes
seed 1. Adding the command diagnostic writer changed the set of
eligible mutations. Two new survivors involved different connectors
in the projected description length guard. The last test supplies
each malformed table alone, verifies no writes and checks the exact
empty-table header. The five connector changes have explicit tests.

[Observed] The lane environment advanced to compiler 9d7587d8 before
the first full build of this pass. Its 70-source input at 0348adac4
had 2,164 approved sites and 1,748 residual. The merge of 3b5476346
added two provider files, so comparing the original build against
the new source failed the expected join-hash check. I repeated the
whole gate with a new archive, target and compiler cache. Both targets
now have 2,182 approved sites and 1,748 residual. The six Content
files account for 579 residual runtime checks. Compared with the
previous receipt the 14 new checks are in gc_content_extent_text.
Nine check arithmetic, three check indices and two check sub-slices.
The function bounds depth by the trace length before computing the
trace offsets, validates the parent and member indices before reading
the name, and appends the inner error only after the prefix fits.
The runtime checks stay enabled.

[Observed] The first full adapter type check for wasm32-unknown-unknown
failed with `error[E0432]: unresolved imports super::Description,
super::Node` from authoring/projection.rs. The entire module is for
description export. Gating it like command_value fixed the error.
The repeat passed with the uninstrumented bindings. The gate includes
this Cargo check when the target standard library is present. The
check establishes type correctness, with no executable game linkage.

[Observed] Nine paired samples of 20,000 content hashes gave median times of
5.276 ms for Rust and 6.131 ms for K. Each checksum was 9530260944857441600.
The combined benchmark process peaked at 10,752 KiB RSS. This measures
hashing on a shared host. See oracle/benchmark-review.txt.

[Observed] The final 4521d43f7 archive ran ./check.sh with no
preexisting target or compiler cache. The checkout SHA-256 before
and after, using the sorted path method described above, was
2843ad3dd12f33531c35a657405757fc202320f974e7d943968feed7b095fb55.
The clean run passed including the release Rust type check. Its
receipt is byte-identical to evidence.json. The trace shows 51
distinct Cargo bindings and one additional harness binding. A
static call graph rooted at the trace and standalone tests reaches
108/108 Content functions. Graph reachability does not establish
branch coverage. Removing either bake witness or reversing their
order in each named test prevented evidence generation in all six
scratch runs. Restoring the trace reproduced the receipt.

[Observed] The 186-file aggregate passed both targets without the
Rust source tree in the environment. The separate group ledger
stopped with `AssertionError: ('delivery', '2f0700f0c59dbe568fb89bcc0548a577065dcede')`.
A check of GROUPS.tsv, the other coverage tables, the active pins,
K source paths, trace, hashes and the pinned Rust files passed for
all nine Content rows.

## Update 6

[Observed] Before source edits, the entire unchanged check at b6a8643bd7
passed with compiler 335a4d45. The compiler and checker SHA-256 digests
matched at entry and exit. Each target approved 2,388 of 4,366 sites.
The replay passed 463 cases and caught 134 targeted faults. The five
million comparisons matched. Core, Scene and selected Scene Text passed
887, 127 and 27 tests. The prior seed 19 sample in oracle/sample-review.tsv
ran with 9d7587d8. Its results remain historical for the unchanged inputs.

[Observed] The live queue previously projected every edit into a fresh
word table, took a position from K and inserted it into a Rust VecDeque.
The new session.lsrk binds the window and rows once. K inserts stably,
selects the most recent matching pending or initial resource, reuses
a freed root and advances the window one publication at a time. Rust
lends capacity and retains the game-specific Rc behind each live slot.
The empty and future cases leave the shared session untouched.

[Observed] The first seed 19 sample found that the high water mark was
always the window end. Removing that duplicate field and branch gave
48 refusals on 48 attempts, zero timeouts (oracle/sample-session.tsv).
Run SAMPLE_SEED=19 SAMPLE_SIZE=48 SAMPLE_JOBS=1 oracle/sample.sh session.lsrk.
The driver builds this standalone module and runs its generated Rust ABI
against a committed life vector and a 100,000-step seeded VecDeque
comparison. A local K record array has no as_mut_slice method. The
read-only and cursor operations also run in the three-arm replay.

[Observed] The listing adapter now feeds the result of the typed
shape callback to gc_content_list_entry. The K return prevents calls
to later shapes after the first invalid type. K writes both public
listing diagnostics. The harness compares the full strings and the
resource sorts of the same Blob id registered in two ways. The first
resource probe accidentally compared the first built-in column in
each list (0, 0). Selecting the named Blob yields 6 and 5. All three
new bindings failed the skip control as expected.

[Observed] The current History provider offers gc_history_apply_next
and the actual typed scratch adapter for Sim::apply. Content now joins
these operations from their defining sources in the isolated check.
NoContentSetup passes through the provider. Bypassing the call failed
the exact unchanged test with `restore stopped before publication`.
History's open and load specialization passed all three vectors on
the three replay engines, including the original (bytes 2, ticks 1).
Only the test row moves to replayed. The live Rust host continues
to own the typed roots and the general Checkpoint::open entry.

[Observed] The seed 19 authoring rerun first accepted changing
`tools.len<3 or role>6` to an AND. The direct tests now use the last
valid role, the next invalid role, exact capacity and a one-word
short buffer, checking unchanged output on both refusals. The second
sample rejected all eight edits with no timeout.

[Observed] LookPart now retains the validated bytes and K entry table
for its lifetime. Each gc_content_part_next call advances the K cursor
to the next user codec or returns a refusal or completion. The Rust
transport no longer expands every row into a Vec and String on decode
or re-encodes the whole table to read the digest. The two in-module
unit tests construct a private Part and mutate its fields directly, so
the test build projects those fields through K pack and unpack before
the same read protocol. Both unmodified tests passed. One million
seeded LookPart inputs matched Rust through both the closed and open
reader paths. The two runs share inputs and are counted once.

[Observed] The live read path now passes the directory metadata into
gc_content_scope with its mode, then lends only the selected static
payload. The release game compares one typed row read in each of Out,
GlobalOut and ViewTick against unmodified release Rust. The first
link attempt built both games and stopped at MODULE_NOT_FOUND for
game.mjs. The bridge now passes all twelve requests between separate
Wasm memories, checking the provider, read offsets, final result and
the absence of development dependencies.

[Observed] Seed 19 caught seven of eight LookRows changes before the
empty payload at the exact end of a pool had its own regression.
After adding it all eight failed. LookRead rejected seven of eight.
Changing the key loop to include the end runs the short-length guard
once more and returns false. See mutation-survivors.tsv.

[Observed] The original Content refusal macro was still formatting
messages on the host. K now writes all eleven development texts. Rust
keeps the typed Fragment and the delivery panic link. The differential
fixture extracts the unchanged constructors from stock content.rs.
45,056 samples agreed for Unicode, NUL, both digest extremes and random
words. Each one-byte-short destination was rejected. An actual collision
also checks the panic payload. All 24 skip controls were detected.
The first digest writer produced LSR0105 for the shift expression.
A u32 local resolved that error before generating the declaration.

[Observed] The additional independent extent matrix tried both floating
widths and signed and unsigned 64-bit integers against the cross product
of both endpoints. It compared retained bits, status and complete text.
6,272 cases matched unmodified Rust, including 1,036 acceptances. A first
standalone link assumed debug/deps and got E0463. Using Cargo's actual
artifact paths in the regular check resolved it.

[Observed] On 335a4d45 the final seed 19 samples cover 48 session edits
and eight each for authoring, look_rows, look_read and refusals. Of
80 attempts, 78 failed and none timed out. Both survivors change only
the route to an existing refusal. At the end of the declared keys the
remaining length is zero, below four. At the end of a digest output
buffer it is zero, below eighteen. The per-file logs are in oracle/sample-*.tsv.
The unchanged command_value, display and content implementations retain
their 9d7587d8 final rows from oracle/sample-review.tsv, with 23 of 24
detected. The added float matrix runs outside their mutation driver.

[Observed] The aggregate import probe at b6a8643bd7 stopped on
GcProgress before compilation. Its generated file lacks GcStatus,
which is a sum. The lead's script recognizes the old rejection message.
Both builds of the unmodified generated join succeeded when called
directly. The final 202-source join approved 6,908 of 12,535 sites on
each target. The aggregate command itself remains failed.

[Observed] Nine release pairs for 20,000 content hashes on this shared
Linux host gave 6,302,921 ns median Rust and 7,493,800 ns median K with
a common checksum of 9530260944857441600. Combined peak RSS was
10,752 KiB. See oracle/benchmark-update6.txt. The independent build
without RUST_TREE reproduced the K join and Wasm bytes.

[Observed] The final clean archive at da4d28eb0e passed the complete
check with compiler 335a4d45. The archive, compiler and checker hashes
were identical before and after. Both targets approved 2,481 of 4,493
checks. All 439 vector rows, 483 three-arm cases and three History cases
matched. The suite caught all 167 targeted mutations, five isolated guard
deletions and 24 ABI bypasses. The release bake and three-scope game
both matched stock Wasm. All 55 assigned cases reached K. Cargo passed
887 core, 127 Scene and 27 selected Scene Text cases. The unmodified
no-content test reached only gc_history_apply_next, then failed on the
targeted bypass. The group ledger accepted the 166 source and test paths.

## Shared arguments and payloads at 3dfd1fda9d

[Observed] The two sibling imports passed the native, sanitizer and Pilot
arms. The first attempt to symlink a sibling was rejected with
`expected a unique sibling file for payload.lsrk`. The lane's checkout
and build cache live on different devices. A direct hard link to scratch
failed with EXDEV. The check now makes temporary sibling hard links in
the group, removes them on exit and keeps outputs under TMPDIR. No
provider body or record is maintained here. The production join uses
the lead's shared projection.

[Observed] The detached load bridge forwards the two four-byte words
through GcArgumentState before running the game's existing decoders.
The ordinary Blob path uses the setup value for its maker, stores the
canonical digest separately, and uses gc_payload_put, share, restore
and release to move an immutable root across the closed histories.
The live typed path seals the game's canonical bytes in a K pool.
The original typed Rc outlives that call. Only the closed game has
an entire pool lifetime in K. See NOTES.md.

[Observed] All 21 tests in the focused content target passed. Skipping
the argument projection failed the original sealed-arguments load
test. Skipping the digest allowed changed content to load and failed
the original two-digest test. All 26 vector skip controls fired.
The paired-word generator first attempted to encode a Rust tuple,
which has no Data implementation (E0277). Encoding its two values
through stock Data matched all one million cases. The owned digest
and Blob history comparisons each matched one million cases as well.

[Observed] Each of the three NoContentSetup observations now includes
Args.bytes at setup, after admission, on open and after load. The third
uses u32::MAX. All three passed alongside History's own replay. Eight
computed Blob observations use two different makers, argument changes
including zero and u32::MAX, and identical setup and current values.
The stock accessor checks pointer identity across checkpoint, fork
and restore and compares the loaded bytes. Each original world ran
setup once. Opened and loaded worlds each reported zero setups.
The adapted and stock oracle streams matched byte for byte.

## Persistent sealed roots on 3214567e49

[Observed] The normal join supports the executable shared providers.
The same sibling import under --owner failed. The isolated failing
command is `./repro/owner.sh` and the diagnostic is in BLOCKERS.md.
The native build uses the lead's private source projection. The owner
has three arenas for cells, bytes and views. Each view holds argument
state, a payload root and a digest. The single resource is immutable,
so all nonempty views refer to one generation. A handle never gets a
different view after release. A separate game creates a fresh domain.

[Observed] The caller cleared its writer scratch immediately after
sealing. All eleven stock observations matched. The fork read the
original bytes after the checkpoint, original and opened claims had
been dropped. The host also distinguished a live empty Blob from an
absent one. The 100,000-step model used seed 5ca1ed379b6f2a01.
Each of the eight method bypasses failed, including release and restore.
These are private native checks. The World API still lends the original
concrete resource. The published pool cannot by itself supply that
borrow, type-directed destruction or deferred game callbacks.

[Observed] The supplemental sweep used SAMPLE_SEED=19, SAMPLE_SIZE=8
and SAMPLE_JOBS=1 on the three edited production files only. The first
content.lsrk sample left a guard mutation alive on line 346 (`>` to
`>=`). The added sample-budget.lsrk cases cover full and short storage.
The first native_owner.lsrk run left an inactive-view check alive on
line 77 (`or` to `and`). Restoring a released view in either position
now fails, including when both views hold an absent resource. Both
reruns caught all eight mutations apiece. The roots.lsrk run returned
nonzero with two survivors out of eight. Each changes the return on
an unreachable failure branch. See mutation-survivors.tsv and the
three sample logs under oracle. Removing the share operation itself
was detected.

[Observed] The combined build without a Rust tree passed both targets
on the new compiler. All 873 public functions were present in the
585,175-byte Wasm module. The lead's shared checks also matched 192
Rust argument and 160 Rust resource observations. The earlier GcStatus
probe failure is resolved. No shared or compiler sources changed here.

[Observed] The two extra substitution controls in repro/substitute.sh
used the full7 archive of 84d2584e68. The unchanged bindings passed
their original tests with the control disabled. Returning the current
word as the setup word after K succeeded failed the original save test.
Returning 42 for both stock digest calls failed the changed-content test.
The failures included the following messages.

```text
its own save loads: ContentMismatch { id: 2363720101798437390, name: "content-test.Blob", saved: 2672080395463474262, current: 13256461398139419403 }
changed content loaded
```

[Observed] The portable driver starts with the exact native owner
source. The first call used positional arguments and reported
`expected capture(index) with named values only`. Named arguments
worked. All eleven cases passed on the three test arms and Wasm.
The 29,989-byte driver passed Lean with 181 of 278 sites approved.
Two further bypasses cover Session::new and create. All ten failed
when bypassed. oracle/benchmark-shared.txt records nine paired samples
with equal checksums. The process peaked at 9,984 KiB. The shared
host had other checks running during measurement.

[Observed] The Update 7 merge check at e8e8008207 found no new
integration changes. The compiler note now describes the installed
3214567e49. The group passes one file per laser test invocation.
Each positive call checks the process result and its named test
summary. The mixed mutant file requires every seeded failure name.
The bounds checks require the five expected failed test names in
the final receipt. No empty, invalidated or unrun input was credited.
A separate local array probe on the unchanged session source passed
one test using two sorted offers and a refusal on the third direct
mutable loan. The version 2 JSON report listed the file as complete.

[Observed] The clean 84d2584e68 run matched the 450 reference rows,
the unchanged Rust test files and all 55 runtime witnesses. It passed
887 core, 127 Scene and 27 selected Scene Text tests. All 26 vector
bypasses fired. Three extra Cargo failures covered the History
checkpoint, paired argument call and digest. An archive of 5794d92ccf
ran the extended owner stage and issued a receipt differing only in
that stage. The archives and tool hashes were stable. The group ledger
accepted 166 paths with all nine Content rows matching. The offline
repository gate passed all 22 budget tests, issue formatting and
validation of 2,288 references across 337 LLP documents.

[Observed] The second full check used 056cfb2b16 with an empty build
directory and cache. It included the native owner and the original
eight bypasses. The extension from 5794d92ccf added both constructor
bypasses and the portable owner replay. Its evidence writer produced
the same evidence.json byte for byte as the first extended run. The
ledger also matched. The independent build without RUST_TREE matched
the production source and content.wasm. The two clean source archives
each had identical hashes before and after the checks.

## Game calls and argument codecs at 03cc742837

[Observed] The shared argument wire classifies a scalar by registration.
The Ordinary game has one u32 field. I used codec tag 2 on that exact
field and game tag 2 for its setup and tick. These tags belong to
separate interfaces. In the typed adapter a four-byte span may also
come from a different layout. It round trips through the lossless
u32 codec before the original decoder checks its own type. Other sizes
bypass this specialization. K does not infer a game's identity from
that length. The setup bridge feeds the decoded argument to the maker.
The later load uses the sealed and current words separately.

[Observed] The first sibling check failed with LSR0203 for a missing
GDReader in the argwire return type. Importing it directly from the
lead's generated data_codec module resolved the layout. Four direct
tests and all three checkpoint replays passed. The history build now
asks the History projection for the transitive sources it needs.
It no longer appends shared definitions already present in History.

[Observed] The stock Ordinary game ran setup for 0, 1, 7 and 64 bytes.
It then admitted a changed argument and advanced eleven ticks. The
closed K game matched all 48 tick, byte count, byte sum and current
argument observations, as well as each final Blob. It reads only
the live prefix of the shared row arena. The focused Cargo target
passed all 21 cases. The new setup bypass failed the original
sealed-argument test. The additional harness exercises the closed
game explicitly. The open game's erased setup pointer remains Rust.

## Registration and Args shape at 03cc742837

[Observed] Ordinary binds the original list name with its package
prefix, exact-game-core::reference::content for the stock harvest.
K checks the core and game IDs and every member count before lending
the descriptor to the typed projection. The first attempt passed all
wire bytes but the authoring digest changed from 5622215898583403911
to 90407239713098448. Shape::decode sets names to the empty string.
Keeping the record name from Named and the field spelling from the
compiled game restored the original digest. The complete oracle
stream now matches and skipping gc_content_registered changes it.

[Observed] Both generated sibling dependencies include GDReader, so
one combined import failed with a conflicting declaration. The check
uses two entry files in one laser test invocation. The first version
of the second test used the reserved name out and failed with LSR0002.
Its JSON reported four passes, zero failures and one rejected entry.
The fixed input uses header. Both entries must finish with every test
passed. An initial mutation driver named a private test twice and
stopped with LSR0102 before seeding. Its unique name now covers short
outputs, mismatched counts and the unqualified list name.

[Observed] The first seed 19 sweep on roots.lsrk caught five of eight
edits. Changing the setup pause flag was invisible to the value-only
query. A direct capture assertion now compares both pause flags. The
other two edits change the response to an impossible failed third
share and a failed release immediately after a four-claim lookup.
The earlier equivalent returns moved down one line with wire decoding.
The status of each is explained in mutation-survivors.tsv. The first
Ordinary run and the corrected registration run each caught eight
of eight mutations with the same seed.

[Observed] The build without RUST_TREE matched the clean archive's K
source and Wasm byte for byte. The Wasm probe compared all 48 steps,
the four canonical setup words, both list IDs, the full Args shape
and a rejected wrong list ID in addition to the prior 31 requests.
The gate also passed 22 repository budget tests, issue formatting and
2,305 references across 337 LLP documents in offline mode.

[Observed] The final roots sample caught six mutations and retained
only the two equivalent guard returns on lines 45 and 48. The result
across the three changed production files was 22 of 24 detected with
zero timeouts. The 245-source aggregate passed both targets and the
Wasm export audit with 884 public functions. Its native and Wasm
checks each approved 7,426 sites with 5,937 residual.

[Observed] repro/substitute.sh ran against the clean archive's full
native library with a fresh detached adapter. The ordinary and
registered controls called K successfully and changed just one
result field. Flipping the first current word changed only the
Ordinary histories. Substituting 61 for the 60 Hz response changed
only the registration observation. Its description digest changed
from 5622215898583403911 to 16945494788516794385. The positive
adapter matched the complete stock stream. In the unchanged Cargo
save test, replacing the setup word after K succeeded failed with
`left: 3` and `right: 1`. Replacing the sealed load word still gave
ContentMismatch and substituting the digest gave `changed content loaded`.

[Observed] The first full run at d66acaa203 stopped in the core suite.
The two tests under hier::reads were
`every_free_function_of_the_crate_that_takes_a_world_takes_a_key` and
`seeded_a_free_function_that_reads_a_world_with_no_key_is_refused`.

```
core/tests/hier/reads.rs:476:55
integrated/game/core/src/content_k.rs: No such file or directory (os error 2)
test result: FAILED. 557 passed; 2 failed; 17 ignored; 0 measured; 0 filtered out
```

The overlay had put a public re-export from the inline content_k
module in lib.rs. The source audit follows public functions into the
corresponding files. Only the closed replay needed this entry. The
binding now lives in a private module in oracle/reference.rs, enabled
only in the adapted harness. The reduced replay passed all 455
comparisons and detected all 29 bypasses. The full retry started by
regenerating the stock stream and comparing it to both the original
run and the committed vectors. It reused the same unmodified K
library and reran the adapter from an archive of 4ebe7647f7.

[Observed] Both unchanged hierarchy audits passed on retry. Core passed
887 with 19 ignored, Scene passed 127 with two ignored and the selected
Scene Text tests passed 27 of 27. The full harness and independent
substitution run both matched the 455 stock rows before fault injection.
The five wrong answers and all 29 bypasses were detected. Both archive
hashes and the hashes of both pinned executables remained stable.
The final receipt covers 55 assigned test cases and records the two
closed calls separately from the Cargo calls.

## Independent audit of 03cc742837

[Observed] I merged aa4e82d684 and read the complete review, PORTING,
the compiler update and the Rust workarounds. The audit named LSR0102
on gd_describe at lines 2806 and 2807 of its source join. Its checked
revision predates the Content wire projection. The new join resolves
shared public dependencies and includes the Game Data wire code once.
It checks each of the lead's base files against the newest snapshot.
The separate lead comparison of all providers stopped at
`shared/records.lsrk differs from its provider`. Game Data has appended
record declarations. No vendored file in this group was listed for R13.

[Observed] On a local clone at 82de9cf987, the command fixes alone
passed 547 of 547 cases and caught 209 of 209 mutants. In particular
the three independent audit changes failed as seeds 200, 201 and 202.
The compiler ran each in optimized native, sanitizer and Pilot.
The Wasm builds with and without RUST_TREE produced the same
233,819 bytes. I stopped this interim run after the mutant stage
because the new fragment code and guard regressions required a fresh
full check. No Cargo suite count comes from the interim run.

[Observed] The first seed-23 sample of command_value.lsrk and
display.lsrk caught 21 of 24 edits with no timeout. The command
survivors were the weakened member range at line 153 and the missing
narrowing check at line 154. The new private tests check the last
complete pair, a half pair, a past-end starting offset, the maximum
u32 child and two wider children. The mutated range traps at
`slice.at(1) out of bounds (len=1)`. The width mutation returns the
wrong traversal depth. The display survivor at line 49 rejects an
empty append at exactly the buffer end. The added test distinguishes
that from both a nonempty append there and a past-end append.

[Observed] I extended the partial content.rs row with a shared
GdsFragment for each development or delivery refusal. The eleven
additional stock rows preserve argument order and exact receipt
bytes, including the E0121 offset and explanation. The first comparison
of the adapted stream with the previous vector file stopped at
`byte 97284, line 482`, the first new fragment. I regenerated from
stock, checked that removing only those eleven additions gave the
previous file byte for byte, and compared the full adapted stream with
stock. The 45,056 constructor comparisons also passed in both modes,
with one-byte-short and exact-capacity output buffers. K writes
argument pairs only after every typed append succeeds.

[Observed] The seed-23 repeat on fragment, command_value and display
refused 36 of 36 edits with no timeout. Two edits failed after one
second. I put those edits at display line 124 and fragment line 40
in separate copies of the production join. Both gave
`expected exclusive upper bound '..<'` from laser check. The original
survivors at command_value lines 153 and 154 and display line 49
were refused after 53, 65 and 51 seconds. The reduced input digest
recomputed by repro/sweep.py equals all three records from sample.sh.
The new step after receipt generation verifies those records separately
from the full run at 3d17abacc9. No earlier sweep is in that total.

[Observed] The clean local clone of 3d17abacc9 passed the full check
on compiler 3214567e49. The index hash before and after the check
was 3dc507bf8792b5de3a7b1883b3ad8e7b79abce6d6dca48c081ac2ebb36667142.
Both compiler binaries retained their original hashes. The Rust-free
build reproduced the exact joined source and Wasm bytes. Lean left
2,285 residuals out of 5,172 sites on each target. See REPORT.md
for the test counts, host, timing, memory and open source ranges.

[Observed] The first receipt failed the independent assertion
`len(calls['detected_skips'])==calls['adapter_entries']+1`. The
62 individual skips and whole skip were recorded correctly. A local
name reused by the bake tests left a count of 12. I reran the fixed
evidence writer on the completed clean build. A diff shows exactly
one changed field, adapter_entries from 12 to 62. The writer now
checks the count against both controls and the installed inventory
against the union of the two runtime traces. The independent script
verified the receipt, the unchanged tests and all nine coverage rows.

[Observed] The original sample directory reproduced the full staging
digest in each of the three .inputs records. The additional replay
digest uses those same files except the post-Cargo receipt writer
which is never imported or invoked in a fault trial. The current
checkout matches each replay digest. Changing the committed vectors
in a separate checkout prevented reuse of the recorded count.

## Independent audit of aa4e82d684

[Observed] The audit used e91e8a5136 with World and the shared Store
meter from aa4e82d684. Its LSR0102 reported GsPresentWork at lines
9741 and 4852. The earlier lane change in 72de2976c9 already applied
with_meter. I now check uniqueness of that record explicitly. I also
changed the World layout in memory. The helper stopped with
`Store meter and World disagree on GsPresentWork`. The current join
has 11,079 lines, one meter declaration and one gd_describe. A
second projection from the published manifests reproduced its bytes.

[Observed] Stock Rust answered sixteen more cases in edge_command.
I verified that all non-edge rows and the first 36 edge answers
stayed byte-identical. With 52 edge payloads, the graph includes an
enum whose last member refers to node 999 and another with two
different members for the same tag. The child error names value.far.
The duplicate-tag bool refusal names value.flag at byte four.
Seeded changes 201, 202 and 220 through 224 each gave zero in
optimized native, ASan/UBSan and Pilot. The complete unmutated
replay passed 578 of 578 and all 231 targeted changes failed.
The shortened enum table case also failed when bounds8 removed
the guard for the whole member range.

[Observed] I added an editable loan of GcContentQueued in seeds.lsrk.
The first test driver reported LSR0107 on take for a row slice and
LSR1003 for reacquiring write access after the read loan. The working
test uses a fixed array for the retained rows and checks the prefix
length before lending them. The Cargo adapter lends the vector once
for compaction, then truncates it to the returned count. In the
separate replay the adapted reference reproduced all 519 rows,
including two resolutions with sharing and five without sharing.

[Observed] The first seed-31 run reported `1 SURVIVED` in seeds.lsrk
and `2 SURVIVED` in command_value.lsrk. The second swap originally
never ran with three retained rows. Replacing count-1-j with
count-1+j now fails on the four-row case with a spare fifth row.
The invalid diagnostic frame now points to the incomplete second
node of an eight-word table. It must return GC_CONTENT_NONE even
when that node's first two words are available. The valid path is
also tested with exact and one-byte-short output space. Both faults
failed in all three engines. The guard on the return path at line
124 is redundant after a successful push and pop. Its argument is
in mutation-survivors.tsv. The repeat exited 1 for that one equivalent
change, refused the other 35 and reported zero timeouts. Its fast
stage rejected 12 root, eight command and ten display edits.

[Observed] The first clone at cc72dea0c8 built both targets. I stopped
that check after the Wasm build to include the new regressions and
sample receipts in a fresh clone of 754620623b. The independent build
with RUST_TREE unset reproduced the joined source and 237,915-byte
Wasm from that second clone. Both targets approved 2,894 of 5,183
sites and kept 2,289 residual checks. The eight generated comparisons
reproduced their previous totals. The offline repository gate passed
22 budget tests, issue formatting and 2,371 references in 337 LLP
documents. See REPORT.md for the benchmark and coverage totals.

[Observed] The fresh full check at 754620623b returned zero. The
working tree remained clean. Its index hash and both compiler binary
hashes were unchanged. An independent comparison reconstructed all
102 production and provider files, ten shared modules, the wire writer
and three History declarations. The resulting source and vector hashes
match evidence.json. The original four Rust test files were identical
to the pinned files. All 55 assigned tests reached K. Cargo reached
60 bindings. The separate harness covered three more, and the union
was exactly the set of 63 individual bypasses and 63 replacement
controls. A separate run detected all five substitutions in
repro/substitute.sh. The combined group ledger contained each of the
nine assigned paths once, with matching status, kind, rung and line
count. Each of the four partial files still needs its host interfaces.

## Shared K providers on 9103dc16d5

[Observed] The previous records comparison now passes. The lead's
oracle/providers.py proceeds to shared/lerp.lsrk and reports a mismatch
against game/math. Content's projection contains no lerp import. A
second reconstruction from 110 files, 28 shared modules, the Wire and
Reads generators and the three History declarations reproduced all
15,424 lines of the verified join. Both targets approved 4,064 of
7,513 sites and retained 3,449 checks. The group build with RUST_TREE
unset reproduced the source, generated Rust ABI and 320,460-byte Wasm.

[Observed] The owner calls the shared maker with its argument state
and a detached slot. A supplied Blob uses the identity resolver. A
mismatched digest leaves every observed word unchanged. On success
the temporary bytes and the input can both be overwritten. The shared
slot stores the canonical prefix with the value and its borrowed span
excludes that prefix. An early attempt to call make from within the
owner failed with LSR0102. A single seal entry handles both variants.

[Observed] The first resource test rejected a valid declaration in all
three arms. The shared decoder needs a header plus eight words per wire
byte before it compacts the shape. I increased the bounded work array
from 128 to 192 words for the longest 19-byte header. The lifecycle
game's full description export and digest 6494627847387846465 matched.
The caller identifies the bound list and passes body keys 2 and 3.
A different list with a matching ID retains its registered operations.

[Observed] The first Style test expected a short u32 to fail at zero.
Game Data reports the end of the available bytes, so three bytes give
offset three. The corrected test passed. The seeded corpus compared
1,000,000 reads, of which 111,111 succeeded, with the original derived
Rust implementation. Every input also tested replacement of a held
entry and the exact canonical bytes. Erasing a successful Style answer
initially went undetected. The frame still ran the same number of
scopes. Requiring the stock law's one changed output detects that edit.

[Observed] The look error bridge preserves both the formatted text
and the tagged receipt from the original Fragment. The wire encodes a
borrowed and owned string under the same tag. The host also checks the
Rust variants against the recorded arguments. E0751 takes borrowed
row and owned key, E0754 takes two borrowed type names. E0752 and E0753
carry pairs of unsigned numbers. A comparison against the earlier
vector file first reported a difference at line 391, the first added
look diagnostic. Reharvesting from stock added nine error observations
and one lifecycle description. Removing only those lines reproduced
the previous 519 lines byte for byte.

[Observed] The look recorder receives the active flag and actual debug
fault bits. It examines the prior Look triples in the selected bank
and suppresses duplicate acquisitions. Only a new triple is appended
to the mixed dependency list in Rust. The direct import case covers
outside and active reads, repeated and distinct keys, a short loan,
no request and MissResource. The bridge currently projects existing
Look entries on each read. Retaining a shared bank through the frame
would remove that conversion.

[Observed] A scratch replay run without a pin file passed the intermediate
589 cases and detected its mutations, then stopped at exact3-pin during
receipt generation. The clean group check provides both pins before
compilation. The final replay includes the two additional look tests.
The first edit of the standalone fast driver had a stray quote after the
seeds branch. It was corrected before the sweep began.

[Observed] Seed 37 first left three recorder edits undetected. A two-word
loan failed both the size and divisibility conditions. The new cases
also pass lengths zero, one, four and five. In particular four words
expose the change from or to and. I included the same fault in the main
replay. Repeating the five production files gave 38 refusals, 36 in the
fast stage. Both remaining edits are equivalent for op 16 as documented
in mutation-survivors.tsv. Both sweeps exited 1, with no timeouts.

[Observed] The initial fresh clone of d93f22ea6c ran before the sweep
receipts were committed. After its Rust and K tests the final hash
verification stopped with FileNotFoundError for oracle/sample-11-inputs.tsv.
I repeated the whole check with new caches in a clean sparse clone of
9de89d5fd3 after integrating 31a620780c. The new check passed, including
the receipt verification and 243 targeted mutations. The compiler and
checker hashes and the index hash were unchanged across the run. The two
runs produced identical production K, Rust ABI, Wasm and stock vectors.
The extra ten answer corruption controls used the first build. They
all failed the designated observations. The wider provider check still
stops on the lead's lerp copy. All nine ledger rows and 3,711 newlines
matched the assigned paths.

[Observed] The closed owner is a separate build. The lifecycle metadata
and Style constructor and reader execute in the harvested game. Only
the new Look recorder and Fragment entries have independent Cargo test
hits. No evidence supports moving a partial row to complete. Nine timed
pairs for 20,000 content hashes had medians of 6,200,607 ns in Rust and
7,778,295 ns in K with identical checksums. Peak RSS was 10,752 KiB.

## Published Content interfaces at 2eb275736a

[Observed] The provider comparison passes including the earlier
records and lerp discrepancies. The subsequent merge through 6af607bf61
left game/core and the compiler pin unchanged. The joined projection
now includes the lead's save parser, capture operations and publication
name table. Selecting by identifiers in comments originally pulled in
the Looks projection module through a documentation link. Removing
comments from the dependency scan avoided that unrelated import.
The independent K import check retains the original files unchanged.

[Observed] For a supplied Blob, the closed harness passes the original
save and the history's pending triple. K parses the resource directory,
resolves the active and pending payloads, and captures the active slot.
It advances the session to the edit tick, restores the old payload
and digest together, retires both claims and checks for zero pool use.
The restore tests include an empty slot and a missing pending digest.
The stock harness confirms E0492 and the resolution count of two.
This specialization assumes one registered supplied Blob and one edit.
The live adapter also passes its open source plan through
gc_initialised_check before resolving any maker.

[Observed] The description builder can reuse the previous word banks.
A single uncommitted nine-word row suffices for interning. The asset
projection uses the same seven-word bank for incoming and committed
rows because declaration proceeds in order. The stock and adapted
harness export identical description bytes including the trailing digest.
The derived Core description wire shape also matches. Rust still reflects
the game's types and provides each concrete constructor and About tree.

[Observed] The first direct Style decoder test failed on a valid input.
The graph placement reserves GDS_HEAD plus eight words per wire byte
before decoding. Its 18-byte input needs at least 156 words. A 160-word
array now provides the scratch loan. The checked listing and row decoder
cover the two bound tag-zero records. Invalid lengths and a different
row name refuse. Authoring eligibility and whole-list duplicate detection
still precede the per-type construction pass. Counted remains a typed
callback because decoding a second time would change its externally
observable work.

[Observed] The bake provider can also reject a hand-built directory
out of order. Rust compares only the description at admission and runs a
binary search later. K preserves that contract with a digest-only retry
for this case and retains the original loan width for subsequent reads.
The scope tests check omitted, stale, valid and unordered directories,
including the difference in dependency recording between view and global.

[Observed] The updated check finished on 3214567e49. Ten million
generated inputs include a million saved lifecycle cases, with 250,228
successful restores. Missing pending content was compared by code.
Truncated and extended saves were compared by acceptance, with one
common malformed status. The generated inputs cover the closed format.
The caller still supplies the history triple and the admitted game
binding. A second build without RUST_TREE reproduced the joined source,
Rust bindings and 433,609-byte Wasm image. Both targets approved 5,025
of 9,217 sites. The standalone release benchmark used the release
branch of check.sh with this independent build. Median times for
20,000 content hashes were 6,905,162 ns in Rust and 9,005,366 ns in K.
The combined peak was 10,752 KiB.

[Observed] The first seed-43 sample began while the adapter still
passed a scope by value instead of borrowing the generated record.
After correcting that call and expanding the bounds tests, I stopped
the preliminary run and repeated the five-file sweep. The final sweep
exited 1 on four equivalent mutations. No mutation timed out. The
verifier reproduced every input hash. The main check detected all 257
targeted faults and the separate eight guard removals. All 55 assigned
tests reached K. Cargo reached 64 distinct entries and the additional
harness supplied eight more. The check detected both the early return
and the post-call wrong answer at every one of the 72 entries.
