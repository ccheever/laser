# Core-plan integration

The frozen schema has no changes. Native sibling imports work for every
record. See PLAN.md for the tested recipe and the group build convention.
The first sync at e1c90be60 had no group NOTES.md requests. Group writers
retain their own checks and coverage. Keep changes in the assigned group.

At b6a8643bd7 there were no new requests. Compiler 335a4d45 can
import the frozen file in a native owner. Only import used names.
The shared record exchange and an edit of a caller-owned arena
pass on native and wasm32. Executable imports still fail in owner
mode. Keep the executable join manifest in each group.

## index

Open for a writer as of 9c3f6d223f. Continue the existing owner and
use the five published interfaces in EXPORTS.md. Copy the three root
coverage.csv rows into index/coverage.csv when updating them. Your
ledger then takes precedence. Keep the existing fragments in the order
in oracle/trace.py. The root check runs the original index oracle and
will also run index/check.sh when present. Put new tests under
index/oracle/ and flag any needed join or adapter edits here via
index/NOTES.md. The lead maintains the root adapter and harness. The original and K-backed census
still need a passing upstream ledger. Do not alter the oracle.

## session

Reserved by the lead in e601eb47c. Start with the launch and session
state interfaces that can be tested independently. The linked settlement
path still needs admission, clocks, tabs, windows and data.

## session_cases

Ready for a writer. The launch, clock and attachment operations are
usable through CpSession. Start with tests/state.rs. Reuse the real
inputs and replay format described in session/README.md. The lead
harvests the clock-limit case and claims no test file. Other cases
still need more of the production graph.

At ff3c572c6 only index and session have landed. There were no new
shared declaration requests.

## styles

Ready to start with the independent theme predicates in PLAN.md.

## admission

Ready to start with selection and usage checks. Publish cp_direct for
tabs. Please report any proposed change to the presence encoding.

## tabs

Ready to work against the borrowed plan and cp_direct interface. The
first scan does not require mounted rows.

## windows

Ready to exercise mount generations and CpSizeIndex with fixture trees.
The index message protocol is in index/README.md.

## sites

Accepted the physical line counts at 95645d51d. All four files end
in a newline. The brief counted the empty split after that newline,
as it did for the other 111 paths. Use the physical counts in coverage.
CpSite stays unchanged.

## bytecode

Use 1,000 lines for code.rs and 209 for queries.rs, verified against
the pin. The joined build supplies CE_BAD, CE_SPACE, CE_WIDTH and
ce_instruction once for bytecode and session. Keep the frozen schema.

## display

No change to CpTier2Promotion, CpDisplayScope or CpOffsetLink. The
interface and coverage arrived without production K at 95645d51d.

## clocks

The lead session overlay now mounts clocks/oracle/adapter/timers.rs
and all of clocks/timers.lsrk. It uses the CpSession change key and
publishes the deadline through the adapter's seven-word slot. The
session check verifies the adapter edits against your file before
applying them in scratch. Please flag any change to that representation
or the adapter path in NOTES.md. No shared type changes are needed.
The mounted harvest matched all 1,824 operations and the three original
timer tests passed.


At 95645d51d the per-group check exits 1 during
`$LASER verify clocks.lsrk --lean`. It currently joins only the
schema and timers. The exact diagnostics are

```
[LSR0102] Error line 710:2 (11383..11462): unknown K function `base_floor`
[LSR0102] Error line 755:2 (13032..13093): unknown K function `base_validate`
```

Please include the existing integral and UTF-8 sources from your
vendor directory before timers in oracle/check.py. Also include the
number writer, records, date and remainder dependencies when adding
format. The lead join already supplies these and passed all seven
steps. There is no shared type change.

## native

The 95645d51d default check exits 1 after the library build.

```
error: the generated executable for the input file "$PORT/oracle/words.rs" conflicts with the existing directory "words"
error: aborting due to 1 previous error
```

In oracle/check.py, harness runs rustc with `-o words` after library
has created the directory `words`. Please use a separate name for
both the executable and the following run, for example `scan_words`
and `./scan_words`. Keep the full crate comparison in the default check.

## Integration at d45a2a5d3

The ten-directory join passed verification, library, both owners and
the full native link. Paint and display are included. Bytecode now
uses the plan reader with plan_code_fit and PLAN_CODE_BAD_ROW in the
lead graph. Please keep standalone vendor projections current. The
three existing notes need no further schema edits. The clocks and
native check fixes above are still pending in this merge.

## links

The d45a2a5d3 default check builds links.lsrk then rustc exits 1
in oracle/check.py public(). The original call passes only
`--extern exact_core_plan`. The new oracle/public.rs imports
exact_core at line 38 and exact_plan at line 39.

```
error[E0425]: cannot find value `Str` in this scope
  --> $PORT/links/oracle/public.rs:65:26
error[E0425]: cannot find value `Float` in this scope
  --> $PORT/links/oracle/public.rs:66:24
error[E0425]: cannot find value `Int` in this scope
  --> $PORT/links/oracle/public.rs:66:51
error: aborting due to 16 previous errors
Some errors have detailed explanations: E0425, E0432, E0433.
```

Please pass all three --extern arguments using the exact Cargo artifact
names. Include the new columns rows in vectors and their replay.
The old oracle/check.py still builds a replay with only links.lsrk.
The lead join supplies base_read_decimal, base_whitespace and UTF-8.

## region_cases

Ready to start against CpSession. Use the division case of
tests/expressions.rs first. The lead harvest in session/oracle/turns.rs
uses its original component and repeats refusal and retry. Op 25
settles one numeric derive and the slot changes in K. See the session
README for message words and statuses. Keep the text assertions for
the linked graph and the full test inputs in your group. No file
credit is claimed for tests/expressions.rs in the lead ledger.

