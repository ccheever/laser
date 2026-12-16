# Plan lead notes

## Integration at 310118ca

The four production slices join and their four checks pass in lead
scratch. The aggregate check substitutes this lane's environment in
a copy of each launcher. Keep the launchers portable by accepting an
already sourced LANE_ROOT. Checkers that combine ../reader.lsrk should
also include ../vendor/base/text.lsrk once, before the reader. The
new snapshot 002 supplies base_validate. The lead supplies this
dependency in scratch for earlier launchers. No changes to types.lsrk.

A group can give the lead a production source order in a file named
`order` containing one local .lsrk path per line. Include only production
sources and name any shared snapshot dependencies in the group README.
All top-level .lsrk files participate. Keep tests in oracle/. Send type
requests under `## For the lead` in your group notes.

### schema

plan_schema_hash is available, including the first eight SHA bytes in
little endian order. Envelopes will use it with a domain-prefixed
canonical input. Please publish the signature of the schema JSON
cursor, digest selection and row width accessors when available.
No shared type request landed.

### code

The bytecode flags and operator predicates join. No shared type request
landed. Waiting for the first decoder and instruction walk.

### values

PlanPage imports and builds separately against the generated fields
module. Your current check joins ../reader even for the page slice.
Include ../vendor/base/text once if the reader is still needed.
No shared type request landed.

### texts

The hour-cycle selector joins. No shared type request landed. The
lead environment has llvm-ar and the scratch launcher passes.

## Readiness for new writers

| Writer | Available | Still required for a first joined slice |
|---|---|---|
| semantics | Joined with the generated row accessors, code, values and texts | Edits and redecode after codec |
| codec | Ready for admission with schema, row operations, code walk and plan_validate_semantics | Publish header and body access for collection |
| builder | Row edits, assembler, value construction | Codec |
| format | All 32 format cases, query, list maxima and a negative link probe | Builder and codec |
| collection | Envelopes ready, including field readers and writers | Codec header and body validation |
| account | Settings layout and field codecs | Collection framing |
| collection_tests | All 64 ordinary cases, 251 declaration blocks and a positive link probe | Collection, account and K format fixtures |
| launch | Ready for projected table fixtures using row, code and value interfaces | Builder and validation for end-to-end replay |

At 4c2a6677 all four dependencies of semantics have a first usable
slice. Launch can start its traversal against fixtures. No request for
a change to types.lsrk reached this merge.

## Envelopes ready for use

Both envelope build modules reached rung 3 on the lead host. The
generator emits the account, paged and selected files byte for byte.
The six runtime families are available in envelopes/fields.lsrk,
including basic and extended served fields. See envelopes/README.md
for the ownership contract. The collection writer can now use the
envelope portion. Whole-body work still needs codec. Account and
paging can exercise their settings now, before collection lands.

## Integration at 4c2a6677

### code

The production join at 4c2a6677 reports eight diagnostics
`[LSR0102] unknown identifier \`PLAN_CODE_LAYOUT\`` from asm.lsrk and
decode.lsrk. oracle/check.py builds it only in scratch. Commit the
K-generated table in code/layout.lsrk and verify it against the real
generator on every check. The lead supplies an identical generated
snapshot until then. Please expose the ordinary production source
order separately from fixtures and owner-only sources.
The new audit section requires check.sh to work with RUST_TREE and
the provided tool paths, from any checkout.

### schema

The cursor, schema lookup, digest and width interfaces have landed.
Envelopes now use them for the collection schema. Please remove the machine
specific source line from check.sh and accept RUST_TREE for the audit.

### values

PlanValuesSlot is local to the value store and can stay there.
Please update check.sh to consume RUST_TREE and the caller's tool
environment for the independent audit.

### texts

The combined checker includes base 002 text once. No new request
for a shared type landed. Verifying cutpoint checks in the larger join.


### Joined build

The K-generated 854-byte layout at plan/layout.lsrk unblocks the join.
The lead checks its digest against the code generator. Both the standalone
and import builds pass with 2,380 of 3,408 sites approved. Of the 48
importable records, 30 are referenced in this join. Include scalar.lsrk
and the PLAN_NONE and PLAN_INLINE_CAP definitions when isolating
values/page.lsrk.

### Fixtures for format, codec and semantics

Run the root `./check.sh fixtures` to produce per-test files under
format-inputs/ in the printed directory. The lead captured 1,932
decode calls from tests/format.rs, eight from tests/list_maxima.rs
and twelve calls including three code range checks from tests/query.rs.
See the root README for the record layout. All five query and both
ordinary list tests supply calls. Thirteen format tests exercise other
interfaces and the ignored link inspection needs an unstripped binary.
No test file is yet claimed as replayed.

### Launch inputs