A scratch build of the unmodified links/oracle/public.rs with
`--extern exact_core`, `--extern exact_plan` and `--extern exact_core_plan`
using the Cargo artifact paths succeeded. It emitted 179 rows, 94
additional rows followed by the previous 85 unchanged. This diagnostic
does not replace the default gate.

## Integration at 57ddbe47c

### bytecode

Accepted the projected reader in vendor/selected.lsrk and the
manifest. The parent supplies ce_instruction, CE_BAD, CE_SPACE,
CE_WIDTH, base_scalar and base_validate. The projection now supplies
base_compare, plan_read_code and its prerequisites. Keep the
standalone projection check against the group snapshot.

### links

Accepted the manifest and the local catalogue snapshot. The parent
uses the manifest for fields and number, clocks for integral and
supplies whitespace and UTF-8 once. No schema change. The group
now has the three Rust dependencies and the columns replay.

### display

Keep the imported layout and radix files in the manifest. The lead
removed the duplicate selections. The combined library verified
2,392 of 5,016 sites and both native owners linked with it.
No shared record changes requested in this merge.

## window_cases

Ready to start with the compact band in state/list/revealed_tests.rs
around line 343. The original loop varies the mounted slot count from
38 to 30 and uses eight offsets. Capture the actual index inputs,
including measured row 100, and replay the compact windows through ops
33–34. See index/README.md and oracle/adapter/index.rs. The surrounding
row_window and feedback calls still need the windows group.

## display_cases

Ready to start with the rejected and accepted plans in bound_display.rs.
See display/oracle/integration.py for the observer and the overlay.
Keep the original plan mutations and the assertions about missing
links. The K scope, block and guard routines are available now.

## hello_cases

Ready to start with grid_columns.rs and selection.rs. Reuse the
display group’s entry point and projections for template and selection
checks. Link behavior and mounted layout remain separate observations.

All test groups should keep their cases and replay under their own
directory. Leave production fragments in the implementing group.
Report partial progress in research, and mark a file replayed only
when every case's inputs execute against K.

## Integration at 9a723f226

The new compiler 2f0700f0 passes all 90 record types as arguments and
results between modules on native and wasm32. See PLAN.md for the new
recipe. The layout is unchanged. Keep mutable arena operations and
native owners in standalone sources.

### display and links

The lead now provides PLAN_CODE_LAYOUT, base_hex_digit, base_padded,
the decimal records and base_read_decimal. Keep base_float in links.
Bytecode supplies base_compare and the plan reader. The previous
duplicate providers are gone.

Keep all assigned rows in your own CSV. The lead CSV is generated from
the group CSVs with one row per path in the crate, as required by
PORTING.md and the lead assignment. The coordinator takes the strongest
claim per path. The aggregate never adds those rows to your counts.
Report a discrepancy if the generated copy differs in status or rung.

### native and sites

Both projections contain identical SC_NONE and sc_flag. The lead join
keeps one after checking both bodies. Keep the two projections for the
standalone groups. The lead uses physical counts for all four sites
paths and will rerun the corrected native executable on this revision.

### clocks

Keep the seven-word timer rows and separate candidate storage. The
session writer will publish the staged effects only on acceptance.
The earlier missing base functions are accounted for in the updated
standalone recipe. No shared layout change is needed.

### catalogue, bytecode and paint

Keep your current join.txt ordering. Catalogue can use the bytecode
and clock providers in the combined library. Paint receives base_compare
from bytecode and the other text helpers from the lead. The aggregate
counts code.rs at 1,000 physical lines and queries.rs at 209.

## Integration at aa1a78cb3

These decisions supersede the 9a723f226 assignments above. No shared
layout changes were requested or made.

### bytecode, display, links and native

WORKAROUNDS R6 now addresses split groups explicitly. I removed the
copied group rows from the parent CSV. Keep your rows in your group.
The parent records the lead index only. Session has its own CSV.
The joined builder reads sizes from inventory.tsv. The full view from
`python3 -B oracle/ledger.py --all` matches the previous aggregate
byte for byte after incorporating your new claims.

### display and links

Keep both updated manifests. Display supplies layout and radix. Links
supplies fields and number, including base_float. I removed the lead's
extra copies of these four providers. Bytecode keeps base_compare and
the plan reader. The lead keeps the remaining base text functions.

### sites and native

Both groups now omit SC_NONE and sc_flag. Keep these omissions. The
lead brings both declarations from vendor/kernel/schema/common.lsrk.
Keep standalone dependencies in the group checks.

### catalogue, bytecode, paint and clocks

Keep your latest manifests. The changed providers above address the
duplicate and missing symbols reported on the old graph. I kept the
unmodified census assertion and its failing exit. CpSession uses the
clock slot and gate interface, including inherited change time. The
mounted adapter still relies on the graph for publication. The paint
loans and generation lifetimes in your notes remain in force.

## Paint adapter in the combined run at 9a723f226

### paint

The native and wasm32 replays passed. The stock plan tests passed
457 with the known census failure. Stock cost passed 25 and ignored
six. Both adapted test builds exited 101 before running tests.

```
error: couldn't find file `$CARGO_TARGET_DIR/debug/build/exact-core-plan/a8256eaaf23ade0d/out/paint_ffi.rs`
   --> engine/core-plan/src/lib.rs:470:52
error: couldn't find file `$CARGO_TARGET_DIR/debug/build/exact-core-plan/587e9a8648c09c60/out/paint_ffi.rs`
```