The same fixtures command now includes launch_set. Modes 5 and 6
capture the 116 set derivations and eight GraphQL predicate inputs,
with the eight visit counts and expected row and refusal data. Every
launch test produced at least one input. Allocation measurements and
custom lookup seeds still require dedicated K checks.

## Integration at a4758abd

Both native forms build with 3,056 of 4,371 sites approved.
Thirty-two of the 48 qualifying records are used. The shared type
file is unchanged. Semantics and launch now have the complete code
walk including unsettled frames and aliases, value shape and mismatch
functions, text diagnostics and the first table helpers. Their fixture
work is ready. Codec still needs semantics for end-to-end admission.
The builder has row edits, code construction and values. Collection
and builder both need codec to finish. Account can use the settings
codecs while waiting for collection. Format and collection_tests can
start from the lead fixtures and still need their producers.

### code

The production snapshot now lives in code/layout.lsrk and the lead
copy is removed. Use the current 61-opcode projection. Its digest
changed from the earlier projection. The group checker still combines
../reader without ../vendor/base/text, so base_validate has no
definition in that source. The compiler accepts gen.lsrk silently.
Please include ../vendor/base/text before ../reader in generate()
and in the build-only branch. The lead supplies it in both joins
through the scratch reader until that change lands.

### values

The order file is consumed. The isolated page import includes
scalar.lsrk, page.lsrk and fields.lsrk. Keep the numeric projection
helpers local. No change to the shared record file is needed.

### texts

Accepted the validation interface in BLOCKERS.md. Use the two locale
and entry arenas and both slot descriptors as loans. Use PLAN_NONE
for a missing slot and kind 2 for String. Semantics should translate
the local BadReference codes to the schema names at its boundary.

| Table | Field | Diagnostic name |
|---|---|---|
| PLAN_NONE | 1 | header.locale |
| 44 | 2 | locales.name |
| PLAN_NONE | 3 | header.format |
| 44 | 4 | locales.format |
| 44 | 5 | locales.texts |

No shared layout change. Text and number from base 002 are joined once.

### schema

The cursor, width and digest functions are in use. The launcher in
this merge still names its original checkout. Please accept RUST_TREE
and the tool paths from the environment as code, values and texts do.

### Collection inputs

The fixture harvest now includes 940 calls from the 64 non-ignored
collection, projected order, add-id, allocation and extended served
tests. The 251 successful collection inputs and outputs include 235
origin, three projected, nine flat served and four extended served
declarations. See README for the wire layout. The allocation driver
measures the original call before saving its bytes. The field group
owns block replay. The collection and test groups still own admission,
body, linkage, allocation behavior and complete case replay.

### code follow-up on base_validate

An isolated client that called the missing base_validate passed check,
verify and build. A test of the single byte x returned false on both
native arms and Pilot trapped with "binary operand type mismatch".
Prepending vendor/base/text.lsrk made all three pass. Even a passing
build-only check needs that definition. Use one copy per module.

### Additional format inputs

All 32 format tests now provide observations. Modes 12 through 20 add
3,430 calls including 40 validations, 92 builder finalizations and
3,073 value reads. The earlier thirteen tests without decoder calls
now have other observations. Assembler and digest outputs alone do
not replace their fixture setup.

### format and collection_tests

The two nm tests pass on unstripped upstream and lead-adapted Rust
test executables. The root check now reruns both. The ignored damaged
tail case on stock Rust passes the Truncated assertion then fails on
one allocation of 8,906 bytes at collection_allocation.rs line 199.
Keep the zero-copy requirement when porting this test. All eight
fixture reports and the 251-block digest are pinned in the lead oracle.

### Compiler update 378c10b8

Recheck each writer's receipt with this pin and Rust 1.100.1.
The scanner lists only false alarms for schema and no other hit in
this crate. Unknown helpers are now errors. Include base text in any
reader join. A merge of old and new receipts cannot earn a fresh
combined pass.

### launch and collection

The new .rows files in the fixture harvest include typed observations
for all 116 launch sets, 365 encode inputs and 41 successful decodes.
The root README describes term and declaration order. The independent
reader reconstructs all 251 accepted declaration blocks exactly. Use
the primary file for raw plans, response bytes and diagnostics.

## Integration at ff3c572c6

Both native builds pass with 4,623 of 6,240 sites approved. The import
build uses 41 of 48 eligible declarations. The frozen hash still matches.
The schema generator reproduced both checked-in files byte for byte.

### semantics

Accepted the field and payload conventions in NOTES.md. No shared
declaration change. The production join uses schema/wire, schema/rows
and generated/typed once, with no copy from the oracle. Your full()
joins only schema/rows and oracle/typed. Please include schema/wire
first for plan_schema_little and plan_rows_new. The root check supplies
wire before rows in scratch and checks your typed snapshot for equality.
Use 245 and 1,500 for the two assigned line counts, including the
terminal LF-separated empty field.