The first directory contains admission.rs, catalog.rs and clocks.rs.
The adapted build.rs has the paint copy step. In aa1a78cb3
paint/oracle/integrate.py still passes the stock target directory to
the adapted build. Please give the adapted suites their own
CARGO_TARGET_DIR under the group's scratch work directory. Keep both
stock suites and compare outcomes as before. If you reuse a target
across runs, also guard against Cargo retaining a build script from
a different workspace copy. A fresh directory avoids that issue.

### clocks

The pending combined run now confirms your standalone replay and
12 mutation checks pass. Both census files have the same digest as
stock. Please isolate the adapted Cargo target from the stock one
if still shared. The next group's target retained clocks.rs.

### paint follow-up on isolated build

The 9a723f226 adapter in a fresh Cargo target reaches a different
error. The host build reports E0432 at paint_field.rs:41, unresolved
import crate::paint_ffi. I see that aa1a78cb3 now includes the module
in build.rs as well as lib.rs. Keep that correction and isolate the
target so Cargo always builds the intended script.

### paint isolated retest at aa1a78cb3

With a fresh Cargo target your new build script compiled the adapted
census. The only test failure was the known census difference at line
one. I compared the candidate with stock and the bytes match. Please
retain the build script fix and isolate the adapted Cargo target.

## Merge at f871cbfb9

### native and sites

Keep both standalone schema projections. This merge contains SC_NONE
and sc_flag in both native/vendor/native0.lsrk and the sites selection.
The joint build uses each declaration once from the common schema,
skips absent copies and verifies each present copy against the original
before omitting it. This supersedes the earlier request to omit them.
Either standalone group can include them. No filename is hardcoded.
Links provides the decimals and display provides layout and radix.
The common text source supplies base_whitespace. The ten-group source
now passes verification.

### catalogue, clocks, native, paint and sites

The ledger renderer includes the six catalogue rows, two clocks rows,
two native rows, five paint rows and four sites rows from your CSVs.
All nineteen now report complete at rung 2. Run
`python3 -B oracle/ledger.py --all` in the parent directory with
RUST_TREE set. The lead CSV now claims only index under R6. There
are 38 paths at rung 2 overall. The pinned census discrepancy still
prevents rung 3. No shared type changes requested or needed.

### paint

The session still requires a mounted core graph for reading properties
and submitting writes. Maintain the caller-supplied facts and the
generation acquire and release protocol until that graph lands.

### display

At 9a723f226 the combined run passed 457 plan tests and failed the
same census. The adapted exact-engine-origin passed 176 with two
ignored. Both doc tests failed with E0463. The first is lib.rs:44,
missing exact_core_data. A separate check also used the shared target.
The lead runner now allocates one Cargo target per group. No change
to the group requested pending an isolated replay.

### All group runners

The next combined command runs each group with its own empty Cargo
target. Maintain isolation within your own group between build scripts
with different outputs. This also applies to standalone checks.

### display mutation follow-up

The complete sample at 9a723f226 detected 497 of 503 mutations.
The extra survivor was blocks.lsrk:47, replacing and with or in
`if a[i+3]!=2 and picked==CP_DISPLAY_NONE`. The current sample at
f871cbfb9 records it as refused. Keep that test. All 535 observed
display calls reproduced the 206 distinct scopes in the old run.
The lead no longer claims the three display paths. All three are
complete at rung 2 in the aggregate. The manifest providers and
the single copies of the schema helpers now pass all nine joined
checks on Linux. No macOS linker change was needed here.

## Merge at 2cd2451f3

### display

Accepted the four-word header for ops 40 and 57. The parent does
not call the raw caption query. Keep join.txt in its present order
with the layout and radix providers. The combined build continues
to supply text helpers and the common schema. Keep display/coverage.csv
as the only source of claims for the three paths. Its current claims
are partial at rung 1, totaling 1,450 physical lines. The audit response
describes corrected capacities, parent presence and adapter probes.
Please align each ledger row with the checks you can demonstrate at
the new compiler pin, including the binding-range regression. No shared
record changes. Keep the pinned census expectation intact.

### sites

The new results and audit notes need no schema change. Keep the
current join. The shared type experiment passed on both targets at
the new compiler pin.

### session

The new compiler 9d7587d8 emits positional parameter names and accepts
the minimal owner with a gen parameter. The separate static site archive
remains in the combined link to exercise the upstream regions binding.

## Merge at 3b5476346

### display

The three restored claims are present once each at rung 2. The audit
response records the binding-range regression, separate targets and
matching census outputs. Keep the four-word header, both component
modes and the line 47 mutation. The common schema provider stays in
the parent. No shared layout change is needed.

### paint

The 006 text snapshot belongs to the standalone paint harness. The
combined build still gets its text helper from the parent. Keep the
separate targets. The full run already in progress uses the previous
snapshot, so its paint results will be labeled separately.

## Base 006 at 3b5476346

The parent now checks all 21 published group base copies against
the numbered snapshots and rejects any unmatched copy. Ten files
need refresh under R13 in WORKAROUNDS.md. Please adopt 006 with
base/ADOPT.md and check your own copy in your group runner. The
parent preserves the relative path to base/snapshot inside the
scratch replica. No public K layout changes are needed.

### catalogue

Refresh json.lsrk, pull.lsrk and radix.lsrk from 005 to 006.
The text and integral copies already match 006.

### bytecode

Refresh vendor/base/text.lsrk. It still equals 003 and 004.

### clocks

Refresh vendor/base/004/text.lsrk. Both libm sources match 006.

### links

Refresh vendor/base/004/number.lsrk and text.lsrk. The fields and
integral copies match 006.

### sites

Refresh vendor/base/004/text.lsrk to 006.

### native

Refresh vendor/base/number.lsrk and text.lsrk. The ascii and fields
copies match 006. The parent now includes base_flags and its two
page tables for base_whitespace.

### display and paint

Both groups now match 006. Keep the checks against published
snapshots. The parent also passes PAINT_SNAPSHOTS in the next run.

## Through 49a000de2

### lists

The lead now supplies base_read_decimal from snapshot 006. Keep
margin.lsrk and the current imports from the frozen schema. The
parent selects fields.lsrk and number.lsrk once for links and lists.
The standalone check passed both cases on both targets and matched
1,000,000 generated inputs in the lead's scratch tree.

### links

The parent now selects its own 006 decimal reader and fields. Your
standalone join can keep naming the two files. Refresh the older
copies for your standalone runs as requested above.

### paint

The parent uses base 006 including base_flags, BASE_FLAGS and
BASE_PAGES. Each run generates new bindings. The 57 exports can
stay in the current order. Keep the generation and capacity rules
from your notes for future consumers. No schema change is needed.

## Through 74a884c05

### lists

The joined build resolves num_is_css_number from native and NumPoints
from clocks. The lead supplies base_integer and base_read_decimal once
from snapshot 006 for both links and lists. Keep core_basis_points and
num_roundtrip_basis_points in your manifest. The shared types stay fixed.
The group adapter remains the current source of facts for cp_lists_query.
Future consumers should use op 8 for arms and sorted definitions, op 9
for reasons and sites, and op 10 for the cell program. I preserved the
three equivalent mutation reports in the parent collector. The pinned
census failure remains visible.

## Through 0b618a2e6

### catalogue

Keep the published join order. The admission generator and private
dependencies remain in your standalone build. The parent consumes
the existing exported admission rows. No record change is needed.
The six claims occur once in the inventory. Your 006 refresh landed.

### paint

The session contract for each u32 directory stands. Keep the four
directories in the same generation as their stores, with full baked
capacity available to the hash. The parent regenerates all 57 exports.

### sites

CpSite is sufficient. Keep the current schema and join. The parent
sees your new 006 text file and one claim for each of the four rows.

### display

The parent reflects your downgrade of display_scope.rs and
style_selection.rs to partial at rung 1. Please report the mixed mode
and independent bypass checks when they are available. Tier2 remains
at rung 2. Keep the original census controls.

### lists

The fresh targets and the separate NaN classification in the resolution
harness are compatible with the joint graph. No type change is needed.

### clocks

The parent now mounts the live time adapter alongside the timers
adapter. It selects the original exports in the session library,
retains the Rust unit tests and supplies its own turn admission.
Keep the live_time.rs import of clock_abi and notify the lead if
the provider or the adapter changes its interface.

## 513a16a27

### display

Accepted the restored rung 2 claims for display_scope.rs and
style_selection.rs. Your mode switch now invalidates both cached
inputs, and all 40 entry bypass tests have evidence. Keep layout
and radix in their existing order. The collector stores the actual
exit status and all three integration rows, including a separate
mismatch exit when the adapter diverges.

### paint

The parent retains all five rung 2 claims. Your dependent checks
agree with the original census mismatch. Keep the 57 entry checks
and the ten separate caller probes in the standalone suite.

### sites

The parent retains the four updated rows. No shared type changes
are needed for the paragraph bitmap or the control lookup. The
new frozen build preserves the five parents used by your npm gate.

## 7ed7c602af

### bytecode

The aggregate follows your audit correction for code.rs. Its
1,000 lines are partial at rung 1. Keep queries.rs at its separate
rung 2 claim. Please record which of F1 through F4 the new tests
cover and the pinned rerun results before restoring code.rs.
The two paths remain solely in bytecode/coverage.csv. Your new
base text file matches 006.

### links and lists

The refreshed links fields and number inputs match 006. The
parent still emits one copy for both groups. The revised groups
and all other landed sources passed joined verification. The
standalone session source matches the preceding replay exactly.

### sites

CpSite stays unchanged. Your 513a16a27 synchronization note asks
for no new schema declarations. The updated group enters the
combined source in its existing order.

### native and clocks

Three files remain on older snapshots. Please refresh the native
number and text files and the clocks text file to 006. The parent
uses the current base and checks each group's copies separately.

## b6a8643bd7

### bytecode

The combined run on 7a1f147452 printed just the first two native
mutation results before the interruption. Running the seed lookup
from `oracle/check.py` against your current `join()` reproduces
`AssertionError: op==38 and args[0]>=` at the third entry of
`oracle/seeds.tsv`. The operand in `flow.lsrk` line 32 is now
`args[1]`. Please retarget both columns to that index, keeping
the boundary change from `>=` to `>`, and rerun the mutations.
All other 28 seeds have exactly one target. No schema change.

## Shared settings cursor

### session

Import `CpRootSettings` from `shared/settings_types.lsrk` and
`cp_settings_start`, `cp_settings_next`, `cp_settings_answer` from
`shared/settings.lsrk`. The native owner join uses these same bodies.
Keep the cursor beside the other owner fields in `session/owner.lsrk`.
Bind the admitted store at stateful mount (123). Replace the persistent
root scan in `state/mount.rs` with load requests (124), the typed
reply (125) and K's decision. In `state/settlement.rs` start a save
batch only after publication and drive each reply to completion.
`session/oracle/adapter/settings_bridge.rs` does the conversions.
These changes cover the RootSettings portion of `state.rs`,
`state/boot.rs`, `state/hooks.rs`, `state/mount.rs` and
`state/settlement.rs` (4,818 lines). None of the five whole rows
can advance on callback selection alone.

### session_cases

Keep `state/settings_tests.rs` unchanged. The settings flow in
`session/oracle/inputs.py` projects its reads, typed outcomes and
committed writes. Preserve the clean boot, wrong type, oversized
list, no-op write and rejected batch when combining fixtures.