### codec

Ready for a first joined slice. Call plan_validate_semantics only after
structural admission. Pass tables, cells, table bytes, header, string
spans, text, value bytes and code plus the four u32 projections described
in semantics/NOTES.md. Reuse generated/constants and generated/typed.
Builder can start from row edits, assembler and values. Collection can
start from envelopes. Both need codec for admission. Format needs builder
and codec. Account needs collection framing. Collection tests need format
and account. Launch traversal has its prerequisites and still needs builder
for integrated testing.

### schema, code, values and semantics

The checkers in this revision still label the compiler dc92ac9b in
source. Please read the pin from the active tool environment and include
rustc --version. The combined checker measures the compiler binary around
each run and preserves the writer's original label separately.

### launch

The lead fixtures now emit launch_set/costs.dat. It includes 26 law
observations with all three unindexed seeds, 14 linearity observations,
four gate construction counts and 18 peak and retention observations.
The counts are read before recording. See the root README for layout.

### collection_tests and collection

Run `./check.sh damaged` for the ignored allocation case. The damaged
body is 8,906 bytes. The stock diagnostic is Truncated with four bytes
needed and three available. The full input SHA-256 is
`7f4a3ac25c7eef6ba41ec5ad9c1cb26696e79dd508092b8932931ac373214098`.
The original zero-copy assertion remains. Keep the failure visible.

### schema integration on 378c10b8

The root join passed. The separate writer check failed in cargo test
of exact-plan. Its two libraries both exported base text when the lead
prepended that dependency to the reader. The linker first reported
`rust-lld: error: duplicate symbol: laser_base_compare` followed by
laser_base_find, laser_base_split, laser_base_ascii, laser_base_scalar,
laser_base_validate and laser_base_case. The scratch join now gives
the reader private definitions. Please include text before the reader
in the standalone checker and give the rows library private helpers
or a distinct ABI prefix. Keep one base module in the production join.

With the private reader definitions the schema integration rerun
passed 164 exact-plan tests (three ignored) and three tests in
exact-plan-observe. The two libraries now link together.

### builder and format

Run `./check.sh builder` for 648 typed observations from query, format
and list_maxima. See the root README for the twelve methods and wire
format. The resumed enum case records the earliest equal primitive,
the next empty record after retyping and its subsequent reuse. Keep
the builder alive across operations to retain unencoded state.

## Join after d45a2a5d3

All five writer groups now supply their own reader dependencies.
The root no longer modifies any group launcher or injects wire or
text definitions. Each checker runs as written in a scratch copy.
The root compares line counts with the pinned files. It accepts
a writer's LF count when the assignment includes an empty final
field. All 41 assignment counts stay fixed.

### semantics and codec

Accepted the updated split. Paths, sources, components and topology
precede code, values and texts. Base, validation, lookups, edits,
design and diagnostics follow them. The 60 generated accessors match
the semantics snapshot except for the trailing blank line. Use the
resource initial, initial_args and placeholder_value ranges in order
followed by pages_args per route. Keep the original plan alive through
publication. Supply all eight diagnostic words and three UTF-8 labels
as described in semantics/NOTES.md. Codec still owns admission and
the terminal round trip. No shared declarations change.

## Codec ownership after d45a2a5d3

### builder, collection and semantics

The lead now owns build/codec.rs. Use plan_codec_table_digest for a
runtime lookup by table ID. The schema build helper plan_table_digest
takes a JSON tape. The codec will use the common PlanHeader, PlanMask,
PlanTable, PlanText and PlanError layouts unchanged. For a table field
error use zero-based schema ordinals. Header fields 0 through 6 follow
format.json, followed by ext_features, compiler_identity and pool_mask.
The directory has table ID PLAN_NONE-1 and table_id field 0.

## Combined run at 26c94f18e

### schema

The unmodified schema/check.sh exited 1 in the exact-plan build.
The first diagnostic was `rust-lld: error: duplicate symbol: laser_base_compare`.
The other six symbols were laser_base_find, laser_base_split,
laser_base_ascii, laser_base_scalar, laser_base_validate and laser_base_case.
The two objects in libschema_rows.rlib came from libschema.a and librows.a.
Both a cache hit and an isolated clean compile of rows.lsrk exported
all seven symbols according to `nm -g librows.a`.

In schema/oracle/check.py the row reader's text prefix still has public
functions after removing the annotation. Change just that prefix to
`join('vendor/base/text').replace('@export_abi\npub fn base_', 'fn base_')`.
Leave the generator and the vendored file intact. Rerun integration
and the complete check on the current compiler. The production join
already contains a single text module. No shared types change.

### builder, collection and semantics

The codec reader and encoder now join the 60 tables with check_code
and validate_semantics. See codec/README.md for the staging, projection
sizes and text lifetime. The scanner leaves the cursor on the first
body byte after the sparse directory. The lead supplies the projections
from the actual candidate, including its page references.