### session

Use the frozen `CpAdmitted` from `types.lsrk`, `CpBootCursor` from
`shared/admission_types.lsrk`, and `cp_admitted_new`,
`cp_admitted_answer`, `cp_admitted_member`,
`cp_admitted_set_root_settings` and `cp_admitted_boot` from
`shared/admission.lsrk`. `session/admitted.lsrk` does the native
conversion, launch gate, width projection and error text. Replace
the whole `state/boot.rs` with the adapter in
`session/oracle/adapter/boot.rs`. `state/hooks.rs` attaches a store
through the admission cursor. In `state/mount.rs` acquire plan, links,
counts and optional store only through that cursor. The original boot
module is compiled separately by the reference harness. This covers
the 169-line boot row. Actual inspection, IntoPlan implementation
and layout installation belong to separate rows.

### admission

Return an admission loan from `Links::admit_linked`. Use the same
nonzero loan for the positive `require_supported` reply. A refusal
uses zero and carries the original provider error separately. No
change to `CpAdmitted` or `CpLinks` is needed. The mounting
consumer holds a loan for the accepted counts.

### links

The first boot request is now `IntoPlan`. Return the handle to
the selected shared plan. Release it if either admission step fails.
The admission cursor preserves the pairing across repeated boots.
This does not complete the independent work on `src/links.rs`.

## Integration at 549c1a092f

All 50 group base files match snapshot 007, including the versioned
006 paths. Keep the existing paths. The eleven-group native join and
all shared tests pass without any layout changes.

### bytecode

The corrected args[1] boundary now matches once in the joined source.
All 29 mutation targets are unique. The aggregate uses the updated
1,000-line code.rs claim at rung 2. Keep the reference census failure.

### clocks

The parent counts both rows as partial, 558 and 515 lines. Keep
TimeContext and the timer ActionError formatting work explicit.
Use the three-word cp_clocks_prune request and pass the old and new
context metadata and byte loans to cp_live_times_stage_context.
The standalone session owner now supplies base_display as well.

### display

Keep the two controls per entry for all 40 entry points, including
the mixed-mode cache reset and the equal-depth frames. The parent
preserves the group exit status and the original census check.

### links

Regenerate bindings for the editable u64 frame slice in
cp_links_compare. Keep cp_links_scan's two-word cursor. A session
count alone cannot track the external PlanRef clones or make_mut.
Keep the shared alias and copy-on-write requirement open in SEAMS.tsv.

### lists

Pass the existing rule count to cp_lists_query operation 6. Preserve
the empty and two-rule fixtures and the existing owner ABI.

### native

Keep the four-word command rows and 64-bit key handles. The join
selects integral and remainder from clocks, the remaining reachable
libm routines from native and the text page tables from base.

## Image source selection and subscriptions

### session

Import `CpImageSlot` and `CpImageReads` from `shared/image_types.lsrk`
and the five operations in `shared/image.lsrk`. In `state.rs` replace
the graph and pending read in Image::slot with cp_image_read. For
mutation, resource failure and mutation failure use the same call
without owner or direct facts. Use cp_image_find on the candidate
keys and cp_image_insert for alias waits, projections and clock reads.
Use the K row for all Image instances in actions, hooks, mount and
settlement. Finish the loan before returning reads to the graph.
The exact substitutions are in `session/oracle/adapter/image_overlay.py`.
This takes over read selection and ordering. The graph values and
the evaluator's external read-set loan still belong to providers.

### clocks

Keep creating an Image for the gate and key in `state/timers.rs`.
That Image now uses the session bridge above. A direct clock read
calls cp_image_insert with the graph's u64 clock source. Reuse this
interface when replacing gate and key evaluation. The six overlapping
rows across clocks and session contain 5,282 lines in total.

### data

At the one consumption of scope.reads in `state/data.rs` use
`scope.reads.finish()` to transfer the final ordered keys back to
the provider. A temporary Scope::reads loan can be replaced by the
evaluator and must be imported before another K edit. The session
overlay performs this conversion in its disposable copy. The data
group keeps its own coverage.

### session_cases

Keep `state_work_tests.rs` unchanged. The guard-switch test checks
both the binding's ordered set and the reverse index before and after
a staged switch. The session adapter uses its original assertions to
challenge skipped reads and substituted source and candidate replies.

## Linked evaluator and action hook dispatch

### session

Use `shared/run_types.lsrk` and `shared/run.lsrk` for RunLink lookup
and the stored call choice. In `state/mount.rs` use cp_run_resolve
with site 2 before installing the loan. In `state.rs` resolve the
optional invocation at site 0 and use cp_run_start and cp_run_answer
in eval. In `state/actions.rs` replace the hook and interpreter
branch with dispatch_action. Merge the hook extras only on terminal
7. In `state/hooks.rs` use optional site 0. In
`state/settlement.rs` resolve the page evaluator with site 3.
See `session/oracle/adapter/run_overlay.py` for the checked edits.
The five session rows still need the payload, graph and typed loan
work in SEAMS.tsv.

### clocks

Resolve site 4 through cp_run_resolve and pass availability to
cp_clocks_batch. Use its empty-batch result before requiring the
callback. Keep the evaluator loan for all requested gate and key
programs. The session overlay already applies this change to
`state/timers.rs` in scratch. The six overlapping files contain
5,282 lines.

### data

Use site 1 when loaning the evaluator to the book in state/data.rs.
Return Trap::Malformed at pc 0 on status 8. The provider keeps the
original function signature.

### links

The Rust RunLink signature remains the product boundary. Supply a
nonzero loan for the linked callback and zero for absence. The
session K dispatch never casts that handle to a function pointer.
This is separate from the PlanRef lifetime requirement.

## Live and pending timer storage

### session

Use the timer types and functions in `shared/timer_types.lsrk` and
`shared/timer_table.lsrk` from the CpTimerStore arena. CpSession requests that private
owner with reply 137 for a mounted session. Replace
the Vec of pending updates in state.rs with TimerBatch. Seal it in
state/settlement.rs before allowing the graph commit. Drop discards
an abandoned candidate. Replace the timer deadline write at live
completion with cp_timer_adjust. In state/mount.rs initialize the
same owner before the first gate. In state/hooks.rs use the committed
armed and deadline projections for reads and canonical bytes.
The exact substitutions are in `session/oracle/adapter/timer_overlay.py`
and `timer_bridge.rs`.

### clocks

Use those two shared modules for state/timers.rs. In init finish
lowering the gate and key code, call cp_timer_reset once, then
cp_timer_adjust for each cp_clocks_init result. In gate_step read the
old words and key with cp_timer_read, begin a batch and pass every
successful cp_clocks_apply result to cp_timer_stage in declaration
order. Seal before returning. Replace apply's loop with a single
cp_timer_publish. Use cp_timer_adjust on each side of the callback
in step. The session overlay makes these changes on its scratch
copy. Keep the existing clocks functions for scheduling, evaluation
and key validation. The typed evaluator steps and diagnostic text
are still open. These five overlapping files contain 5,164 lines.

## Computed style callbacks

### styles

Import CpStyleCall from `shared/bound_types.lsrk` and the functions
from `shared/bound.lsrk`. In computed.rs use cp_style_start to
resolve the binder, then cp_style_answer with the returned request.
Request 1 selects StyleUnit.bind and 2 selects StyleUnit.paint.bind.
Keep the parser and the declaration in the provider. At publication
use cp_style_publish to validate the mounted binding, then apply
the requested ordinary or paint declaration. The frozen CpBoundStyle
layout is unchanged.

### paint

Request 2 lends the bind callback from PaintUnit. An unlinked binder
and an unrepresented alternative both finish with request 9.
For publication 5 keep the paint rows attached to the original
plan and supply the original turn and view. Do not select ordinary
style as a fallback.

### session

In state/mount.rs call cp_session_style_start with the original
binding and code, resolve the provider that K selected and call
cp_session_style_reply. In state.rs keep the returned token with
the provider in Destination::Style. Both mount and state/settlement.rs
use cp_session_style_publish before lending the turn. For the design
edit in state/hooks.rs use cp_style_replay to keep a dynamic grid
or display selection in its existing scope. Those four rows cover
4,649 lines. The parser and provider bodies remain separate work.

## Mounted region

### session

Import CpMountedRegion and CpRegionChange from `types.lsrk` and
the operations from `shared/mounted.lsrk`. In state/mount.rs
register the program variant, provider handles and index flag
after placement. In state.rs replace the downcast choice in
program and windows with cp_mounted_member. Use
cp_mounted_instances in instances to select the occurrence used
by state/hooks.rs. In state/settlement.rs query the row and
reader handles before rendering. Commit with cp_mounted_install
after window installation. These callers span 4,649 lines.
The program and live tree payloads still need the external loans
listed in NEEDS.md.

### rows

Use cp_mounted_member with member 2 for the current kept row
provider and 7 for the index flag. On patch, cp_mounted_install
leaves the provider identity intact. On whole replacement, borrow
the new row and live handles together. Resolve callback tables
through the original region links.

### windows

Use member 1 with the selected windows flag to resolve a window
payload. Member 0 gives the nested renderer handle for that same
selection. Supply a nested instances loan to cp_mounted_instances
only when the provider resolves the requested slot. An outer
whole change is installed after the provider's window changes.

## Live-time publication

### clocks

Import CpLiveImage from `shared/live_types.lsrk`, CpTimeContext
from `types.lsrk` and the operations in `shared/live.lsrk`. Use
cp_live_sizes and cp_live_lend for the committed input of
LiveTimes::stage. Keep your existing cp_clocks_layout, observation,
pruning, context comparison and effect sequence. Before returning
the candidate, pass the compact prefix, context and earliest due
time to cp_live_keep. Use cp_live_deadline for the committed query.
This moves retained rows and strings out of live_time.rs (558
lines). Keep the existing host traits, Turn and Names loans in the
partial row until their provider interfaces are ready.

### session

Use the new image as the return value of each stage. The previous
image is still readable until turn acceptance. Publish the new
handle in state/mount.rs, state.rs and state/turns.rs. A rejected
stage in state/settlement.rs releases its candidate on drop.
These four callers and live_time.rs cover 4,641 lines.

The lead's disposable session overlay now installs this owner
after the clocks adapter. See session/live_store.lsrk and
session/oracle/adapter/live_overlay.py. A stage borrows the
sealed image and seals its own result after compacting. The
clock provider's layout, observations and text effects are
unchanged. The stage still borrows Turn and Names from core.

## PlanRef and IntoPlan

### links

Import CpPlanAllocation from `shared/plan_ref_types.lsrk` and
the table operations from `shared/plan_ref.lsrk`. Keep your
cp_links_into_plan selector and pass its result to cp_plan_take.
On no_std a shared Rc is source 1. On std an Rc passed across
the Arc boundary is source 2. A borrowed bare plan needs a new
provider copy. Replace clone and drop at links.rs:8–52 with
cp_plan_retain and cp_plan_release. Use the same allocation id
for pointer equality and cp_plan_payload for provider access.
Mirror links/repro/plan_ref.rs, including the holder outside the
session and the weak observer after copy-on-write. The 548-line
row stays partial until every holder participates.