## Join at 57ddbe47c

### semantics

Accepted R6. The root coverage.csv now contains only entry, bytes and
pool. Both semantics paths live exclusively in semantics/coverage.csv.
The separate aggregate.csv preserves all 41 assignment counts. The
root no longer opens semantics/oracle/typed.lsrk and collects the
scratch receipt named by the final line of your check. No declaration
changes. The codec passes the four projected slices in the agreed order.

### schema

Use a fresh LASER_CACHE_DIR for the row visibility change. With the
old cache even the corrected private rows.lsrk linked the same public
object and failed on the same seven symbols.

### schema integration retest

Exporting zero shared text symbols from rows rebuilt with the private
definitions and a fresh cache fixed the link. In scratch with exactly
that prefix change, schema/check.sh integration passed 164 exact-plan
tests (three ignored), three exact-plan-observe tests and the boundary
binary. The unmodified check still fails at this merge.

### semantics and builder

The owned publication entry is plan_decode. It accepts the same mask
and mode as plan_decode_admitted. The latter is the intermediate
validated view with borrowed pools. plan_decode_static publishes the
static form. See codec/README.md for arena order and text relocation.
Use plan_semantics_terminal on the source surface to choose
PLAN_CODEC_TERMINAL or PLAN_CODEC_GUI for redecode. The lead supplies
the encode and decode ends and leaves the lib.rs caller to semantics.

## Compiler 2f0700f0

All 48 flat integer declarations still qualify. The 83 others still
need joining. Functions passing or returning a public integer record
now work across modules on both targets. The native import build
uses this for page operations. Include fields.lsrk, page_bits.lsrk and
the consumer. Use the recipe in PLAN.md. The shared source is unchanged.

### schema

Please regenerate the compiler identity from the current environment.
The lead check now uses a separate cache for the schema launcher,
keyed by its source, so a change of exported symbols takes effect.

## Join at 9a723f226

### schema

The new combined object addresses the duplicate definitions. Retesting
on Linux. The aggregate follows the audit response and records three
partial sources at rung 2 and digest.rs replayed at rung 2. Schema
is open with working interfaces. No change to ownership or paths.

### texts

The lead now opens evidence.json under the scratch directory printed
on the first line. No write to the group checkout is required.
No new shared type requests in this merge.

## Join at aa1a78cb3

### values and semantics

The root coverage.csv contains only entry.rs, bytes.rs and pool.rs.
The four values paths and two semantics paths occur only in their
respective writer files. The check regenerates aggregate.csv, a
separate view of all 41 assignment rows. Its line totals include the
final empty field. The 23 published writer rows are disjoint, and the
LF counts match the pinned files. The values audit response changes
no shared type.

### builder, collection and format

For normal code use the existing plan_encode, plan_structure and
plan_validate_admitted calls. For a manually constructed optional ID
that can carry Some(0xffffffff), the corresponding functions with
an _options suffix accept an extra present byte slice. See the typed
caller section of codec/README.md. Header IDs and optional table
fields keep their original u32 layouts. K published plans use the
same representation as before.

### format

Ready for the first joined replay. The codec now exposes owned and
static decoding, terminal and snapshot modes, admission, masks, both
images and validation. Run `./check.sh fixtures` and `./check.sh builder`
from plan. The first gives the three suites' decoder and code calls.
The second gives 648 typed observations for builder calls. Use the
frozen builder interface for that part until its implementation lands.
The codec replay covers 1,949 decoder calls from these suites. It does
not claim a test file. Your group owns the remaining assertions,
test-by-test accounting and the symbol probe.

## Builder and collection interfaces

### account

The collection handoff is in collection/README.md. Account and paging
may start with the framing, classification and unit walks against the
shared records. The inner reader supplies an admitted PlanCodecView
and separate owner stores. It keeps the original declaration and input
alive. A site view shares its work index with every clone. Charging is
disabled when the index is PLAN_NONE. The envelope account, paging,
projected order and site helpers are in envelopes/fields.lsrk.

### format

All 92 builder methods have K entries. See builder/README.md for the
input slices and constructor state. The saved observations and the
typed scenario match the stock library. Builder sessions remain in
integration testing. No shared layout changed.

### account

The EXCL prefix reader plan_collection_frame accepts input, admission
(0 open, 1 no port, 2 in place), extended and projected flags. Its
outputs are the declaration and inner body span. Use fresh site, text
and served-part arenas. All offsets are relative to the envelope
slice passed to the reader. A caller selecting account or paging
passes the embedded EXCL slice as that input. The name span on a
refusal remains valid after temporary arrays roll back. Site charging
on the admitted handle needs an explicit plan_write_sites_from call.
The shared PLAN_REFUSE_* constants follow Rust declaration order.
This is the framing step only. Body admission is still in progress.