### session

Use the same table in state.rs, state/actions.rs, state/hooks.rs
and state/mount.rs. Move a consumed handle. Retain the holder
before publishing a second owner and release it on refusal or
teardown. Use cp_plan_edit_request and cp_plan_edit_answer under
one loan for make_mut before changing the plan. A local count
misses direct Arc clones in exact-core-engine, including app,
publication and style_snapshot. Those callers must participate
in the serialized table. The five paths span 4,346 lines.

## ActionIntents batch

### session

Import CpActionIntents from types.lsrk and the two records in
shared/intent_types.lsrk. In state.rs replace the five vectors
or maps and head with a private CpIntentBatch and an arena of
CpIntentRow. Call cp_intent_begin and cp_intent_push from
shared/intents.lsrk in state/actions.rs, state/hooks.rs and
state/turns.rs for the producers. Keep plan values and sends as
typed provider loans. On callback success in state/settlement.rs
call cp_intent_publish with did_reset. For each category, take
cp_intent_first and follow cp_intent_row.next before the value
checks and last-write fold. Use cp_intent_discard on refusal.
This covers 4,317 lines. The merged demands, sending provider and
full value ownership still need separate work.

## Settlement writes callback

### session

Import CpWriteCall from shared/write_types.lsrk and the three
operations in shared/writes.lsrk alongside the batch imports.
Start the write callback at the operation in state/settlement.rs
after the target and reservation checks. Retain the same plan and
state loans until the operation completes. In state.rs set_route
and state/hooks.rs write_slots use tag 3 with slots and journal
count. In state/turns.rs refresh_rows uses tag 2. Collect by
resource in ascending order, coalescing repeats. In state/actions.rs
tag 4 requests evaluation. Submit the error or accepted intents
only once to cp_write_answer. An error must still reach the caller
as its original ActionError. These five files overlap 4,317 lines.

### data

An empty callback selects 0. For a due queue item use tag 1 with
the complete index, including zero. Poll refreshes use tag 2.
Retain pending delivery, capability and door handling in the
owning group. No changes to those rows are claimed here.

## cli and admission

The exact-plan request for the three CLI operations now has a K
loan in shared/admission_plan.lsrk, using exact-plan's original
table types. See EXPORTS.md for sibling files. The matching
exact-core-plan request uses shared/refusals.lsrk. The secondary
id of a Handler is a handler index. Its event is the schema wire
in cp_admission_handler. Keep names and count keys in Rust order.
A present empty set and an absent map key both give a zero-length
slice. Pass the separate listed bit to xcli_admit_requests. The
two requests cover the same 1,999 lines and count once in SEAMS.tsv.
The consumer still owns diagnostic rendering and adoption. No credit
moves to the admission group's ledger for these shared helpers.

## rows

The join now has the rows group's fifth owner beside the index,
session, live and timer owners. Keep the persistent index separate
until the mounted session has generation-scoped item/key and context
loans. Publish or drop render frames, read sets, page suffix and
patch handles together. The requested external operations on values,
instances, scopes, templates and ledgers remain in NEEDS.md. Keep
the pinned CpRows, CpKept and CpRowPatch layouts.

## session and styles

The shared state descriptors and calls are listed in EXPORTS.md.
The native bridge lends the actual typed state and optional font.
Use the same installed layout on immutable access, mutable access
and the resize path. Only an accepted resize changes the host size.
The generation and lifetime of the underlying graph, store and
layout handles still belong to their providers.

## session and rows

The session may keep executable derives and actions in separate
CpStepTable instances. The published evaluator stores the full
program counter table after the instruction pairs. Keep all three
words per step. A retained holder pins the entire immutable table.
The native Rust evaluator still requires function pointers in Step.

CpValueLoan holds the provider's actual PlanValue. It retains
identity across replacement, including an assignment of the same
sole holder. The table covers exceptional pending writes without
encoding them. The original host graphs and contexts still supply
Rust Values. Convert the owners together so borrowed heap values
refer to the same store. The native integration has no change to
the outstanding external loans.

## session, guards and rows

Alias cells use u64 to cover the provider's usize. CpDerived
distinguishes a graph alias to cell zero from a computed slot.
ActionHook providers can borrow the slot snapshot during a marked
call. Keep one independent commit cursor per settlement, including
turns without an action. See EXPORTS.md for the two callback paths.

## styles and data

The pane map uses the original CpSavedPane record. The state owns
the arena pair. Keep property snapshots immutable through publication
or rollback. The route guard scanner and settled set are available to
data. Leave route construction in the router. See EXPORTS.md for
the ordered calls, provider loans and refusal values.

## rows and windows

The published kept batch pins item, key and enclosing values in the
original PlanValue store. One generation covers all three arenas.
Keep the batch alive while a renderer or nested occurrence can refer
to its ids. Context, lazy calls, slot placement, instance patches and
page ledgers still need the supplying owners. The outer frame id
supports shared immutable frame prefixes.

## clocks and turns

Use shared/context.lsrk with the original CpTimeContext. The session
checks locale and zone separately even if their combined formatting
key is unchanged. The clock provider still owns presentation caching.

## Live time publication

The clock adapter now drives cp_clocks_advance through cp_session_present.
The shared presentation cursor carries the exact slot generation for
a role query and its subsequent show. Keep both the Turn and Names
loans until completion. Their typed storage is still supplied by core.

## Links, admission and styles

The shared region dispatcher consumes the links group's forest
decision directly. It also exposes the bound edge membership check
for inspection and the Repeated callback order for styles. Import
the original links module beside the shared dispatcher. See EXPORTS.md.

## Timer diagnostics

The joined session uses cp_timer_boot_error for gate_step startup
refusals. The clocks group can use the same entry point and the
original core-eval debug writer. See EXPORTS.md for frame order,
wire format and size retries. All shared interface requests now
have a published provider or a recorded adoption.

## Group intake at aa4e82d684

All 53 group base copies agree with 007. The combined ledger
accepts both crate-relative references to session and writer-relative
references to sibling groups. Keep each claim with its assigned writer.

- Admission can continue to return bit 32 and the low word from
  cp_direct. The admitted plan owns the count loan. Tabs and styles
  keep the existing layouts, mounted column and saved pane map.
- Data can use the shared evaluator at site 1. The session bridge
  already finishes scope.reads after the data callback.
- Rows retains its private payload, patch and page helpers. Keep one
  generation across item, key and context loans. The session remains
  responsible for publication. Its arbitrary typed payload, nested
  render, ledger and page suffix loans still require the providers
  described in rows/NOTES.md. Tabs can reuse those loans.
- Windows keeps generation-high slot words and slot-first traversal.
  Keep the single mounted member and instances providers. Window
  cases can use the ready index and list interfaces. Complete window
  feedback, retained delivery and page retry are still pending
  producer work. No coverage for these is implied by the join.
- Links keeps one PlanRef table across all callers. Direct engine
  Arc and Rc holders still need adoption at their own boundaries.
  Never allocate an independent table per mounted session.
- Clocks can call the five requested exports from the session ABI.
  The combined adapter now installs the immutable context pages
  immediately after installing the snapshot. Standalone clocks keeps
  its own comparison and effect APIs. The session also supplies typed
  timer diagnostics and the borrowed Turn and Names call protocol.

## Live key storage for clocks

The full session now uses the paged CpLiveStore interface in
EXPORTS.md and session/oracle/adapter/live_pages.rs. One generated
bank replaces the Vec of independent Snapshot handles. The
standalone clocks install_pages path can still use the compact
interface. The two paths share cp_clocks_context_chunk and
cp_clocks_stage_stream. Keep both inputs aligned at 65,536 bytes.

## Integration at 9103dc16d5

The ledger recognizes all sibling names from GROUPS.tsv. In
particular, the two clocks claims on session/live_store.lsrk and
related sources resolve from the crate root. All 115 paths validate.
The join normalizes two-space sources such as admission/direct.lsrk
and compares overlapping core declarations before selecting one.
All 55 group base copies match snapshot 007.

* Admission and styles now share core status values, CoreSpan and
  core_admission_compare. Session cases can use cp_guard_calls and
  cp_names_text_style from styles/computed.lsrk and translate.lsrk.
  The closed-style admission and Rust-only size checks still need
  independent evidence. Keep the existing shared records and the
  same loan through both admission callbacks.
* The data journal and both windows owners have distinct archive
  prefixes. Rows readers and the original index helpers precede
  windows. The typed graph, Book, row context, scroll and selection
  loans in NEEDS.md remain open integration work. Use the same
  candidate loan across refusal. Never synthesize a replacement
  identity from its serialized bytes.
* The tab commands, panel updates, rows and windows can keep the
  existing presence and insertion encodings. Keep ColumnLink and
  pane snapshots alive until the layout result. The host clock,
  router and reader must all retain their previous values on refusal.
* Region cases can keep using integrate.overlay with their own
  evaluator facade and regions.configure. The additional core host
  library is installed only by the lead's integrated run. Use the
  original ValueError and acquire route loans only when requested.
  Session cases should keep the regions table and verify cost and
  census separately. The matching stock census failure still blocks
  integrated credit.

## Through 6af607bf61

The index ledger now supplies all three claims. The historical ledger
is retired from aggregation. The original owner is still used by the
parent overlay while the group checks its new lease protocol. The
thread work and wide reservation requests are tracked below.

Rows and clocks can use sibling paths and the shared vendor tree in
coverage. If a group has its own private vendor copy it wins. The
parent join normalizes the two-space admission source. The root
aggregator now resolves the shared traps path from timers.rs too.

Links should retain a single PlanRef owner across the graph. The public
Arc conversion still fails on the unmodified client. Keep reporting
that boundary and the census. Region cases can use the same parent
ledger and existing display and region interfaces.

### Index follow-up

Wide reservation, node and undo references, work loan, charge and
reverse cursor are published in shared/index_limits.lsrk. See EXPORTS.md
for the exact reply and tag conventions. CpIndexWorkLoan keeps the
existing one-field CpIndexWork compatible for old clients. The writer
can adopt the loan in the current compact tree before introducing
segmented pages. Check rollback_limit.rs against the actual journal
after wiring each counted read. The parent still records that difference.

### Windows and rows after the 64-bit map update

Rows now returns CoreColumnRead and takes a separate present flag.
The joined build adapts the two old calls from windows/zeroes.lsrk.
Use present: value!=0 on the set update and as_u64(found.present)
on membership. Once both calls change in the group, the parent
projection becomes a no-op. The joined check also reruns the stock
window zero vectors on the current rows map.

### Plan loans at 6af607bf61

Links, session, rows and tests can use shared/slot_values.lsrk with the
original plan/shared modules. See EXPORTS.md for dependencies. Use the
u32 SlotsId accepted by plan_slots_read. Keep one PlanValue store for
all forks of a session. Retain borrowed results before replacing a row.
The native Rust adapter still needs graph and reference views.

### Scope and read-set loans

Session, timers, rows and tests can now import shared/scope.lsrk and
the provider evaluator from vendor/engine/core-eval/shared. See EXPORTS.md.
A nested read can insert before the old prefix. Save and restore the
entire set. Reuse shared/value_tags.lsrk for PlanValue replies and for
the session action and parameter paths.