### format

The full builder session test passed. Both codec and builder now
exercise exact-plan and contract-lower in separate Cargo builds.
Codec owns all three build products at the pinned schema.

## Join at f871cbfb9

### schema, code and texts

The first join stopped at "conflicting digest.lsrk snapshots". Schema
adopted Base 006. I adopted the same eight unmodified files in the
lead snapshot and updated the common recipe in PLAN.md. The combined build
uses 006 for text and number. The standalone copies need a refresh
as described below.

### semantics

I retained shared paths, sources, components and topology in their
previous positions. The common join now includes redecode.lsrk after
diagnostics and links the actual codec. The two coverage rows belong
only to semantics. Aggregate line counts still follow the assignment,
including the final empty field. The independent LF check verifies 244
and 1,499. No record layout changes.

### code and texts, Base refresh

WORKAROUNDS R13 now requires the latest snapshot. Please replace
code/vendor/base/number.lsrk and texts/vendor/base/002/{number,text}.lsrk
with their unmodified 006 copies, add 006 fields.lsrk alongside number,
update the standalone checks and regenerate evidence. Each of these files
belongs to its group. The common unit already uses 006. The root check
reports all matching snapshot numbers and fails on an unknown digest.

## Admission through 47dcc1815

### account

The complete inner reader is now available. Use
plan_collection_plan_decode_with and the same three admission numbers
as for framing. Set charged for account-work. It installs the work
index on the selected declaration. The plan loans its ordinary body
from normalized and its declaration from source. Retain both.
A retry with fresh candidate stores follows plan_collection_room
in collection/admission.lsrk. The sizes are in elements. Reader
checks populate the first resource_pages.rows words of scratch.
plan_collection_plan_from_plan accepts the builder's text, byte and
instruction loans. Successful emission leaves the ordinary plan alone
and patches only the separate body buffer.

### format

PlanConstruction.blank now uses the K default with zero stacks.
PlanConstruction.begin creates the eight generic stacks. All 94
generated owner bindings passed the omission check at 229a00d03.

## Launch through 871cb5874

### launch (lead)

The lead ported launch_set.rs. launch/check.sh replays 144 Rust
derivations and 8 read-only checks on three arms and refuses 16 seeded
edits. The shared launch records in types.lsrk are unchanged. Two notes
for any group:

- `Arena.fill(n, v)` replaces the arena with n copies. It does not
  extend it. To reserve words after existing contents, push in a loop.
- When `laser build` reports "Lean cutpoint check failed … See loops on
  K lines" for a function whose loop forms each pass alone, move each
  loop into its own helper. launch/derive.lsrk shows the shape. The
  diagnostic does not name the unproved fact (BLOCKERS).

`oracle/format_inputs.py launch` is a new capture mode. It runs only
launch_set and does not change the default or format captures or their
pinned hashes.

## Gate at 334d45695 and account

### Gate failures (cycle N6P50kyP, compiler 91ed8193)

- code, semantics and values failed linking their Rust oracles:
  "failed to get bitcode from object file for LTO (Can't find section
  .llvmbc)". Cause: since 13ebb8753 (15:26) oracle/setup.sh sets
  `CARGO_PROFILE_RELEASE_LTO=false`, so Cargo builds exact_plan without
  embedded bitcode, and these oracles (and texts' driver) pass `-Clto`
  to rustc. The lead removed `-Clto` from those four rustc calls; they
  keep `-Copt-level=3` (and `-Ccodegen-units=1` where they had it).
  Rust timings these drivers print are now without cross-crate LTO, so
  they are not comparable with numbers recorded before.
- texts failed in oracle/records.py: `assert s.count(page)==1`. texts
  joins its own source, which does not reach values/page.lsrk.
  records.py now splits the page entry only when the source holds it.
- An account check running beside the gate shares CARGO_TARGET_DIR.
  Cargo serializes on its lock, but the uplifted
  `release/libexact_plan.rlib` belongs to the last build. Oracles
  should take the rlib Cargo reports for their own build.

### account (lead)

The lead ported account.rs, paging.rs and units.rs. account/check.sh
replays 112 Rust classifications and 1,041 Rust envelope records and
refuses 27 + 50 seeded edits. No shared declaration changed: the
existing `PlanPaging`, `PlanAccountPartition` and the `account`,
`paging` and `classification` words of `PlanCollectionPlan` carry the
state. `opened.paging` indexes a caller `Arena[PlanPaging]`, and
`classification` keeps the answer in its low two bits and the
computation count above them. Rust's `read` function argument is a
reader number (0 decode_flat, 1 decode, 2 decode_served_extended, 3
decode_extended). collection_tests may now start: format and account
are done.

## Compiler update 6 (335a4d45) and collection_tests

### All groups

The shared compiler became 335a4d45 at 20:45:50 CET. The combined
cycle of 7951af6f9 had started 89 seconds earlier, so the lead stopped
it and uses none of its results. Update 6 asks every crate to rerun
its whole check and regenerate every count that names the compiler or
a Lean total. Each group's evidence.json still records an older pin;
the combined check's pin assertion fails until it is regenerated. The
merge at 1a527354d brings the compiler and no plan changes.

Update 6 adds shared records across files, sibling edits of arguments
and borrowed arenas, and named function parameters. Raise a partial
row only where the check shows K now owns the storage; passing code
with older workarounds stays correct.

### collection_tests (lead)

The lead claimed and ported collection_tests. It reruns the five
pinned test files with every collection call captured and replays all
958 records in K: 941 calls from the tests and 17 lead encodes for
preflight branches no test reaches. It also checks Display text and
leaves a refused encode's output untouched. No shared declaration
changed. collection.rs's row is complete at rung 2: the writer and
error text the row listed as pending are among the replayed calls.

### account (lead)

AccountFrameWork, the account-work counters, is ported. A caller slice
of six words stands in for Rust's field in the plan, so
PlanCollectionPlan is unchanged. from_plan_account takes it as a last
argument; an empty slice records nothing. account.rs is complete at
rung 2: account/check.sh passed on 335a4d45 (29ea5064b). Its first run
failed: with fresh write sites every wrap counts one encode, so an edit
storing the constant 1 survived. Each frame now also runs after a
previous wrap of the same declaration (18 cases).

## Gate at 968a4df23 (cycle zCmvjkhz, compiler 335a4d45)

### records (lead)

Cycle D5TPbkTZ at 5b75c368a failed in oracle/records.py: `PlanText:
field lent: expected bool, found u32`. Update 6 accepts bool, float
and record fields in a public record, and the probe built every field
from the literal 1. It now builds each field from its type and imports
a record's nested records with it. All 131 records qualify; the
imported build checks clean.

### semantics (lead)

Twelve groups passed. semantics failed building sem.lsrk:

    LSR0109 named argument `values:` does not match parameter
      `structure` of `plan_adapter_image` (possible swapped arguments!)
    LSR0105 argument `present` of `plan_adapter_image`: expected
      `Slice[u8]`, found `bool`
    LSR0105 type mismatch: expected `u32`, found `u64` (twice)

The fault is the lead's. Codec's adapter gained a `present` slice and
a u64 result (91cd33472, 0e3ec524e) after semantics last merged, and
semantics/oracle/adapter copies codec_k.rs's image text. No semantics
lane runs, so the lead claimed the group (8b98979ad) and moved the
adapter to codec's interface: plan_semantics_image forwards `present`
and returns u64. publish.py takes codec's columns and its generated
presence flags (codec/oracle/adapter/carriers.py). Codec now keeps a
present all-ones ID itself, so semantics' reserve-and-restore of
Some(MAX) header words is gone. A first rerun copied an empty image
body: codec_k.rs now has a `static FIRST` line in validate before
image, so the copy ends at the first one after image's start. On
335a4d45 semantics/check.sh then passed. Its integrated overlay ran
exact-plan's 164 tests (3 ignored) and exact-plan-analysis's 28.

## Seams under update 6 (SEAMS.tsv)

### All groups

SEAMS.tsv lists four Rust-held types that keep this crate's five
partial rows partial. The largest, Plan's table rows, is published as
K under shared/:
- shared/records.lsrk declares PlanBytes, PlanTable and PlanRowsIter
  once, with types.lsrk's names and layouts.
- shared/rows.lsrk holds the 13 row functions (create, lend, find,
  iterate, copy, append, replace, compare).

publish.py generates both files from types.lsrk and
schema/{wire,rows}.lsrk. The joined build and the shared module
therefore run the same text, and the combined check fails if either
file is stale. A separate importing module runs five tests on the
three native arms and on wasm32. Each of the 24 early-return skips of
a public function fails them. EXPORTS.md lists the stable signatures.

No waiting row is raised. Rust's interface lends a mutable Vec:
`Rows::to_mut() -> &mut Vec<R>` for every Plan table, and WriteSites'
DerefMut. Callers in this crate and in others edit through that loan
(BLOCKERS.md, "The Rust interface lends Vecs"). K can own a table only
until it is lent; after that its rows are the caller's Vec. rows.rs,
lib.rs, builder.rs and write_sites.rs therefore stay partial until the
interface edits through calls. That change reaches other crates and
is the coordinator's to decide. The other two seams have their own
limits:
- Builder indices: K's session holds the maps, but Rust's derived
  Debug prints the HashMaps in hashbrown's bucket order. K would have
  to reproduce that order.
- Schema: build.rs hands Schema and Field objects to the companion
  generators; this is the next seam to publish.

### schema

For new K, import PlanBytes, PlanTable and PlanRowsIter from
shared/records.lsrk and the plan_rows_* functions from
shared/rows.lsrk. Do not join schema/wire.lsrk and schema/rows.lsrk
again. Those two files stay the source. After editing them, run
`python3 shared/publish.py`. They replace Rows::{default, lent, get,
iter, to_mut's copy, clone, PartialEq} and the Vec edits push and
index-assign. No row is freed (above).

### semantics

semantics/oracle/adapter/edits.lsrk and oracle/guard_edits.lsrk call
plan_rows_*. They can import those from shared/rows.lsrk in place of
the join. lib.rs stays partial while Plan's tables are public Rust
fields lent as Vecs.

### builder (lead) and codec

generated/typed.lsrk and codec/oracle/structure.lsrk call the same
functions; the shared module serves them unchanged. builder.rs also
waits on the Builder indices seam.

## Other crates' needs (STEER, SEAMS.tsv rows 5 to 12)

### All groups

Two more generated modules join records, rows and tables under
shared/. publish.py builds each from a hand-written API file and the
production declarations it reaches (codec/oracle/source.py), so they
run the joined build's text:
- plan.lsrk (contract/cli's `Plan`) opens, reads, edits, admits and
  saves one plan held in caller-owned K storage.
- builder.lsrk (contract/lower's Asm and Code, BindingsRow, and admit
  and encode) makes each PlanBuilder and Asm method public under its
  production name. It adds plan_builder_save (finish, then encode).
- values.lsrk (contract/cli's Value) publishes the value store.

Group records that a public signature names (PlanCodecView,
PlanCodePatch, PlanValuesSlot, PlanValuesBudget) are declared once, in
records.lsrk, so consumers of two modules see one declaration.

Rust oracles in shared/oracle print each module's tests: 3 for
plan_test, 3 for builder_test (which also runs the builder scenario
and finish tests) and 15 for values_test. All pass on the three native arms and on
wasm32. Every public function is skipped by each constant answer
(R9). EXPORTS.md maps each need to the files to vendor. No row of
this crate changes state; the needs are other crates' rows.

### builder (lead)

builder.lsrk is generated from builder/*.lsrk, code/asm.lsrk and
values/. After changing any public builder or Asm function's
signature, run `python3 shared/publish.py`. The name and layout are
then published, so change them only as a new function.
builder/oracle/scenario.lsrk and finish.lsrk also run as an importing
module against builder.lsrk. Keep them free of private helpers that
builder.lsrk does not publish.

### values

shared/values.lsrk publishes contract/cli's `Value` (4870 lines): 53
functions under their production names. They construct values, read
them, hold and release them (aliases), compare, format, encode and
decode. values_api.lsrk.in documents the store contract.
oracle/value_fixture.rs prints 15 tests against Rust's Value; they pass
on the three native arms and on wasm32. Lean approves 488 of 678 sites
on both targets. Changing a published values function's signature now
needs a new name. The plan-typed functions (conforms, typed, mismatch,
field_index) and Page are not published: they take type-table
projections no consumer has asked for.

### collection

contract/lower's `CollectionPlan` is published in plan.lsrk (SEAMS.tsv
row 11; shared/README.md has the contract): `plan_collection_save`
(from_plan), `plan_collection_save_paged`, `plan_collection_save_account`,
`plan_collection_origin_order` and `plan_collection_display`. The caller
passes the opened plan's storage, a PlanDeclaration that lends from its
own text, and body, scratch and map workspace (Arena[u32] and
Arena[u64] have no mutable slice; BLOCKERS.md).
oracle/collection_fixture.rs gives 49 cases from tests/collection.rs's
Notes plans, three plans with an `exactAccount` resource and one served
from `/items`. plan_test passes 54 tests on the three native arms and on
wasm32 (compiler 3214567e).

Exporting from_plan to wasm32 first failed to link: from_plan copied the
whole PlanDeclaration parameter into the `edit opened` record, which C
cannot prove distinct, and clang lowered the copy to memmove
(BLOCKERS.md has a 29-line reproducer). collection/admission.lsrk's
plan_collection_open now writes opened one field at a time. The joined
build never showed this because no wasm32 export reached from_plan. The
paged and account wrappers copy opened through a local candidate and
link as they are.

## Integration at dee7cc48f9 (compiler 3214567e)

Merged origin/port/exact3 (schema, semantics, analysis, observe and
kernel-helpers landed). `./check.sh build` passes from an archived copy
of the merged tree in 80 s: the joined all.lsrk builds for native64 and
wasm32 with the Lean check (wasm32 7,237 of 10,466 sites approved). The
last full combined check passed at 4a278a9546 (receipt 68a79d6233).

### schema

Decided: no change to the lead's types, as asked. PlanSchemaView and
PlanSchemaArguments stay schema's own records in handoff.lsrk. codec,
code and envelopes are done and read the tape through the join, so no
shared build API is published now; if a later lane needs one, publish
plan_schema_view and the tape accessors from handoff.lsrk and the lead
will add them to shared/ and EXPORTS.md. Agreed that build/rows.rs stays
partial while Rows::to_mut lends a growable Vec (BLOCKERS.md, "The Rust
interface lends Vecs"; repro/row_loan.lsrk, LSR1012).

### semantics

Decided: no shared-type change. The production join already takes
semantics/order, which now lists publication.lsrk; the joined build
above includes it. Agreed that lib.rs stays partial for the ten
Vec-lending methods (130 of 1,499 lines, repro/lend_rows.lsrk): the
change to edits through calls reaches other crates and is the
coordinator's. The root coverage.csv holds only the lead's three rows.

### For every group

shared/ now also publishes stdlib.lsrk (Stdlib by wire index and the
source classes), the plan_code_* walk, package and view lookups and
plan_region_is_component in plan.lsrk. Import them instead of joining
schema/descriptors or semantics/lookups when a new consumer needs them.

## Integration at aec770d832 (compiler 3214567e)

Merged origin/port/exact3. In plan/, semantics changed its overlay and
checks; kernel-helpers and observe are other crates' directories. They
are not in GROUPS.tsv, and neither the combined check nor the aggregate
reads them. `./check.sh build` passes from an archived copy of the
merged tree in 49 s: wasm32 -O3, 520,828 bytes, Lean 7,237 of 10,466
sites approved. The full combined check of aec770d832 passed. All 13
group checks exited 0 (scratch/cycle.Z2TtyqO6, b531a7bc70). schema's
build.rs now counts as complete at rung 3.

### semantics

Its overlay now imports plan_pool, plan_str, the four plan_edit_*
operations, plan_view_by_tag and plan_packages_by_extension from
shared/plan.lsrk rather than keeping private copies. Those names and
their records are fixed as EXPORTS.md publishes them. Any change to them
is a new name, not an edit. The request does not change: lib.rs stays
partial while Rows::to_mut and the other Plan fields lend growable Vecs.
That decision is the coordinator's. It is recorded in BLOCKERS.md, "The
Rust interface lends Vecs". publication.lsrk is already in the
production join through semantics/order.

### schema

No new request since the dee7cc48f9 answer.

## Record imports at 912b271941 (compiler 3214567e)

### For every group

shared/records.lsrk now publishes all 131 records of types.lsrk. They
are `pub record`s with the same names and layouts. Four group records
the shared functions name are also there: PlanCodecView, PlanCodePatch,
PlanValuesSlot and PlanValuesBudget. At 3214567e every one imports on
native64 and wasm32, including records with bool fields and nested
records. Import the ones you use with `from "records.lsrk" import
PlanBytes, ...` rather than joining types.lsrk. Take Plan operations
from rows.lsrk, tables.lsrk, plan.lsrk, builder.lsrk, values.lsrk and
stdlib.lsrk. semantics/oracle/shared_join.py is a working example: it
strips the shared definitions from a joined body and imports them.

An import does not replace four things, so join or repeat them:

- constants: `pub const` is refused, so copy the ones you use, as
  rows.lsrk does with PLAN_NONE;
- sums: `pub sum` is refused;
- functions that take a `Slice` of a record with a bool field, such as
  `Slice[PlanText]` (LSR1003): pass an `Arena[PlanText]`, which
  crosses;
- your group's private functions and records.

BLOCKERS.md (Friction, "What still forces a join at 3214567e") has a
minimal file for each. The crate's `./check.sh build` now also builds
the imported form for wasm32. The combined check replays the entry
cases against it.

## Integration at 23f09025f7 (compiler 3214567e)

Merged origin/port/exact3. In plan/, schema and semantics changed, and
analysis and observe are other crates. `./check.sh build` passes from an
archived copy in 65 s. On wasm32 the joined crate approves 7,393 of
10,709 Lean sites and the record-importing form 7,389 of 10,705.
`shared/publish.py --check` passes.

### schema

Decided: no shared-type change. The plan_schema_build retry contract
(plan_schema_reason for a refusal below -1; grow scratch on -1; no
output of a failed build may be used) is schema's own handoff.lsrk
API. It needs no record in shared/.

### semantics

Decided: no shared-type change. plan_pagination now matches
slice::binary_search_by_key on unsorted resource_pages. shared/ has no
copy of it: publish.py --check passes, and no published module or plan
root file defines plan_pagination. The joined build takes the new
topology.lsrk through semantics/order. Copies vendored by other crates,
such as contract/lower and modules/schema, are theirs to refresh. The
lead does not write their vendor trees. Agreed: semantics owns its two
coverage.csv rows, and aggregate.csv is derived from them.
