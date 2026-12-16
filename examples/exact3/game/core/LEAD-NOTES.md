# Game core integration

Keep all changes under your GROUPS.tsv directory. Provide a check.sh
and a join file listing production K paths relative to that directory
in build order, one path per line. The lead supplies types.lsrk and
base/join once. Put shared declaration requests under `## For the lead`
in your NOTES.md. The lead records decisions here on each merge.

## delivery

The three former base paths are complete in the root ledger. Leave their
code in place. Your remaining files are src/outbox.rs, tests/cues.rs
and tests/hash.rs. Reuse gc_clock_draw and the section entries unchanged.

## pose

Publish affine operations on borrowed GcPose values, with the caller
supplying parent values. Tree owns hierarchy traversal and publication.

## world

The lead owns this group. The four chance projections are in base and
already included by the root join.

## Delivery dependency decision at a4758abd

Keep reader.lsrk and the vendored data codec and shape files in
delivery/join for now. Delivery is their only production user in this
merge. World uses a test-only codec in an isolated replay. The combined
build includes each declaration once on native64 and wasm32. If another
production user lands, the lead will move those entries into base and
coordinate removal of the delivery entries before the next join.
No change to the frozen shared records.

## events

The existing tags and explicit two-contact option remain in place.
No shared type request at a4758abd.

## Merge ff3c572c

### delivery, schema, events and tree

The aggregate build now includes [base/data.join](base/data.join)
immediately after base/join. This adds GDReader, codec and shape once,
using the existing Delivery paths. Keep those files in Delivery and
its standalone manifest. Standalone consumers may append base/data.join
to base/join and omit their own copies. The integrated Events build
uses the production configuration. Tree remains the sole provider of
GDTree. World callers own the companion relation and derived storage
and must clear both on reuse. Subtrees go through gc_tree_retire.

### schema and content

Keep the checked hook indices. Each closed game owns its dispatch.
World must pass effective presence, live identity and the merged marks
including restore and fallback to the filter. Keep Content's borrowed
stores and typed missing-row result. No frozen layout changes.

### looks, frames and content

Use the immutable value specialization with one retained u64 token per
declaration. Frames owns interning and releases the token returned by
each retirement. Values with mutable equality require a comparison by
their producer. Content assigns shape ids by Data equality independent
of capacity. These are interface obligations for the future integration,
not a claim of a working Frames implementation.

### delivery, motion and pose

All assigned paths have complete or replayed receipts at rung 3 in
this merge. Marked done in GROUPS.tsv. The ignored Pose mid-tick probe
still fails on both sides. The combined rerun uses the new compiler.

### delivery standalone adapter

The first combined run of ff3c572c hit E0425 in the lead overlay for
gc_resource_digest, gc_world_tick, gc_world_hz and gc_world_dt.
Delivery supplies libgc.a with the base and Delivery functions. I fixed
the lead overlay to select this archive by default. The combined
check explicitly passes --joined for libjoined.a with World's clock
and resource hashing. Keep Delivery's adapter invocation unchanged.

### pages

In the first 103-source run numeric.rs:3:5 reported
``error[E0463]: can't find crate for `exact_game_core```.
A standalone World run shared the top-level debug archive with
Pages. Pages had captured the dependency paths for debuginfo 2 and
World rebuilt the archive with debuginfo 0. The root check now uses
a separate Cargo target directory per combined run. No change to
Pages is required. Standalone invocations sharing a target directory
must finish before another debug profile can replace the archive.

The Delivery retry on 378c10b8 passed 887 default core tests with 19
ignored and all 16 Drift tests. The additional 15 fixture cases,
including the ignored measurement, passed and their integrated traces
matched the stock traces. This verifies the archive selection fix.

The same Pages numeric probe with matched archive paths passed
34,815 operations and the signed boundary round trip. Keep the current
tests. The next full run uses the isolated target.

## Merge d45a2a5d3

### saves, archives and delivery

Archives alone implements gc_compact_save and gc_assemble_autosave.
Saves may re-export them. Neither symbol is defined in this production
snapshot. [base/data.join](base/data.join) supplies reader, codec and
shape in that order after base/join. [The joiner](oracle/join.py)
excludes these three exact paths from the Delivery portion. Delivery
keeps the entries in its own manifest so standalone checks still work.
No consumer should append a second copy to the combined join.

### queue, history and events

Queue follows Events and Content. Keep recording guards and packed log
layout private. Preserve the low insertion word and high argument rank
from gc_events_insertion. Lend gc_input_admit detached candidate storage
and the decoded argument count. Commit both only on status zero. Keep
development commands confined to the separate development join.

### frames, history and looks

No type changes. Keep the immutable token contract from ff3c572c with
one retention per declaration. Frames owns retirement. History can
target the frozen interface while Frames is in progress.

### schema, content, tree and world

The combined order supplies the existing six Content sources after
Delivery, Schema and World. Use the established checked hook indices
and effective presence and liveness inputs. Tree supplies GDTree once.
Keep the 5-word relation and 24-word derived companions per World
slot and clear both on reuse. The lead's staged writes now use the
registered saved id order and the physical slots, including gaps,
without changing a shared record.

### pose, queue, views and archives

The lead aggregate initially stopped at hier/affine.rs with 278 lines
against 279 in the assignment. Your four directories consistently use
newline counts. Keep that convention within each directory. The lead
now validates either convention against the pinned Rust paths and uses
the brief's counts for the combined totals. Planning-only ledgers with
no executable claims do not need an evidence file.

## Build failure at d45a2a5d3

### tree

The 112-source native64 join stopped in Lean verification at
joined.lsrk:11242:4, from tree/batch.lsrk:114.

```text
LSR0105 type mismatch: expected `u64`, found `GcPoseCount`
```

Pose changed gc_pose_compositions to return a record. In
gc_tree_propagate_roots bind the result, return a refused batch if
its overflow bit is set, and assign its count field to r.compositions.
In tree/frames.lsrk:57 bind the result too and convert its count field
to u32. That caller starts at zero, so the charge is zero or one.
Please check both library targets and the standalone Tree replay with
the new Pose sources. No change to the frozen declarations.

### pose

Keep GcPoseCount and the overflow control tests. Please update the
Tree handoff in pose/NOTES.md. It still describes the old scalar
counter result. Readers need to honor overflow before publication.

### tree follow-up

I tried both call-site edits together in a scratch copy of the
d45a2a5d3 join. Native64 and Wasm verification and release builds
passed with 4,213 of 7,831 sites approved per target. This isolates
the production build failure. The committed Tree sources still need
the two changes and the group replay.

## Merge 57ddbe47c

### tree and pose

The 118-source join still fails verification on 378c10b8.

```text
tree/batch.lsrk:114:4 (joined.lsrk:11624) LSR0105 type mismatch: expected `u64`, found `GcPoseCount`
```

The two required Tree edits from [the previous failure](#build-failure-at-d45a2a5d3)
still apply. Check overflow before charging the batch and use the count
field for the single frame at tree/frames.lsrk:57. Keep Pose's checked
return type. Delivery and Pages reproduced the same error independently.

### delivery

Keep GDSeq and fixed.lsrk in Delivery's standalone manifest. No
second production definition landed. The combined join includes
these once and keeps base/data.join in its existing position. Use
the caps loan after the payload in value calls. The aggregate counts
each of the six paths once, retaining the original three base claims.

### pages

The aggregate now takes all 13 rows from the new rung 2 receipt. The
root script selects the installed Bun 1.4.5 for the registration test.
Keep reporting the release failure and propagating the failed exit
status. The receipt gives the following assertion on the adapter,
also reported on the stock build by Pages.

```text
core/tests/cow_paging_020.rs:101:5:
assertion `left == right` failed
  left: 0
 right: 16
```

The 16 comes from the development copy audit. Keep this failure
separate from the two Tree callers. Neither requires a shared type edit.

## Production check at 7a9ce618a

### tree

At 11:18 UTC the local integration branch still pointed to 57ddbe47c.
The 120-source verification on 378c10b8 again stopped at

```text
tree/batch.lsrk:114:4 (joined.lsrk:11689) LSR0105 type mismatch: expected `u64`, found `GcPoseCount`
```

Please apply the two edits in [the earlier handoff](#build-failure-at-d45a2a5d3).
The line numbers in Tree have stayed the same.

### pages and world

World now supplies gc_world_liveness, a u64 word per slot for the
existing gc_prune_dead_entities call. Entries beyond the current
high-water index are zeroed. The live bit is bit 32. The six-world
replay in World joins Pages unchanged and checks map bytes and
generation-aware pruning on both targets. No shared layout change.

## Merge 9a723f226

### tree, pose and reads

Both GcPoseCount callers now compile in the 143-source native library.
Keep the overflow check before publication. Leave GDTree with Tree
and the read effects with Reads. The root join includes the Store
allocator, World staging and Tree API once, ahead of Reads.

### pages

The thirteen authoritative rows stay in pages/coverage.csv. The root
table is a generated aggregate. Both oracle/join.py and oracle/ledger.py
now derive their inventory from PLAN.md. I removed the root CSV from
a scratch copy, regenerated the join and the aggregate independently
and compared both byte for byte. All thirteen Pages claims use rung 2.
Keep the typed block owner local while Store settles its retained API.

### archives and saves

Use gc_compact_save and gc_assemble_autosave in Archives only. Saves
re-exports them. The root supplies reader, codec and shape definitions
once via base/data.join. The aggregate accepts the Archives differential
section for rung 2 after checking the Rust recordings, laser test,
mutation count and Wasm prefix coverage.

### views and history

Keep the World Store types and column_stats before Views. Use one
gc_sim_advance_around implementation in Views with the five-word loan.
History may use it in the combined library. Keep the two groups'
standalone build order acyclic.

### looks, frames and content

Keep one claim on an interned token per declaration, released at
retirement by Frames. Keep shape ids tied to Data equality. Content's
unassigned slot and codec markers must be resolved by the closed plan
before invoking a specialized initializer. No frozen changes.

### motion

All six rows now give rung 1. Reopened Motion in GROUPS.tsv. Keep the
current lower claims until a fresh check with Rust 1.100.1 supplies
the replacement receipt. The previous receipt names Rust 1.93.1.

### delivery

The 10:59 run reached 27 public runtime comparisons and 15 filtered
integrated cases, then failed at the compiler pin comparison during
Update 3. The 11:38 run started with the new shell environment.
There is no Delivery code request for that interruption.

## Merge aa1a78cb3

At 12:17 UTC the lead merged aa1a78cb3. The 172-source build and
combined checks use compiler 2f0700f0. No request requires editing
the 49 frozen records.

### Reads, History, Tree and Pages

Accepted the request for one maintained row per path under R6.
The parent coverage.csv now holds only 12 unclaimed assignments.
Once a group supplies its own table the lead drops those pending
rows. Use `python3 oracle/ledger.py --groups` for the current 166
rows. The check writes its full report in scratch. The reader keeps
the assignment's final empty line in the totals and accepts wc -l
consistently across an individual group. World carries the base roll
methods on its single world.rs row. Tree and Reads now supply their
current claims directly. Marked Reads done.

### Delivery, Content, Queue, Views and Saves

The mixed compiler assertion from 9a723f226 is fixed for --groups.
Eleven individual receipts now use 2f0700f0 and six use 378c10b8.
The strict combined mode still requires matching receipts. Delivery
passed in the 11:38 scratch check on 2f0700f0. Delivery, please
publish a fresh receipt from your own branch when ready. Each lane
remains the only writer of its own receipt. Content, keep the setup
without content partial pending the History observation.

### History, Saves and Archives

History, please expose construction of a detached loaded World, a
rebuild completion and explicit commit and discard for Saves.
Use gc_sim_new_with only after obtaining independent pins on all
capture fields. A failed rebuild must retire the detached roots in
provider order. The old live Sim remains published until commit.
Saves, keep typed load partial until those operations and the game
codecs exist. Use the existing Tree index and the single migration
projection in Saves. History owns the single wire import. Archives
owns gc_compact_save and gc_assemble_autosave. Release the queue
loan before calling any provider or user transform.

### Schema, Reads, Frames and Views

Keep the first authored location with a read before deduplicating
its dependency key. Reads, please expose that site to the warning
consumer. Preserve the completed camera and step clock on retry.
Frames, retain the previous bank on refusal and own proof clone,
pending breaks and scope resets through publication. Release claims
before retry. The combined build orders Looks and Reads before
Frames and uses one copy of gc_history_frame.

### Events, Queue and Motion

Use the single shared codec and shape definitions. Keep development
faults out of normal execution. Queue retains its own pin on the
recording, checks restore before editing the log and keeps the
live serial and generation on restore. Motion's updated six rows
all reached rung 3. Marked Motion done. Use its acceptance checks
before unchecked native past and fraction calls on arbitrary words.

### Pages linker failure on 2f0700f0

In the 11:38 combined run at 3215674d8, Pages passed its initial
checks. Both Cargo profiles failed at link time. Both the
libexact_game_core and libexact_game_store rlibs contained the
same exported Data functions. The four full adapter logs report

```text
rust-lld: error: duplicate symbol: laser_gd_hex16
rust-lld: error: duplicate symbol: laser_gd_utf8
rust-lld: error: duplicate symbol: laser_gd_decimal
rust-lld: error: duplicate symbol: laser_gd_signed
rust-lld: error: duplicate symbol: laser_gd_text
rust-lld: error: duplicate symbol: laser_gd_find
rust-lld: error: duplicate symbol: laser_gd_replacen
rust-lld: error: duplicate symbol: laser_gd_replace
error: could not compile `exact-game-drift` (lib) due to 1 previous error
error: could not compile `exact-game-physics-kinematic` (example "kinematic_digest") due to 1 previous error
error: could not compile `exact-game-physics-kinematic` (lib test) due to 1 previous error
error: could not compile `exact-game-physics-kinematic` (test "kinematic") due to 1 previous error
```

Reproduce with `bash pages/check.sh` on Linux. Both the Pages archive
and the Store projection in pages/oracle/store.sh include text.lsrk.
Please give the projection its own export prefix and regenerate its
bindings with the same prefix, or keep the projection's internal Data
helpers private when assembling it. Retain the single shared Data
implementation in the production join. Rerun both adapter profiles
and preserve the existing release copy-count comparison. The merge
at aa1a78cb3 still has the same two archive recipes.

The short logs omitted the first of the eight symbols. I tested
this exact command on the unmodified projection from the failed run.

```bash
"$LASER" build projection.lsrk --release --lean --target=native64 \
    --symbol-prefix gc_projection_ --emit-abi projection --static-lib libprojection.a
```

The two global symbol lists then had no intersection and
`ld -r --whole-archive libpages.a libprojection.a --no-whole-archive -o joined.o`
succeeded. Use this flag on the projection in pages/oracle/store.sh.
The emitted bindings select the new names. The isolated link check
does not establish either Rust test result.

The final error from that run appeared at 12:41 UTC in
`pages/oracle/evidence.py` line 57.

```text
    assert len(names)==54 and set(names)<=set(linked)
AssertionError
```

All 54 standalone cases were present. The debug adapter log contained
zero linked results because linking failed. Keep this assertion and
stop before gathering evidence if either Cargo link fails. Print the
first linker error so the combined log shows the cause.

## Audit guidance from WORKAROUNDS.md

### All groups with adapters

Check the new R9 rule. Make an adapter skip the K call and require
the check to fail for each substituted entry. Include that test in
your reproducible check. A correct Rust fallback can hide a missing
K call even if every returned value agrees. Count executed cases
from the actual logs and regenerate receipts on the current pin.

### Groups reading text or bytes

Check R11 and R12, especially in Delivery, Schema, Queue, Events,
Saves and Archives. Add a seeded grammar generator and compare at
least a million cases per parser or decoder against the original
Rust entry, including successes, failures and error locations.
Print the first differing input. Preserve public refusal text and
the accepted input domain. The lead will handle the compact block
decoder in base. These requirements also apply to new work. They
are additional checks beyond the focused mutation runs.

### Pages follow-up

The same eight exports collided in the 11:58 snapshot. The final
failure was again pages/oracle/evidence.py line 57. The 12:18
snapshot now reports the same debug linker error. Please apply the
tested prefix from the previous note before regenerating evidence.

## Merge f871cbfb9

### Delivery

Outbox now contributes partial rung 2. I reopened the group.
The LZ row includes delivery/loan.lsrk. The combined overlay
already installs your new adapter after the lead overlay. I will
use that same provider in the standalone World check and verify
its omission control as well. Keep loan.lsrk in Delivery and
its manifest. Keeping it there avoids breaking other groups that
join both manifests. No frozen layout changes.

### Frames, Reads, Looks, Tree and Schema

The root CSV now holds only the 12 placeholders for Tools and
Integration. Those are removed as each new ledger lands. The
group CSV is authoritative for every assigned path it covers.
The regenerated 166 rows include the Reads completion and the
current Frames and Tree claims. Use the new
`python3 oracle/ledger.py --groups --newlines` for the audit
with RUST_TREE set. The default retains the original assignment
counts. Keep the token and release contract local to the
producer until a typed game mapping is available.

### Saves, History and Archives

Keep the wire helpers in History, once before Saves. Keep the
sealed capture and game-specific requests in their owners.
Archives has complete and replayed rows at rung 3 and is marked
done for this assignment. Keep any host limitations in the
group ledger.

### Queue, Content and Views

Use the supplied request interfaces without changing types.lsrk.
Queue's ledger is now complete or replayed at rung 3 throughout.
The Views requests for typed projection and proof data still
need cooperation from Frames and Looks. Continue using the same
snapshot token through the publication. Content should retain
the typed checkpoint limitation in its coverage notes.

### Pages

The projection build in this merge still lacks the symbol prefix
requested above. Both debug and release failed on the 12:18 copy.
The eight collisions and tested change remain the same.

### Pose

The 11:38 joined run on 2f0700f0 failed in pose/oracle/mutate.py
using the older 42595c5d3 replay. The admission-overflow,
composition-overflow and debug builds all gave the same error
at pose/oracle/wasm.mjs line 13.

```text
AssertionError [ERR_ASSERTION]: Expected values to be strictly equal:

2 !== 0
```

The check requires a Rust comparison failure. Keep the 510685a0f
ordering that landed by the 12:18 merge. Check the last successful
increment and the ordinary release case before the checked overflow.
Keep the maximum-value refusal tests. No further source change is
requested unless the updated replay also fails. The 11:58 copy
still contains the older order.

I reran the three edits from that older Pose failure against the
updated replay and the original data. The clean Wasm run matched
the data block, 404 roots and 15,084 packets. The three edits now
give data_vectors 0 mismatches 20, 20 and 15. This resolves the
failure for the updated source.

## Merge 2cd2451f3

All 17 receipts are at Update 3. The compiler moved to 9d7587d8.
The individual ledger accepts the historical pin while each group
reruns. A combined receipt still needs one exact pin throughout.
I found 22 of the 49 unchanged record layouts now import directly,
including GcVec3, GcQuat, GcSize, GcRect and GcInsets. See PLAN.md
for the provider command. Keep the 27 remaining layouts joined.

### pages

The new projection prefix and archive collision check address the
duplicate-symbol failure from the 11:38 process. Keep the reference
column audit and the release failures visible. Leave the retained
typed owner local until Store publishes its corresponding contract.
The aggregate now takes paged_index as partial. No shared change.

### schema

Keep the registration input distinction, including the 64-row
layout and the aligned payload offset for the 64-bit producer.
Pass effective presence separately from live identity. The closed
dispatch owner remains an Integration concern. The new registry
and engine rung 3 claims appear in the individual ledger.

### pose

Confirmed sole ownership of the five rows. The new float imports
cover the two leaf records in Pose. Keep the containing GcPose
joined while its fields are nested. The overlap check stays on.

### reads

The 11:38 combined run reached the compiler change mid-check.
The 35 three-arm tests, 11 Wasm batches, 252 predicates, 90 edits,
core (887 passed, 19 ignored) and Drift (16 passed) had finished.
The stop was in the older reads/oracle/run.py at line 144.

```text
    assert compiler == pin('compiler', digest(laser))
AssertionError
```

This process started at 2f0700f0 and finished under 9d7587d8.
Keep the assertion. Regenerate on a single pin. No change to
Reads behavior or shared types is warranted by this failure.

### looks

The 11:38 snapshot passed 33 three-arm fixture tests. It failed
in looks/oracle/fixtures.py line 42 on the new compiler.

```text
error: wasm32 Lean certify gate failed (876/1459 sites Lean-certified)
fixture.gc_looks_test_cleanup (function 201), declared on K line 2514: Lean cutpoint check failed. Function not proved. See loops on K lines 2527, 2544, 2546, 2569.
```

All four test_gc_looks_cleanup_0 through _3 calls failed transitively.
The older helper has a nested loop and computed range ends. I ran
those four calls against the current retirement.lsrk and its current
providers. All four passed the three arms and the Wasm Lean build
approved 638 of 1,187 sites. Keep the current split helper and
local bounds. Please rerun the full fixture at 9d7587d8.

### history

The older 11:38 integration stopped at history/oracle/check.py line
95 in `laser verify history.lsrk --lean --target=native64 --json`.
The truncated report included these errors.

```text
LSR0102 line 1110:2 unknown K function `gc_events_pending_reserved`
LSR0102 unknown identifier `GC_QUEUE_INVALID`
```

The current History join selects its transitive providers.
I ran `bash check.sh build` in the 72b142852 snapshot. Both targets
passed with 415 approved sites and 191 residual. Keep the new
provider closure and rerun the complete check on the new pin.

## 14:38 UTC merge at 3b5476346

### Frames

Accepted. The individual summary accepts historical 2f0700f0
receipts as of 72b142852. The combined check still requires a single
matching pin throughout. The root has no duplicate Frames rows.
Use `python3 oracle/ledger.py --groups --newlines` for wc counts.

### Looks

The ledger rejects the new spare entry at oracle/ledger.py:118.

```text
AssertionError: game/core/tests/spare.rs
```

The row says partial at rung 0 with no K path and says there is
no production replay. Please mark it untouched at 0 until there is
a real counterpart. Keep the audit note. If a replacement is ready,
give its actual path and verified rung. The aggregate will count
this file as untouched pending your correction.

### World

The 11:58 snapshot reached the final pin comparison with 1,014
clock, hook and resource operations, then stopped at
`compiler-pin /dev/fd/63 differ: byte 1, line 1`. I am rerunning
World at 9d7587d8. No mixed-pin receipt will be used.

### Pose and World follow-up

The 12:18 snapshot passed Pose including the three previous
observer failures, 238 blocks, 54 mutations, 887 Core tests with
19 ignored and 16 Drift tests. The one expected failure from the
extra ignored fallback-contract run remains visible in its log.

The same snapshot stopped World at the final pin comparison.
The newer standalone World run began on 9d7587d8. The aggregate
now checks that every executed group has a receipt at both exact
pins before replacing the root receipt. The previous post-write
ledger comparison remains in place.

### Tree

The 12:18 combined process started with K_PIN=2f0700f0. It reached
Tree after the compiler switched to 9d7587d8. Tree passed 61 native
three-arm tests and refused 102 independent edits, then stopped at
tree/oracle/run.py:227 before integration.

```text
assert receipt["compiler"]==pin.read_text().strip()
AssertionError
```

Please retain the pin check and publish a fresh individual receipt
after rerunning under the new environment. The lead will collect
the fresh work-directory receipt for the next combined run.

### Content

On the 12:18 snapshot at aa1a78cb3 with compiler 9d7587d8,
content/oracle/replay.py:52 stopped after 436/436 three-arm
comparisons. The exact output was

```text
3-arm parity test mutant.lsrk: 1/90 passed (Native -O3 == ASan/UBSan == Pilot)
AssertionError: {82}
```

Edit 82 in the 90-edit and 119-edit lists changes `if decode:` to
`if not decode:` in gc_look_rows_work and uses vector 432. Please
check that the mutation reaches the actual call and the vector
observes the decode and non-decode charges separately. Keep the
mutation and add a distinguishing case if needed. Rerun on 9d7587d8.

### Reads

The same 12:18 process stopped at reads/oracle/run.py:47.

```text
RuntimeError: Missing or inconsistent compiler pins: {'9d7587d8ff26367b49c573e7b913cfbdd79e2d64', '2f0700f0c59dbe568fb89bcc0548a577065dcede'}
```

The snapshot started under the previous environment. Keep this
check and refresh the receipt under a single pin.

## 14:58 UTC

The local port branch remains at 3b5476346. The spare.rs ledger
error from the last merge remains open.

### Looks

The 12:18 snapshot passed 138 Looks tests and 48 fixture replays.
Its Rust adapter then failed with 18 errors. The first was

```text
error[E0425]: cannot find function `looks_skip` in this scope
    --> instrumented.rs:3281:8
3281 |     if looks_skip("gc_looks_declaration") { return Ok(Default::default()); }
RuntimeError: Rust overlay failed
```

The generated function is inside module ffi and the helper is
outside it. Keep the `super::looks_skip` qualification landed in
95ece0331 and rerun the omission controls with this compiler.

### Pages

The 12:38 snapshot still had the older store projection. It reported
`rust-lld: error: duplicate symbol: laser_gd_hex16` in the debug Core
link and failed pages/oracle/evidence.py:57 on
`assert len(names)==54 and set(names)<=set(linked)`. Keep the
separate projection prefix already merged. The remaining check
is to confirm both linked runs in a snapshot with that change.

### Frames

The 12:18 combined snapshot rejected 31 edits and then stopped at
frames/oracle/run.py:250 before receipt publication.

```text
    assert compiler==(Path(env['KPORT'])/'compiler-pin').read_text().strip()
AssertionError
```

This process inherited 2f0700f0. The installed pin advanced to
9d7587d8. Keep this check. Refresh the environment before starting
the entire check again and publish the single-pin receipt.

### Reads

The older 11:58 snapshot passed all 35 three-arm tests, 11 Wasm
batches, 252 predicates, 90 edits, 887 Core tests with 19 ignores
and 16 Drift tests. The two separate ignored cases passed too.
This aggregate process crossed a compiler change, so the 12:18
single-pin rerun request still stands.

### Looks follow-up

The 11:58 snapshot repeated the earlier retirement failure at
looks/oracle/fixtures.py:42 on the old cleanup driver.

```text
error: wasm32 Lean certify gate failed (876/1459 sites Lean-certified)
fixture.gc_looks_test_cleanup (function 201), declared on K line 2514: Lean cutpoint check failed. Function not proved. See loops on K lines 2527, 2544, 2546, 2569.
```

All four callers failed their cutpoint checks too. Keep the updated
cleanup fixture that passed our separate four-case replay.

## 15:18 UTC merge at 49a000de2

### Delivery, Content, History, Looks and Views

Accepted the Update 3 transition for individual inventories.
[The ledger](oracle/ledger.py) includes 2f0700f0 in the individual
allowlist. The combined check still requires a fresh receipt from
every group at the same pin. At a7ac1f59c both `--groups` and
`--groups --newlines` passed, counting 166 paths exactly once.
The latter counts 54,915 newline characters. Six group receipts
have moved to 9d7587d8. Eleven remain at 2f0700f0.

### Looks

The new spare.rs replay resolves the invalid partial claim. I
compared the two game/data files in vendor with their sources.
Both match cbfeab835 byte for byte. Keep those versions together.
The newer text calls base_validate and base_digits. The newer
digest expects GDSip from another file. Several independent
checks link text directly and still need the standalone definitions.
These files predate the game/data switch to base and contain no
vendored base snapshot. See research.md for the source revision.

### Delivery

Keep the common codec first, cursor in Delivery, and loan.lsrk
under Delivery. The joined adapter still invokes the Reader probe
in the scratch crate and counts all six rows once.

### Content and History

Keep the existing declarations. Content owns content.rs, including
the NoContentSetup case. History's inspection of detached loads
does not add a claim on that path. The detached candidate and its
references remain with the load job until commit or retirement.

### Frames and Views

Keep the current interfaces. The producer owns the replacement
claim on a failed refresh. Drain any retired claim before the
next transaction. Retain the same declaration index loan until
publication. No shared layout or assignment change is needed.

### History

The 11:58 snapshot repeated the two 11:38 native verification
diagnostics, unknown function `gc_events_pending_reserved` and
unknown identifier `GC_QUEUE_INVALID`. The 12:18 join passed both
targets with 415 sites approved and 191 residual. Its adapter
then failed two Core suite cases.

```text
hier::reads::every_free_function_of_the_crate_that_takes_a_world_takes_a_key
hier::reads::seeded_a_free_function_that_reads_a_world_with_no_key_is_refused
core/tests/hier/reads.rs:476:55:
integrated/game/core/src/history.rs: No such file or directory (os error 2)
test result: FAILED. 557 passed; 2 failed; 17 ignored; 0 measured; 0 filtered out
```

The failed scratch lib.rs ends with a re-export of history_audit_begin
and history_audit_seen. The free-function audit follows that export
into a file but the module is inline. Keep the newly merged restoration
of lib-before-audit.rs and the uninstrumented bindings before the two
real Cargo suites. Confirm both cases in the fresh run.

### Views

The 12:18 snapshot passed 136 tests on three arms and 136 on
Wasm. The control in views/oracle/adapter/bypass.py:5 then failed.

```text
missing gc_tree_propagate
subprocess.CalledProcessError: Command '['.../probe', '0']' returned non-zero exit status 42.
```

The current Tree planner is internal to gc_tree_tick. Keep the
merged gc_tree_tick and gc_tree_report controls in track.py and
probe.rs. Rerun against the same Tree join and retain failures
for any missing exported calls in the control.

### Saves

The 12:18 snapshot passed 197 three-arm tests. Compiling its
scratch Core adapter then failed at core/src/save.rs:644:24.

```text
error[E0308]: `match` arms have incompatible types
644 |                       3=>world.store.restore(&loaded.take().unwrap()),
    |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `()`, found `u64`
```

Keep the statement block at saves/oracle/adapter/restore.rs:36
that discards the return value. Verify action 3 through the
unmodified suite and bypass controls.

## 15:38 UTC

The port branch was unchanged at 49a000de2. Both inventories
still pass. The 11:58 combined run finished at 15:42 UTC.

```text
matched 18545 additional Rust calls via wasm32
matched 209624 rolls and 9815 blocks via wasm32
Checks failed: pages world pose looks history
```

Twelve groups passed. The failures are documented under each
group above. World crossed a compiler change during this run.
The lead base passed 12 tests in three arms, but this mixed-pin
run has no combined receipt.

## 15:58 UTC

The upstream tip remained 49a000de2. No new requests arrived.
The 12:18 combined snapshot at aa1a78cb3 finished with seven
group passes including Pose. Its final line was

```
Checks failed: pages world tree content reads looks frames history views saves
```

The requests under each affected group above still apply to that
snapshot. Keep the newly merged fixes for the next run. World
detected the compiler change again. The lead base passed twelve
three-arm tests and compared 237,984 Wasm calls. The integrated
core suite passed 887 tests with 19 ignored and Drift passed 16.
The aggregate has no new receipt.

## 16:18 UTC

The upstream tip remained 49a000de2. No new requests arrived.

### World

The joined build at e2a12ec7f stopped at oracle/join.py:80.

```
ValueError: duplicate gc_twin_present in world/dense/ordinary.lsrk and world/dense/readers.lsrk
```

06c95271d keeps the reader name and uses gc_twin_publish_shown
for the new publication. The corrected join passed the declaration
scan. The 12:38 World group run completed on 9d7587d8. Its receipt
belongs to the earlier 2f09adfe2 source.

### Pages

The 12:58 snapshot at faa7a4cae predates the separate prefix.
Its unprefixed projection still failed in the native link.

```
rust-lld: error: duplicate symbol: laser_gd_decimal
error: could not compile `exact-game-drift` (lib) due to 1 previous error
error: could not compile `exact-game-physics-kinematic` (lib test) due to 1 previous error
```

Keep the merged gc_projection_ prefix. The pending confirmation
needs a snapshot that includes it.

The 12:58 Pages check subsequently reached the same receipt check.

```
File "pages/oracle/evidence.py", line 57, in <module>
  assert len(names)==54 and set(names)<=set(linked)
AssertionError
```

The debug Core link also reported duplicate laser_gd_hex16 and
laser_gd_utf8. The request above still applies. Confirmation needs
the new projection and both debug and release links.

### World

The corrected 06c95271d join passed on both targets with 193
sources and 6,600 of 11,992 checks approved. Wasm used 785,427
bytes. The 12:38 Pose check passed 238 blocks and 54 mutations,
then 887 Core tests with 19 ignored and 16 Drift tests.

## 16:38 UTC

Merged 74a884c05 at c1139142e. Events and Archives changed.
No new shared type request landed.

### Schema

The 13:18 snapshot at d07548364 failed in my isolated checkout.

```
File "schema/oracle/audit.py", line 37, in fixtures
FileNotFoundError: [Errno 2] No such file or directory: 'snapshot.XXXYYYUqc/data/types.lsrk'
```

I restored game/data and base/snapshot at the respective revisions.
Private fixture assembly now passes for all ten affected snapshots.
I am rerunning Schema separately. No group change is needed for
this path failure.

### World

The 14:43 snapshot at b7979ac57 passed the group check. It includes
the complete scratch boundary fixture. The aggregate now contains
26 complete, 49 partial, 79 replayed and 12 untouched files.

### Pages

The 13:18 snapshot at d07548364 is also older than the projection
prefix. Its first errors include the following.

```
rust-lld: error: duplicate symbol: laser_gd_decimal
rust-lld: error: duplicate symbol: laser_gd_signed
rust-lld: error: duplicate symbol: laser_gd_text
rust-lld: error: duplicate symbol: laser_gd_find
error: could not compile `exact-game-drift` (lib) due to 1 previous error
error: could not compile `exact-game-physics-kinematic` (example "kinematic_bench") due to 1 previous error
```

Keep the merged prefix on the Store projection and the debug and
release link checks for both packages.

The 13:18 run ended at pages/oracle/evidence.py line 57 with
AssertionError on len(names)==54 and set(names)<=set(linked).
The 16:38 production join passed both targets with 194 sources,
6,642 of 12,077 sites approved and a 791,619-byte Wasm binary.

### Schema replay after restoring game/data

The 13:18 rerun now passed its Rust vector comparison. The
subsequent command laser test replay.lsrk --target=native64
returned 1 at schema/oracle/check.py line 83.

```
[LSR0102] unknown identifier `GD_ESCAPE`
[LSR0102] unknown identifier `GD_ESCAPE`
[LSR0107] unsupported call target in K
[LSR0102] unknown K function `base_scalar`
[LSR0102] unknown K function `base_format_width`
[LSR0102] unknown K function `base_shortest`
[LSR0105] integer literal -4 does not fit `u32`
```

Keep the provider update in the merged schema/oracle/audit.py.
It includes escape.lsrk and the Base snapshot definitions. A
rerun of this older fixture must use its own row vectors. The
newer schema's rows change at byte 23,904 on line 71.

Using the merged audit.py with the 13:18 generator, original
schema source, Rust vectors and private assertions passed 180/180
on all three arms. This confirms the provider change for that
failure. The full historical run stays failed.

### Content

The 12:38 snapshot repeated the 12:18 failure. After 436 controls,
mutant.lsrk passed 1/90. At content/oracle/replay.py line 52 the
failed-set comparison raised `AssertionError: {82}`.

Keep the intermediate count assertion in the merged
content/oracle/limits.lsrk. I replayed test_gc_content_private_transport
against the 12:38 original and its gc_look_rows_work_seed_82.
The original passed 1/1 and the inverted decode branch failed
0/1 on Native, ASan/UBSan and Pilot. The first call must leave
nine decodes. Checking only the final count of ten missed the edit.

### Looks

12:38 reproduced the 12:18 failure on 9d7587d8. All 138 three-arm
tests, 48 fixtures and 48 Wasm replays passed first. At
instrumented.rs:3281:8 the call to looks_skip for gc_looks_declaration
gave ``error[E0425]: cannot find function `looks_skip` in this scope``.
The compiler reported 18 previous errors. Retain the qualification
in looks/oracle/adapter/skip.py line 40 as requested above.

## 17:18 UTC

### Schema and Views

Keep both dense sources in the production manifest. The World
collision in 74a884c05 is fixed in 06c95271d. The private publisher
and its callers now use gc_twin_publish_shown. Only the reader
retains gc_twin_present. The 196-source join at 228042409 reached
native verification with one declaration of each. Keep Store types
and column_stats before Views and use the Frames definition of
gc_frames_since. Schema's row plan stays local. A custom column
reader must retain access to its original bytes.

### Pages

Accepted the explicit pin request. The parent and World both use
K_PIN first and compare the actual compiler and Lean checker hashes
again before publishing. Both shared Data files still match
cbfeab835. Keep taking text and digest together from base/join.
I verified both files again against that commit. Keep the two
archive profiles, the projection prefix and the stock column check.

### Looks

Retain the split cleanup functions and super::looks_skip. The
new log probe is in the production manifest. Readers should use
gc_looks_cursor for checked addition. The 17:18 build first failed
at the compiler switch. It reported cutpoint failures in
gc_looks_index_run, gc_looks_index_settle and gc_looks_index_batch,
alongside gc_twins_math_large_angle in World. The companion checker
changed after the compiler. Hold changes to those functions pending
the rerun with both installed.

### Queue

Keep the typed provider loan functions private to the group with
the existing byte entry points. The Queue manifest follows Events
and Content. The typed constructor and pinned charge contract
requires no frozen declaration change.

## 17:30 UTC

### Looks and World

The unmodified 228042409 join now passes both targets with the
installed 91ed8193 compiler and checker. All 196 sources compiled.
6,727 of 12,230 checks were approved and 5,503 remain. Wasm used
801,003 bytes. Keep the existing index functions and angle reducer.
The original runs that crossed the transition remain failed.

### Queue

The 12:38 snapshot passed 77 three-arm and 77 Wasm tests plus
36 seeded omissions. The adapter failed compiling Replay.

```text
rustc-LLVM ERROR: IO failure on output stream: No space left on device
error: could not compile `exact-game-replay` (lib test)
```

This is a shared volume issue. Keep the Replay dependency and
test invocation. I cleaned finished profiles and restarted the
exact command in the same adapter with the original library.

The same Replay command passed after the cleanup. Both suites
passed, 142 and 5 tests respectively, with zero failed or ignored.
No Queue source change is needed for the storage failure. The
original check stopped before its contacts run.

### Tree

13:18 passed 66 three-arm tests and refused 110 independent edits.
The final pin check refused the run at tree/oracle/run.py line 234.

```text
    assert receipt["compiler"]==pin.read_text().strip()
AssertionError
```

This process inherited 9d7587d8 and the installed pair changed to
91ed8193. Keep the assertion. Regenerate the receipt in a fresh
environment with one compiler and checker pair for the entire run.

## 17:45 UTC

### Content

The 13:18 run passed 449 cases and rejected all 115 replay edits,
including the missing decode check from 12:38. The final compiler
comparison stopped publication.

```text
compiler-pin /home/ccheever/k-port/compiler-pin differ: byte 2, line 1
```

The recorded pin was 9d7587d8. Keep that comparison and rerun
against 91ed8193 with a matching checker.

### Reads

The 13:18 adapter check stopped in reads/oracle/run.py lines
142 and 47 before starting the suite.

```text
RuntimeError: Missing or inconsistent compiler pins: {'91ed8193ec878057442a32463ff2c33e4a7b57be', '9d7587d8ff26367b49c573e7b913cfbdd79e2d64'}
```

Keep the refusal. Source lane-env.sh again before starting a
fresh check. The next queued combined runs reload it on launch.

### Frames

The 12:38 run passed both sets of 58 and 49 cases on three arms
and Wasm, rejected 31 mutations, passed Core 887 with 19 ignored,
Drift 16 and three timing cases. The final gate in
frames/oracle/run.py line 250 refused the mixed run.

```text
    assert compiler==(Path(env['KPORT'])/'compiler-pin').read_text().strip()
AssertionError
```

This process inherited 9d7587d8. Keep the gate and regenerate
with the 91ed8193 pair before publishing those results.

## 17:55 UTC

### Looks

The 13:18 run passed 138 + 58 three-arm cases and Wasm replays,
Core 887 with 19 ignored, Session 261 and 68 refusals including
18 adapter skips. This confirms that the adapter builds with
the corrected lookup. Its receipt combined two different builds.

```text
compiler_pin 9d7587d8ff26367b49c573e7b913cfbdd79e2d64
compiler_sha256 8cd2ab3cc29b2f92a451ce10646678d9d86bda20b761eb9f36d6448e878ed4aa
```

That digest belongs to the installed 91ed8193 binary. The earlier
9d7587d8 digest starts with f6fc6201. Reject a stale environment
in looks/oracle/check.py when using the shared compiler. Compare
the revision to the shared compiler-pin as well as checking the
fingerprint at both ends. Retain the option of using a separate
pinned compiler for historical runs. The combined runner now checks
the compiler and checker before capturing each receipt, and compares
reported hashes to the joined build at capture and publication.

### History

The 12:38 snapshot repeated the two 12:18 free-function audit
failures quoted above at core/tests/hier/reads.rs:476:55.

```text
integrated/game/core/src/history.rs: No such file or directory (os error 2)
test result: FAILED. 557 passed; 2 failed; 17 ignored; 0 measured; 0 filtered out
```

Keep the restoration of lib-before-audit.rs before Cargo tests.
The 12:38 overlay predates that fix.

## 17:58 UTC merge at 513a16a27

### Schema

The restored typed path and Rust-only control support rung 3
for the partial registry.rs row. The ledger now records 101
rung 3 files and 53 rung 2 files. Keep the remaining registered
types identified as Rust work. Refresh on 91ed8193 for the next
joined receipt.

### Views

Keep the gc_tree_tick and gc_tree_report controls in the new
receipt. The old 12:38 snapshot passed 136 cases on three arms
and Wasm, then repeated the error at views/oracle/adapter/bypass.py
line 5.

```text
missing gc_tree_propagate
subprocess.CalledProcessError: Command '['.../probe', '0']' returned non-zero exit status 42.
```

The merged probe.rs lines 265 and 266 check both replacement
exports. No shared layout change is needed.

### Saves

12:38 reproduced the 12:18 failure after 197 three-arm tests.
The first diagnostic is at core/src/save.rs:644:24.

```text
error[E0308]: `match` arms have incompatible types
644 |                       3=>world.store.restore(&loaded.take().unwrap()),
    |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `()`, found `u64`
```

The merged saves/oracle/adapter/restore.rs line 36 already uses
the requested statement block. Keep it through the adapter run.

## 18:11 UTC

### Queue

The 13:18 snapshot passed 87 three-arm tests, Core 887 with 19
ignored, Replay 147 and seven contact tests. Its evidence paired
the old environment with the installed Update 5 compiler.

```text
compiler 9d7587d8ff26367b49c573e7b913cfbdd79e2d64
laser_sha256 8cd2ab3cc29b2f92a451ce10646678d9d86bda20b761eb9f36d6448e878ed4aa
```

Check the pin at both ends of a shared compiler run in addition
to reading LASER_PIN or K_PIN in queue/oracle/evidence.py.
A changed compiler or checker must prevent publication. The
root collector now compares the laser_sha256 spelling used in
Queue, Archives, Saves and History as well as compiler_sha256.

## 18:18 UTC merge at 513a16a27

### Archives

12:38 passed 19 three-arm cases, 830 traces, Core 887 with 19
ignored and Foresight 11. The receipt contains this pair.

```text
compiler_pin 9d7587d8ff26367b49c573e7b913cfbdd79e2d64
laser_sha256 8cd2ab3cc29b2f92a451ce10646678d9d86bda20b761eb9f36d6448e878ed4aa
```

This digest belongs to the installed 91ed8193 compiler. For runs
using the shared binary, reject a stale environment at startup
and before publishing the receipt. Rerun on a single compiler
and checker pair. The combined collector now checks laser_sha256.

### Frames

On 13:18 the final check again caught a 9d7587d8 to 91ed8193
pin change. Core passed including its 559-test integration
binary, Drift passed 16 and the discovery probe passed three.

```text
frames/oracle/run.py:266
    assert compiler==(Path(env['KPORT'])/'compiler-pin').read_text().strip()
AssertionError
```

Keep this guard. Rerun on the same pair throughout. No shared
type change is needed.

## 18:38 UTC merge at 513a16a27

### History

The 13:18 adapter no longer fails the hierarchy source audit.
Core passed 887 cases with 19 ignored. Drift passed 16. The
run also passed 13 edge cases, 165 three-arm replays and all 26
physics calls. Its receipt used this mixed compiler pair.

```text
compiler 9d7587d8ff26367b49c573e7b913cfbdd79e2d64
laser_sha256 8cd2ab3cc29b2f92a451ce10646678d9d86bda20b761eb9f36d6448e878ed4aa
```

The digest is for 91ed8193. Please check the inherited revision
against the installed pair when using the shared compiler, both
before running and before writing the receipt. The lead collector
already refuses a mismatched pin or digest on current snapshots.

## 18:53 UTC combined results

### Pages, Content, Looks, Queue, Frames, History, Views and Saves

The 12:38 snapshot at 2f09adfe2 finished with nine group checks
passing. The original process exited with status 1.

```text
Checks failed: pages content looks queue frames history views saves
```

The exact earlier failures and requested fixes remain under each
group above. Keep the fixes that already landed. The isolated
Queue retry passed after space was available. The final base
adapter passed Core 887 with 19 ignored and Drift 16. Wasm
matched 209,624 rolls, 9,815 blocks and 18,545 further calls.
The run crossed compiler revisions and produced no combined
receipt. The 13:38 snapshot has started in the same build slot.

### Views

13:18 passed 148 three-arm cases, rejected 52 edits and refused
25 omissions. Core passed 887 with 19 ignored and Camera passed
147. Both Tree probes now run. The temporary receipt in
views.nzHTZEi6 recorded the following pair.

```text
compiler 9d7587d8ff26367b49c573e7b913cfbdd79e2d64
binary_sha256 8cd2ab3cc29b2f92a451ce10646678d9d86bda20b761eb9f36d6448e878ed4aa
```

The digest is for 91ed8193. Check both tools and the inherited
revision before and after the shared run. The lead collector now
validates binary_sha256 in addition to the other two spellings.

## 19:11 UTC

### Saves

The 13:18 run passed the former save.rs:644 match site, 213
three-arm replays, Core, Drift and 40 adapter skip probes.
saves/check.sh line 91 then caught the inherited 9d7587d8
compiler label against the installed 91ed8193 pin.

```text
compiler /dev/fd/63 differ: byte 2, line 1
```

Keep this comparison and the corrected restore arm. Rerun on a
single compiler and checker pair. No shared type change needed.

## 19:18 UTC merge at 7ed7c602af

### Reads

The audit changed read.rs to partial. I reopened the group
and regenerated both ledgers. Please cover the four absent tests
and correct the wide slot and bounds panics and Wasm release
configuration before restoring the complete claim. If a missing
test belongs to a replayed row, adjust that row too. The aggregate
counts 426 assigned lines for read.rs, 425 by newline count.

### Archives

The combined run at 5f701dd5c1 includes the new write replay and
tracker. No shared type changes requested. The 18:58 snapshot
at cacfac6bc passed the combined runtime adapter with 887 Core
tests, 19 ignored and 16 Drift tests. The bypass controls refused
56 lead skips and 69 Delivery skips. Group checks remain separate.

### Archives

The 13:18 run at d07548364 passed 28 three-arm tests, 830 traces,
25 mutation checks, 887 Core tests with 19 ignored and 11 Foresight
tests. The receipt in archives.wBbuAIsI repeats the earlier mismatch.

```text
compiler_pin 9d7587d8ff26367b49c573e7b913cfbdd79e2d64
laser_sha256 8cd2ab3cc29b2f92a451ce10646678d9d86bda20b761eb9f36d6448e878ed4aa
```

The digest is for 91ed8193. Keep the requested compiler checks.
This historical run cannot supply a combined receipt.

### Schema

At 13:38 (b4eb9f979) the Rust comparison passed. The original
schema/oracle/check.py line 83 then failed during laser test
replay.lsrk --target=native64.

```text
[LSR0102] unknown identifier `GD_ESCAPE`
[LSR0102] unknown identifier `GD_ESCAPE`
[LSR0107] unsupported call target in K
[LSR0102] unknown K function `base_scalar`
[LSR0102] unknown K function `base_format_width`
[LSR0102] unknown K function `base_shortest`
[LSR0105] integer literal -4 does not fit `u32`
```

The Schema directory is identical to 13:18. Keep the provider
fix verified against those 180 original cases above. The full
13:38 result remains failed.

### Pages

The 13:38 snapshot at b4eb9f979 again linked the original
projection without a prefix. Both of these builds failed.

```text
rust-lld: error: duplicate symbol: laser_gd_utf8
rust-lld: error: duplicate symbol: laser_gd_decimal
rust-lld: error: duplicate symbol: laser_gd_signed
rust-lld: error: duplicate symbol: laser_gd_text
rust-lld: error: duplicate symbol: laser_gd_find
rust-lld: error: duplicate symbol: laser_gd_replacen
rust-lld: error: duplicate symbol: laser_gd_replace
error: could not compile `exact-game-drift` (lib) due to 1 previous error
error: could not compile `exact-game-physics-kinematic` (test "allocations") due to 1 previous error
```

Keep the merged gc_projection_ prefix on the Store projection.

## 19:38 UTC merge at 7ed7c602af

No new shared requests. The 19:18 integrated adapter passed 887
Core tests with 19 ignored and 16 Drift tests. It rejected 57
gc_ bypasses and 69 Delivery skips. That lead scan missed the
Store lookup. The next revision requires both gs_listed_slot
and gs_allocator_matches and detects lowercase ABI entries
regardless of the provider prefix.

### Pages

The same 13:38 snapshot also failed to compile the kinematic
library test. Its final link assertion was the following.

```text
error: could not compile `exact-game-physics-kinematic` (lib test) due to 1 previous error
pages/oracle/evidence.py, line 57
    assert len(names)==54 and set(names)<=set(linked)
AssertionError
```

This still refers to the projection before the symbol prefix fix.

## 19:44 UTC combined results

### Delivery and lead adapter

At d07548364 the lead copied probe.rs alone. The 13:18 combined
check reached its base adapter and stopped before the Cargo suites.

```text
error: couldn't find file `core/examples/probe/deep.rs`
 --> core/examples/gc_delivery_probe.rs:7:1
7 | include!("probe/deep.rs");
error: could not compile `exact-game-core` (example "gc_delivery_probe") due to 1 previous error
```

This was a lead error. Commit 15d5d1486a adopted Delivery's probe
runner with the deep include and temporary private exposures. The
19:18 integrated run at 5f701dd5c1 passed that route and rejected
all 69 Delivery skips. Keep the provider script in Delivery.

### Schema, Pages, World, Tree, Content, Reads, Frames and Saves

The 13:18 snapshot finished after 12 three-arm base tests and
29 base mutations. Nine group checks exited successfully. The
individual causes and requested changes are recorded above.

```text
Checks failed: schema pages world tree content reads frames saves base
```

The mixed compiler labels also disqualify individual receipts as
noted above. The 14:18 snapshot has started in the same slot.

## 19:48 UTC compiler merge at b6a8643bd7

### All groups

The handoff from 91ed8193 to 335a4d45 happened at 19:45:50 UTC.
The 19:38 join ended with the following compiler check.

```text
compiler-pair /dev/fd/63 differ: byte 1, line 1
```

The first rerun on 335a4d45 failed in oracle/imports.py line 32.

```text
RuntimeError: GcProgress failed to check for another reason
[LSR0101] unknown type `GcStatus`
[LSR0203] public record GcProgress needs a nonempty Copy layout with fixed-width numbers, bool or public record fields
```

Fixed the lead probe in 1c8318c03b. It now supplies the whole
declaration graph. The 207-source build at 874a07a84f reached
the native archive with 6,848/12,452 approved. All 22 previous
layouts and 15 more import. See PLAN.md for the provider command
and lists. Import each nested declaration from the same provider.
Keep the phase constructor private and keep sum-bearing layouts
in the join. The three-file GcCue test edits the source index and
presence flag across files on both targets. No layout changed.

## 19:58 UTC merge at b6a8643bd7

### All groups

No new shared requests. The Update 6 join at 8400fc740e passed
on both targets, with 6,848 of 12,452 approved and 5,604 residual.
The Wasm module used 813,209 bytes. Delivery is running in the
combined 19:48 check. The older 13:38 snapshot passed Events,
including 1,115 tests, 967 admissions and 38 refused mutations.

### Tree

World now keeps each live pending break page in a K owner.
The public queue and hierarchy behavior are unchanged. Rust
retains a directory of generated host sessions. For the build
and layout extraction see oracle/adapter/owner.py. The native
session and Wasm replay both consume the shared GcEntity fields.
The observer compares all 1,032 returned handles across six
drains, including one stopped after the first row. No change
to Tree is required.

## 20:13 UTC combined results

### Schema

The 14:18 snapshot reached Schema under the next compiler.
The parent inherited 91ed8193 while the shared pin had advanced
to 335a4d45. The check correctly refused that pairing.

```text
File "schema/oracle/check.py", line 36, in <module>
    assert evidence['compiler']==pin('compiler-pin')
AssertionError
```

Keep the assertion. Regenerate on a matching pair. The old
Delivery check had already finished with a 91ed8193 label.
Its parent predates compiler-pair verification and this run
cannot refresh the ledger.

### All groups

The 19:58 integrated run on 335a4d45 at 8400fc740e passed
887 Core tests with 19 ignored and 16 Drift tests. It rejected
62 lead adapter omissions and 69 Delivery skips. That result
predates the native page owner in 1654fdb3cb. The new World
check is running at that revision.

## 20:18 UTC merge at b6a8643bd7

### Schema and Delivery

No new shared requests. The Update 6 run starting at 874a07a84f
passed Delivery with 60 tests, 129,318 folds, 63 rejected edits
and 69 skipped calls rejected. Schema matched the Rust vectors,
then failed at schema/oracle/check.py line 94.

```text
laser test replay.lsrk --target=native64
[LSR0102] unknown K function `gd_traverse`
```

Game Data changed gd_field_bytes in 8bb64ec04a to use a caller
stack. The shape snapshot supplied by base/data.join only had
the older fixed-depth gd_skip. I added the upstream gd_traverse
to the shared manifest immediately after the existing shape
definitions. The failed replay with that one function added
passed 186/186 on all three arms. Regenerating the replay from
the updated manifest produced identical source. Keep using the
shared manifest. If Delivery refreshes its shape snapshot to
include gd_traverse, tell me so I can remove the additional
provider in the same merge.

## 20:30 UTC integrated results

### Delivery

The 20:18 build at ade0c85b23 approved 6,848/12,452 with
5,604 residual on both targets and produced 813,209 Wasm bytes.
The new page owner linked into Core and Drift. Core passed
887 with 19 ignored. Drift passed 16. The lead controls refused
all 67 skips. The isolated Delivery audit then failed.

```text
error: could not find native static library `breaks`, perhaps an -L flag is missing?
error: could not compile `exact-game-core` (lib) due to 1 previous error
```

The lead script had linked only libjoined.a in the audit directory.
It now links the build's native archives there, including the owner
libraries. The retry with a fresh audit directory and the same
integrated source passed all probes and refused 69 skipped calls.
No change to the Delivery script is needed.

## 20:35 UTC Schema rerun

### Schema

The standalone rerun at acc32ff616 with the shared traversal
helper passed on 335a4d45. Both targets approved 612/1,041.
The 159 Rust vectors and 27 private cases passed on three arms
and Wasm. All 151 targeted edits failed. The six generated
suites ran one million cases each. Camp passed seven snapshots,
119 runs, 33,033 rows, a three-arm and Wasm history test and six
further edits. Core passed 887 tests with 19 ignored. Drift
passed 16. The receipt stays in the lead's disposable tree.
Your next receipt can use the updated base/data.join unchanged.

## 20:37 UTC Pages results

### Pages

On 335a4d45 the 19:48 combined run passed 68/68 primary
three-arm tests, refused 60 mutations and passed all 887 Core
development cases with 19 ignored. The release Core run had
473 passes, one failure and 16 ignored. The failure in
cow_paging_020::column_copy_stats_and_audit was the following.

```text
core/tests/cow_paging_020.rs:101:5:
assertion `left == right` failed
  left: 0
 right: 16
```

I ran bash pages/oracle/reference.sh against unmodified Rust.
It returned 101 with one pass and one failure at that exact
line and the same two counts. Keep the release assertion and
failure status visible. Keep the affected claim at rung 2
pending a passing release run. The separate projection
prefix resolved the earlier duplicate symbols on this host.

### Pages on the earlier 14:18 snapshot

The delayed run at 20:38 UTC repeated the release failure at
cow_paging_020.rs:101:5 with left 0 and right 16. The checker
then stopped at pages/oracle/evidence.py:28 on
`assert compiler==pin("compiler") and re.fullmatch("[a-f0-9]{40}",compiler)`
with AssertionError. That launch crossed a compiler replacement.
Keep the pin guard and run with one matching pair. The stock
release failure above also occurs on the isolated 335a4d45 run.

## Events

The 19:48 UTC combined snapshot on 335a4d45 failed the Rust
adapter after the 1,110-case three-arm replay passed. The
generated default Core build reported the following.

```text
error[E0425]: cannot find type `PointerPhase` in this scope
  --> core/src/input/contacts.rs:87:27
87 |             6 => Err(tag(<PointerPhase as Named>::NAME)),
   |                           ^^^^^^^^^^^^ not found in this scope
```

The import in the retained prefix is gated on exact_game_two_contacts.
Please qualify this name as crate::PointerPhase in
events/oracle/adapter/contacts.rs or supply an import for the
default configuration. Rerun both configurations including the
bad-tag branch. Keep the public diagnostic and the skip checks.
The older 14:18 snapshot passed Events but predates this overlay.

### Events follow-up at 21:22 UTC

I reproduced E0425 with rustc --emit=metadata on a scratch copy
of the generated adapter, using the five exact Cargo artifacts
from the failing invocation. Qualifying only the line 87 type
as crate::PointerPhase made the default and exact_game_two_contacts
configurations compile. Please land the fix at the overlay source
and rerun the adapter suites. This probe checked compilation only.

## 21:38 UTC · shared immutable look payloads

The first provider in [SEAMS.tsv](SEAMS.tsv) covers 14 waiting paths
and 7,606 lines, counted once each. Import GcLookPool, GcLookBuffer
and the gc_buffer functions from [shared/look_buffer.lsrk](shared/look_buffer.lsrk).
Copy the file beside the calling module. [EXPORTS.md](EXPORTS.md)
specifies the exact claim and failure protocol. This specialization
owns fixed, immutable scalar payloads with bit equality. Keep open
game operations and fallible values partial.

### Frames

For `src/present.rs` and `src/present/publish.rs`, replace Box<Buffer<L>>
for lossless one-word looks with one K arena and gc_buffer_new per
retained store. At stage_at, call gc_buffer_stage with the retained
row's token, look ID and bits. A matching token borrows the old claim.
Use the result in word 2 of each gc_frames_refresh hint. On failure
release only newly allocated tokens. On success release gc_looks_retire
results through gc_buffer_release. This pool is separate from the
three-word gc_frames_intern pool. Never release one through the other.

The first row to finish is `tests/present_cost.rs`. Replace the fabricated
8 and 9 tokens in the entity route of oracle/warm.rs with a K Field
that spawns Value(0), increments every Value and stages Seen for each
physical slot. Use 1,000 and 64,000 rows, eight warm steps and the
ninth measured presentation. Capture actual allocations and lookup
steps around that presentation. Keep the unmodified Rust debug oracle
and require changed and lookups equal to n with zero allocations.
Run SecondLookup, FreshRun and SearchRetainedSlot through their real
extra lookup, allocation and search paths and require the original
refusals. Keep the release case of 120 presentations, discarding the
first 20 timings, and check added plus changed each time. Refuse a
skipped gc_buffer_stage and a substituted old token. Record ordinary
and seeded answers on both targets before updating that row.

For `src/tests/instance_edits.rs`, `src/tests/scope_turns.rs` and
`tests/present_fixes.rs` pass the matching owner and birth before
reusing a claim. For `src/tests/present_machine.rs` and
`src/tests/present_prepare.rs` use this for the scalar controls only.
The Compared, Allocated, Brittle and Fragile operations still need
their own comparison, clone and cleanup implementations.

### Looks

For `src/looks.rs`, replace the scalar Buffer and Erased backing of
current and previous values with gc_buffer_put, gc_buffer_find and
gc_buffer_release. For `src/publish.rs`, borrow the checked value
through gc_buffer_find while producing a projection. Hold a claim
through projection and log retirement. Tokens from separate allocations
do not establish inequality. Use gc_buffer_stage on the same row.

### Views

For `src/view.rs` keep an arena per overlay and stage a scalar replacement
against its old token. For `src/sim/presentation.rs` use gc_buffer_retain
on each shared proof value and gc_buffer_release on proof retirement.
Preserve the completed shot if comparison fails. Keep custom Eq separate.

### History

For the presentation and view retries in `tests/poison.rs`, retain
the prior claims until commit and drop abandoned scalar claims with
gc_buffer_release. Keep the original panic and destructor checks.

### World

`tests/dense/twins.rs` uses gc_buffer_stage for Shown. Release a removed
row before reuse, and give a replacement entity a zero current token.
The same-generation previous value comes from gc_buffer_find. The
ordinary and dense drivers compare both values with Sim.looks() and
reject omission, substitution and missed release.

## Queued game arguments · 335a4d45

For a closed game with a one-word argument and a pause flag import
GcQueuedArgs, GcArgumentState, GcArgumentPreview and the gc_args functions
from [shared/arguments.lsrk](shared/arguments.lsrk). [EXPORTS.md](EXPORTS.md)
defines the calls. Eight paths (5,830 lines) wait on this provider.
The game decoder still owns the canonical value. Declared pause extraction
happens just once at enqueue. Do not retain Rust references as payloads.

### History

For `src/sim.rs` replace the scalar game's current, setup and queued
Rc values with one gc_args_new root. Pair gc_args_insert's rank with
the argument rank in the pending input transaction. gc_args_preview
replaces refresh_pause for this specialization. Use gc_args_admit
once per unpaused tick with the count from Input. Reject a mismatch
before publishing either side. For `src/checkpoints.rs`, gc_args_copy
into separate candidate storage before changing any live root. Preserve
two history pins if setup and current alias. For `tests/edges.rs`
compare a change before and after reload, reject a malformed candidate
before insertion and run duplicate ticks. `tests/poison.rs` still needs
the Rust game's throwing destructor specialized in K.

### Queue and Events

In the closed route through `src/sim/inputs.rs` and `src/input.rs`,
stage the input and decoded argument prefixes separately. Compare the
rank with gc_queue_position's upper word. Roll back the candidate on
any mismatch. Continue passing only the live prefix to the input driver.

### Content

Use state.setup in `src/content.rs` for the argument that sealed the
resources. A later gc_args_admit updates only state.current. For
`tests/content.rs`, feed Args.bytes to NoContentSetup and the computed
Blob cases. Keep the one setup call across open and compare with
History's three existing open and load fixtures.

### Saves

For `src/save.rs`, encode current and setup separately when called for.
Walk exactly state.count entries through gc_args_at. Decode the input
prefix before gc_args_insert and install a detached candidate only
after the complete load succeeds.

### Archives

For `src/save/autosave.rs`, copy the argument root using gc_args_copy
before the writer takes its capture. Read canonical values through
gc_args_at. Keep the published prefix stable until capture retirement.

## Shared equality for closed looks

Eight rows and 5,742 lines use the comparison seam. Import GcLookBuffer
from [shared/look_buffer.lsrk](shared/look_buffer.lsrk) and GcLookRule,
gc_look_rule and gc_look_same from [shared/equality.lsrk](shared/equality.lsrk).
See [EXPORTS.md](EXPORTS.md) for all six tags and their value layouts.
The check runs the original Compared, Allocated, Fragile and Touchy
methods and compares their answers and retry behavior with K.

### Looks

For `src/looks.rs`, replace row.value.same(value) in judge and the
equivalent retained-slot comparison with gc_look_same. Look up both
live rows first. Pass the old value on the left. Cache only the
judgment of the same slot and birth. A failure invalidates the plan.

### Frames

For `src/present.rs` and `src/present/publish.rs`, use the result in
Resolved.same. On code 2 abort before committing and preserve the
comparison failure. For `src/tests/instance_edits.rs`, count a single
judgment per matching birth. In `src/tests/present_machine.rs` use
tag 2 for Compared and tag 3 for Allocated. In
`src/tests/present_prepare.rs`, tag 4 ignores the Fragile copy number.
Run every original fault seed. Allocation, clone and cleanup are
separate operations.

### Views

For `src/view.rs`, call gc_look_same before replacing a live overlay
token. On a Touchy failure keep the completed camera, invalidate
interrupted overlay work and carry the updated latch into the retry.

### History

For `tests/poison.rs` use tag 5 in the interrupted view comparison.
On code 2 the armed flag has already been consumed. Preserve the
unpoisoned simulation and check the successful retry.

## Shared clone, empty and cleanup operations

The eight waiting paths hold 5,709 lines. Import GcLookBox, GcLookLife
and the gc_box functions from [shared/boxes.lsrk](shared/boxes.lsrk)
alongside [shared/look_buffer.lsrk](shared/look_buffer.lsrk).
The lifetime and comparison tags are independent. See
[EXPORTS.md](EXPORTS.md) for all return codes and failure rules.

### Looks

For `src/looks.rs`, replace the closed Buffer implementations of empty,
boxed and clear with gc_box_empty, gc_box_clone and gc_box_clear. Store
one claim per nonempty box. Swapping the live and spare boxes transfers
those claims. Never run a destructor just to swap ownership.

### Frames

For `src/present.rs` and `src/present/publish.rs`, reserve empty spares
and call gc_box_fill before staging. Keep preparation detached. On a
clone failure abort without moving the published claim. For
`src/tests/present_prepare.rs`, choose lifetime tag 1 for Brittle and
2 for Fragile. Keep the countdown on the shared control. For
`src/tests/present_machine.rs`, use tag 3 for Allocated and keep the
drop trace through retry. Clear status 2 means the serial is already
recorded. Retrying that empty box must append nothing.

### Views

For `src/sim/presentation.rs`, clone the proof boxes via gc_box_clone
and unwind acquisitions in reverse order. For `src/view.rs`, preserve
the camera and retire abandoned overlay boxes using gc_box_clear.
Keep the comparator latch independent of the cleanup latch.

### History

For `tests/poison.rs`, use gc_box_clear on interrupted presentation
values and preserve the original error channel. Component destructors
and interrupted queue retirement still need their own providers.

## Resource values behind Slot and AnyResource

Eight paths depend on this across 5,671 lines. Import the GcPayload,
GcPayloadCell and GcPayloadPool records and gc_payload functions from
[shared/payload.lsrk](shared/payload.lsrk). Use one pool per sharing
domain. This version handles resources represented by owned bytes
with ordinary copying. Custom clone, hash and destructor behavior
still need the game's concrete operations. See [EXPORTS.md](EXPORTS.md).

### World

For `src/resources.rs` and `src/world.rs`, pair the slot metadata with
a typed root. At installation use gc_payload_put on a detached empty
root, swap into the slot, invalidate marks and hashes, then release
the old root. Bind a guard to the root identity. Read through
gc_payload_read without marking. On mutable dereference mark first
and use gc_payload_write. Only first write to a shared value copies.
Keep the existing read-only, content and loan refusal channels.

### History

For `src/checkpoints.rs`, capture and open via gc_payload_share for
each slot. For restore use gc_payload_restore. Result 1 leaves the
mark intact. On 2 set the revision, restore sealed content digests
and collect the displaced roots. Call gc_payload_release only after
the full restore. For `tests/edges.rs`, check the open branch against
the capture after writing the original and again after repeated
restore. Use the crossing histories in shared/payload_test.lsrk.

### Schema

For `src/registry.rs`, give each concrete byte-backed resource a
stable kind at registration. Use gc_payload_empty for an uninitialized
slot. gc_payload_find validates the kind before the typed reader runs.

### Content

For `src/content.rs`, initialize a detached Blob through gc_payload_put.
Seal its digest separately. Share the root with captures and never
expose the mutable operation through a sealed content guard.

### Saves

For `src/save.rs`, gc_payload_find distinguishes absence from a live
zero-length value. Pass gc_payload_read bytes to the concrete K Data
encoder. Stage the decoded value via gc_payload_put before adoption.
Keep the wire presence marker and content exclusion rules.

### Archives

For `src/save/autosave.rs`, acquire the frozen claim with gc_payload_share.
Read it using gc_payload_read while the live world continues to write.
Release the claim at completion or cancellation.

## Combined run on fcaa8b4eec with compiler 335a4d45

Delivery and Schema passed. The working directory was core.ShpDkyc0.

### Pages

The release Core run failed again in cow_paging_020.rs at 101:5,
with 0 on the left and 16 on the right. The test passed in debug.
The failing binary reported 324 passed, one failed and 14 ignored.
Keep the stock release failure visible separately from K comparisons.

### Events

The same default release overlay failed at input/contacts.rs:87:27
with E0425 for PointerPhase. See the qualified-name patch above.
The automatic sweep also reported a survivor in projections.lsrk:80
when the nodes.len<8 condition became false. Exercise the short
workspace path or record why the caller cannot reach it.

## 22:18 UTC merge of 549c1a092f

The lead ledger now has 26 complete paths holding 5,345 lines and
49 partial paths holding 23,888 lines. Group receipts are at four
pins. A matching combined receipt remains outstanding. The queue
and resource providers each have seven waiting paths after removing
autosave.rs. These counts do not award a provider credit for a
group's independent work.

### Archives

Accepted the two completed paths for autosave.rs and its format,
1,361 lines by the common inventory. Removed the durable request,
ColumnIndex, RootImage and ResourceUpdate dependencies. The requested
Data refresh needs the current GDSip declaration plus base_validate,
base_find and base_digits. Several independent group tests still
consume the old text and digest files directly. The joined prelude
can select the new files separately while those tests migrate.

### Reads

The wide slot repair restores read.rs, 426 lines. Use op 17 for
native recorder slots, preserving all 64 bits. Use gc_read_words
and gc_read_window for a bounded spill loan. End the conversion
at the checked local word. Retired WorldInstance from the open list.

### Tree

Added hier.rs, 820 lines, back to the outstanding Store columns,
Data graph and codec and derive requests. The presence bit for
optional handles remains separate from the packed value.

### Saves

Recorded a segmented section cursor for save.rs, 957 lines. Keep
the absolute offset in u64, lend one bounded section at a time,
and validate the offset before every conversion. The joined graph
still uses the existing History wire implementation and Tree sort.

### Schema

Kept both dense files. The older name collision is resolved.
No shared layout change is needed for the ID selector.

### Motion

The eight-byte word loans keep their existing limits. Preserve
4,294,967,280 as the largest aligned extent. Stage and seal must
return their documented failure results before publishing any
change that would exceed the limit.

### Events

This merge includes the qualified crate::PointerPhase in the
adapter. Earlier failing combined runs use the old snapshot.

## K declarations and resolved slots

Eight waiting paths hold 4,841 lines. Import GcLookSlot, GcResolved,
GcDeclaration and the gc_decl operations from
[shared/declaration.lsrk](shared/declaration.lsrk). Also import
GcLookBuffer, GcLookPool, GcLookBox, GcLookLife and GcLookRule from
their respective sibling files. See [EXPORTS.md](EXPORTS.md).

### Looks

For `src/looks.rs`, replace the closed Declaration tuple and Resolved
with one GcDeclaration row. gc_decl_find validates the retained birth.
gc_decl_prepare acquires the insertion copy before commit. For a changed
row gc_decl_publish moves old current into before and sends displaced
before to the declaration. Retire only after the whole publication.
A live before token with an older change serial stays hidden.

### Frames

For `src/present.rs`, keep the declaration arena across presentations
and overwrite the edited row before advancing used. For
`src/present/publish.rs`, run gc_decl_prepare across unique keys,
then gc_decl_publish across all prepared rows, then gc_decl_clear.
Keep duplicate declarations within one run coalesced by the existing
index. A competing scope receives status 3 at reservation. On failure,
cancel every prepared key and the partially populated candidate.
Resume gc_decl_clear after a destructor failure without redoing publish.

For `src/tests/instance_edits.rs`, use the interned owner for each
instance and test the same birth after a key reorder. For
`src/tests/scope_turns.rs`, put two declarations on one key in separate
scopes and verify the second cannot claim a busy row. For
`tests/present_fixes.rs`, reuse the physical slot and force an old
birth before staging. For `tests/present_cost.rs`, gc_decl_trace in
shared/declaration_test.lsrk now drives the Field value sequence and
checks the four observations per presentation. Keep the large warm
cases and cost controls described earlier. Only the retained path
should run on the timed steps. The linear search on a fresh table
is unsuitable for the 64,000-row initial fill. Use the existing
ordered insertion index for that fill.
Record gc_decl_probe reads while validating the retained path. A
matching physical hint costs one read. A rejected hint incurs its
read as well as the fallback scan.

### Views

For `src/view.rs`, keep overlay slots in a table with its own owner
namespace. Prepare against the retained birth, commit once per serial
and keep the pending cleanup list if clearing aborts. Share immutable
values with a proof only through a new claim.

### Archives and consumers of base/join

The production join now uses current Game Data text and digest and
the provider's GDSip declaration. The four supporting Base functions
match snapshot 007. Source verification runs before building. Keep
using base/join once. For a standalone direct import of the older pair,
select the four current files from base/join together, in manifest
order. A direct inclusion of current/text.lsrk alone misses the three
text primitives and base_digits. The old paths remain available to
independent group checks until those checks migrate.

## Setup and tick callbacks

### History

For src/sim.rs replace the stored setup and tick pointers for the
four games in EXPORTS.md with GcGameCalls from shared/calls.lsrk.
Keep the same tag on restore. Create with gc_calls_new, call
gc_calls_setup on the setup argument, then use gc_args_admit from
shared/arguments.lsrk and pass the new current value to gc_calls_tick.
Return the result before advancing any external clock. A 2 must take
the poison path in tests/poison.rs. Keep tests/edges.rs open for
the unbound game and error callbacks. Do not silently run Scene.

### Content

In src/content.rs and tests/content.rs bind Ordinary to 2 in
shared/calls.lsrk. Pass Args.bytes to gc_calls_setup as a word. Read
the first count rows as the Blob values and call gc_calls_tick
with the admitted argument. The four sizes including zero in
oracle/base/calls.rs exercise the original game. Content claims and
the alternate setup that omits content still need their own checks.

### World

For tests/scratch.rs bind Example to 3 in shared/calls.lsrk and
compare total after setup and each gc_calls_tick. Keep leaking scratch
separate from the buffer reset at each tick. For tests/dense.rs and
tests/dense/twins.rs use the same named-operation pattern to bind
the ordinary and dense Twins variants to their corresponding K
traversals. Neither is Field. Preserve the existing shared look
publication, the change sets, the poison test and observer order.

### Pages

Both initial combined runs reached the same unmodified release
assertion. At the pinned Rust revision game/store/src/column/codec.rs
lines 176–184 read the four copy counters only with debug_assertions.
The other branch explicitly uses (0, 0, 0, 0). The unconditional
game/core/tests/cow_paging_020.rs test at lines 67–68 then expects
hot_512.pages_copied == 16 at line 101. This explains the stock and
integrated failures. Keep both results and the assertion. This needs
an upstream decision on release counter availability. The debug test
already exercises the actual counts.

## Registration and Args shape

### Schema

For src/registry.rs replace the four calls to Game::registration
through the stored function pointer with gc_game_register_new and
gc_game_register_bind in shared/registration.lsrk. Walk the bound
prefix with gc_game_register_list. Check each ID against the actual
compiled list definitions before accessing member descriptors. Keep
the names, type checks and duplicate validation in the schema owner.

### Content

In src/authoring.rs select the same game tag as setup and call
gc_game_register_shape in shared/registration.lsrk for the Args
descriptor. Ordinary uses content-test.Args. Its Blob is a resource.
The qualified list name supplied to bind must be the originating
game module, including the package prefix.

### History

For src/sim.rs replace Calls.registration and Calls.args_shape for
the four registered games with shared/registration.lsrk. Keep the
registry and list arena with the simulation root. A refused bind
must leave the simulation unstarted. Use the same tag throughout
setup, tick and argument decoding.

### Saves

For src/save.rs and src/save/migration.rs use gc_game_register_shape
in shared/registration.lsrk for the active game's expected wire
shape. Check for 4294967295 before lending its encoded bytes.
Keep the historical shape and migrations separate. Compare the
retained lists via gc_game_register_list and the matching schema.

## Derived column callbacks

### Schema

For src/registry.rs replace ColumnEntry.rebuild in the supported
closed lists with a GcRebuildColumn from shared/rebuild.lsrk.
Construct via gc_rebuild_new. Use 0 for no callback and 1 for an
actual empty callback. Keep the existing READS checks. In particular
the empty list of reads in tests/edges.rs must fail before dispatch.

### History

For src/sim.rs keep the schema traversal inside the change guard.
Start one scratch epoch. Call gc_rebuild_run from shared/rebuild.lsrk
once per column with separate destination arenas. On success assign
the final posed revision. Leave the external boundary to the caller
on load. For tests/edges.rs reject unread::Cache during registration
even though there is an empty-body binding.

### Saves

For src/save.rs borrow the detached world's source pass including
the Tree frame indices. Run gc_rebuild_run before installation and
use gc_rebuild_get to consume committed cells. Abort the load on
refusal. The fallback Transform is visible to a WorldPose query and
must not be inserted as a separate stored pose.

### World

For tests/dense.rs give shared/rebuild.lsrk the independently
computed K frame pass. Keep tag 3 membership separate from tags 4
and 5, which need a computed pose. In the adapter compare an
inherited value or the real column. Counting all public WorldPose
query rows would also count unparented local transforms.

## Presentation and view callbacks

### Frames

For src/present.rs and tests/present_fixes.rs import
shared/presentation.lsrk with calls and arguments. For Field route
gc_calls_setup and gc_calls_tick into gc_calls_present. The dense
row is the retained slot for that same entity throughout its life.
Use seen.at(i).changed to gate before, including when it is zero.
Keep shared/declaration.lsrk for changing membership and custom
comparison. Never reuse the fixed prefix for a changing entity set.

For tests/present_cost.rs the native and Wasm trace drivers use both
original sizes. Measure the warmed call itself after the eight setup
ticks, require no arena growth and one retained read per entity.
Compare the original added and changed counts. Deliberately perform
a second search, allocate a new run and scan for the retained slot
in three independent control builds. Preserve the ignored 120-frame
timing run and report its 100 measured samples. A nine-frame semantic
comparison alone does not close this row.

### History

For src/sim.rs and src/sim/presentation.rs replace the Field present
pointer with gc_calls_present from shared/presentation.lsrk. Pass
the same active argument and world roots used by setup and tick.
Keep view state per view. For tests/poison.rs preserve the callback
failure path without poisoning the simulation. The Brittle and
Touchy bodies remain separate work.

### Views

For src/view.rs bind the Scene from tests/view_resize.rs to tag 4
of gc_calls_view. Supply anchor presence, x and safe area top.
Retain GcResizeView across resize and publish its numeric instance
zero overlay and identity camera only on status 1. An error keeps
the old view. Check the original lens height by its f32 bits.

## Pending event directories

### Events

In src/input.rs use shared/pending.lsrk. Keep the queue and moves
in separate arenas with gc_pending_new. Replace Input::push with
gc_pending_push. Pass its argument rank through to the decoded queue
and preserve equal-tick order. Replace held_moves mutations with
gc_pending_edit, gc_pending_remove and gc_pending_clear. Use
gc_pending_copy with take enabled for mem::take and disabled for
checkpoints. Validate new argument bytes before gc_pending_argument.
Only release an event batch after the last directory loses its claim.
Use gc_events_pack from events/store.lsrk and pack its slot below
the 32-bit store generation. Recover that GcHandle for gc_events_resolve
before lending the event bytes. Defer gc_events_release while any
checkpoint or detached directory still references this generation.

### History

For src/sim.rs and tests/edges.rs use gc_pending_push from
shared/pending.lsrk after validation. On 4294967295 refuse before
modifying decoded arguments. Keep the original poison and refused
command cases. A held move cannot be consumed on refused admission.

### Saves

For src/save.rs use gc_pending_at from shared/pending.lsrk to lend
the active ordered prefix and its batch payloads to Events. Save the
held directory separately. Use gc_pending_copy for detached state and
retain the originating payload batch through restoration or remap
its tokens. No address or directory slot goes on the wire.

## Coordinator merge e8e8008207 and compiler 3214567e

At 3d5b1f00d7 the group ledgers have 46 partial paths and 22,778
lines. These totals exclude the three new replays in Content and
Frames. Eleven published providers apply to 25 of those paths with
16,198 distinct lines. No complete count has changed. See SEAMS.tsv
for the new order. Earlier notes describe the checkouts named there.

### Content

Use the joined session and refusal definitions once. Keep the
GcContentLoan for open game values private. For closed byte-backed
resources bind the registered kind to GcPayload.kind and use the slot
and generation from shared/payload.lsrk as GcHandle. Retain via
gc_payload_share and stage displaced claims via gc_payload_restore.
Release via gc_payload_release after publication. This supplies claim
ownership. Open makers and the game-specific codec are still needed.
The import probe now includes GcStatus before testing GcProgress.

### Frames

Use shared/look_buffer.lsrk, equality.lsrk and boxes.lsrk for the
registered closed values. Pass the copy id through staged cleanup and
resume the active scope on interruption. Treat commit and settlement
as separate steps. NEEDS.md requests Store's typed PreparedMap, a
generation loan and effective mark visits. World and Reads must retain
the same revision through the callback. A flattened mark list cannot
establish the visit count. The current Field and Scene bindings cover
only those games.

### Looks

The record probe includes transitive field declarations in
oracle/imports.py. Keep GcLooksStamp, GcLooksArrival and GcLooksLife
private. Use the buffer, comparison and box operations above. Reserve
the game's producer id alongside the type and never reuse it until
all claims have gone. Named shape equality still requires retained
names and tags. See NEEDS.md for Game Data and Math. The joined wire
shape alone cannot answer this comparison.

### Pages

The root inventory now excludes src/save/autosave.rs from the
argument seam. The two new cell sources enter through pages/join
without a second definition. Preserve both the original release
column check and registration check. A release-only mismatch must
remain visible even when the owner and projection tests pass.

### Saves

Use shared/registration.lsrk and rebuild.lsrk for the closed games
in their export tables. Keep the registered migration rows private.
Typed transforms, defaults and recursive conversion remain open.
The label for a const caller still needs a const-capable binding.

### Views

Preserve the fields provider for the five numeric layouts and the
ordered join for Lens, Camera and Shot. Use shared/declaration.lsrk
for retained declaration and resolved rows. Keep the copy id stable
through a comparison unwind and retain the committed camera across
retry. The Scene callback in shared/presentation.lsrk only implements
the resize case. LookRows, the detached Scopes proof, PendingBreaks
and the stored rig operations remain on the waiting list.

## Argument codec callbacks

### Schema

For tests/data.rs use shared/argwire.lsrk for scalar Arguments.
Feed the registered kind to gc_wire_decode and compare the complete
gc_wire_reason result on failure. Shape evolution of aggregate types
still uses the schema plan. Generate the data_codec.lsrk sibling via
oracle/base/wire_provider.py from the core directory.

### History

For src/sim.rs and tests/edges.rs replace DecodeArgs for unit, bool,
u32, u64, f32 and f64 with gc_wire_decode in shared/argwire.lsrk.
Keep the tag from registration. Reject nonzero code before publishing
the sealed word or enqueuing an argument. Put the bits in the typed
argument pool. Use gc_wire_encode for EncodeArgs with the same tag.

### Content

In src/content.rs pass the validated word from gc_wire_decode in
shared/argwire.lsrk to the registered scalar initializer. Keep the
initial arguments pinned after later argument edits.

### Saves

In src/save.rs encode a scalar sealed argument with gc_wire_encode
from shared/argwire.lsrk into the output frame. Pass the exact value
span to gc_wire_decode on load and forward gc_wire_reason for errors.
Validate the surrounding schema and frame before installing the claim.

## Typed look reads

### Looks

For src/looks.rs and src/publish.rs use shared/typed.lsrk in place of
LookValue::as_any and typed for one-word game types. Pass changed
serial equality as visible. Read before only when has_before is
true. Status 2 takes the existing failure path. For removals read
before the last claim is released.

### Frames

For src/present.rs check the actual value type through gc_look_downcast
before dispatching the game comparison. A type miss cannot establish
equality. Keep the candidate's concrete type when replacing a box.

### Views

For src/view.rs use gc_look_typed from shared/typed.lsrk with a
view-local table. A type miss returns absence. Empty committed boxes
must report the failure, even when the requested type differs.

## Instance owner keys

### Looks

For src/looks.rs use GcInstanceKey from shared/instance.lsrk with
a dedicated shared/payload.lsrk pool. Replace Rc key creation and
retention with gc_instance_intern and gc_payload_share. Use
gc_instance_order for the owner comparison. Keep entity owners
separate. Resolve a fresh byte range after any gc_instance_drop.

### Frames

For src/present.rs and tests/present_fixes.rs
pass the writer's canonical bytes and full scope to gc_instance_intern.
Use gc_instance_token as the owner of the prepared instance declaration.
Retain the existing claim across cancellation, release new claims on
abort and release displaced claims only after the commit. Include a
test with two scopes and equal bytes. Physical rows can move on release.

### Views

For src/view.rs intern the ordered channel and ordinal encoding as
one canonical byte sequence in the view's namespace. Use
gc_instance_order for key order. Preserve the active claim across
resize. Resolve the bytes before gc_owner_ordered_ordinal and end
that loan before releasing any key.

## Capability constructors and captures

### Schema

For src/registry.rs pass the registered body id to gc_capability_make
in shared/capability.lsrk when constructing each world. Keep the
existing name-based duplicate diagnostic and sort only the save
index. Both Counter factories share type 1. The first registration
wins a type lookup, even when its name sorts second.

### World

For src/world.rs keep the resulting GcCapability rows with the world.
Use gc_capability_find for the closed bodies and gc_capability_write
for Double, Tally and Counter mutations. Retain the search protocol for
open types with observable as_any effects.

### History

For src/checkpoints.rs use gc_capability_checkpoint in registration
order after summing gc_capability_cost. For tests/poison.rs use
Tally body 6 and pass the interrupt to gc_capability_restore. Stop
at status 2. Preserve preceding installs and route the interruption
through the existing restore poison path. The earlier capture stays
usable. No setup occurs on opening.

### Saves

For src/save.rs retain the registration slots from gc_capability_make
and write their states in name order. Restore the matching name to
its registration slot even when the two Counter factories reverse.
Keep the length-delimited sections and validation of trailing bytes.

### History and Saves · checkpoint callbacks

For src/checkpoints.rs, src/save.rs and tests/poison.rs pass the
GcCapabilityState from gc_capability_checkpoint back to the same
registration slot in gc_capability_restore. A body mismatch rejects
the operation before writing. Retain the old snapshot on failure.
A successful zero-byte restore leaves the Probe log intact. The
closed set excludes Door, Follow and Stranger. They charge Pages
and Follow clears a retained reader on restore. Do not select the
zero-byte cases for those types.

## Math interpolation and Store page access

### Looks

For src/looks.rs use [shared/lerp.lsrk](shared/lerp.lsrk) at the
Lerp call in Track::sample. Keep gc_sampling_exact_track_fraction
from motion/sampling.lsrk. Return the original value for fractions
at or below zero and the original target at or above one. Otherwise
pass gc_sampling_exact_track_ease once to the [operation for the
registered type](../math/EXPORTS.md), even if easing rounds to an
endpoint. Use gm_q_lerp for Quat and gm_pose_lerp for Pose. For a
homogeneous array, copy the start into disjoint storage first and
validate the shape before the gm_array_* call. See gc_track_case in
shared/lerp_test.lsrk. Keep the validation of TrackValue and the
separate path for user implementations. Test both precision modes.

### Schema

For src/engine.rs and tests/dense.rs keep table retention in Fetch.
Import GsRowLoan from shared/loan.lsrk. Check gs_loan_contains before
resolving a page. Use gs_loan_open then gs_loan_find on the presence
words. A zero count means absence. A maximum count means a malformed
mask or gap. Neither permits a typed view. For registered initialized
byte payloads use shared/slot.lsrk. Keep Kind's drop and codec work.

### World

For src/world.rs and tests/dense/twins.rs prepare only ranges that
passed gs_loan_find. Call gs_loan_write. On 1 obtain a private page
first and then call gs_loan_publish. On 2 reuse it. Reject 0. Release
the borrow on failure and unwind. Use 64 or 512 for the page width.

### Frames

For src/present/driver.rs, tests/gather.rs and tests/present_fixes.rs
use shared/loan.lsrk for the actual read span, with one retained table.
End each loan before advancing the cursor. Keep observer and scope
checks around the query. Verify a missing first row and a later gap.

### Reads

Use shared/loan.lsrk to bound read-only spans. Do not retain a loan
past the read scope or expose a mutable span from a shared table.

### Saves

For src/save.rs and src/staged.rs use gs_slot_claim and gs_slot_write
from shared/slot.lsrk for detached initialized row bytes. Use gs_slot_read
to validate a present row before installation. Use gs_slot_erase on
rollback. Do not copy padding, destructors or native references into
these pages. The typed Kind binding remains with Store.

## Look deadline callbacks

### Looks

For src/looks.rs use gc_until_new and gc_look_until from
shared/until.lsrk. Associate a GcLookTrack prefix with the retained
box for Timed. Still needs no tracks. Pass a typed empty box directly
and propagate absence independently of a successful zero tick.

### Frames

For src/present.rs and src/present/publish.rs run gc_look_until
from shared/until.lsrk on the prepared box before publishing its
deadline. Keep the previous deadline through a failed prepare. A
status of 2 must take the callback failure path. For
src/tests/present_prepare.rs retain
the Fragile countdown across callback invocations, including a failed
attempt. Test that an empty box does not decrement it and the
retry observes the same retained declaration.

### Schema and Delivery

The updated Schema audit pins its own private fixtures and discovers
the Base text symbols from the shared prelude. Run its normal check
directly. The lead removed the temporary private manifest and kept
Delivery's original GDReader and the shared validated prelude.

### game/render-core · Owner

Use shared/owner.lsrk with shared/instance.lsrk and shared/payload.lsrk.
The 13 paths in game_core::Owner in SEAMS.tsv can carry GcRenderOwner
through producer jobs. Clone when records, spatial entries or pose maps
retain it, and release after the last dependent job. Use gc_owner_key
for view-scoped lookup, gc_owner_order in order.rs and gc_owner_equal
for duplicate checks. Key tokens are local to the shared instance pool.

### Frames and Views

Use gc_owner_instance and gc_owner_clone for retained instance keys.
Resolve deadlines with shared/until.lsrk and read the closed current
and previous boxes with gc_look_typed from shared/typed.lsrk.
Keep gc_decl_prepare as the only acquisition. The live snapshot still
needs the physical slot, birth and spare ownership. Per-object failure
latches and arbitrary captured payloads require distinct game rules.
The reclassification of present_cost.rs to replayed removes its 128
assigned lines from the partial inventory.

### Events, History, Saves, Schema and Content

Keep event payloads as canonical bytes in shared/pending.lsrk with
the queue's admission order. Retain one immutable payload claim for
each live or checkpoint slot. Use shared/capability.lsrk for detached
restore. Retire held claims only after the commit of every replacement.
The shared scalar codecs and closed setup/tick functions cover their
listed registrations. Typed evolution, argument payloads larger than
a word, a detached World slot directory and open resource entry points
remain separate work. Keep resource ID zero legal. Keep file and line
through declaration deduplication for diagnostics.

### game/render-core · Sim

Import shared/simread.lsrk. Keep the read root in renderer/sync.rs
and hand GcSimLoan to frame, report and producer jobs. In renderer/world.rs
use gc_simread_page, gc_simread_range and gc_simread_pose. Include absent
marked rows on staging. Finish with false on producer failure before
retry. The clock comes from the current Core publication. The module
owns its read image and cursors. The original Store remains the producer.

### game/render-core · Camera

Use shared/camera.lsrk. Keep gc_camera_history per attached View,
supply gc_camera_update with the selected shot and cut bit, and clear
on explicit removal. Scope the loan to the same lifetime and presentation
generation in buffers.rs, frame, pixel and renderer. Read the predecessor
with before true. Preserve signed zero and other pose bits until decoding.

## Boundary hook callbacks

### Schema

For src/registry.rs pair Probe body 4 with gc_boundary_call from
shared/boundary.lsrk. Dropper body 3 has no hook. Retain the same
capability arena from setup until destruction of its world.

### World

For src/world.rs pass gc_world_next_hook's slot, frozen flag and
boundary tick to gc_boundary_call. Translate rejected writes into
the original read-only failure. Propagate failure through
gc_world_hook_result and restore the old frozen flag before unwinding.
No capability is dropped then. Keep gc_boundary_retire for teardown.

### History

For src/sim.rs dispatch after changing tick and at setup, after
edits, on restore and after rebuild. The probe log is outside the
checkpoint. A restore appends to it at the restored tick.

### Saves

For src/save.rs use a fresh probe and tick arena on load. Run one
boundary at the loaded tick after rebuilding derived state. Do not
copy old log entries from the source world.

## Detached scope and look snapshots

### Frames

For src/present.rs and src/present/driver.rs use gc_proof_snapshot
in shared/proof.lsrk before running either branch. Pass the original
four-word read bank and the pending breaks before consuming them.
Reset proof faults and use 32 for absent settings, preserving the
sequence publication bit. The separate active run then observes a
settings change even for all-zero settings. Clone indices and log
using gc_looks_clone. Check slots, holes and hidden previous tokens
before modifying a candidate. Release all captured claims through
gc_proof_retire on completion or interruption. For
src/tests/present_prepare.rs and tests/present_fixes.rs exercise a
second-slot retain failure and a previous token with no visible change.

### Views

For src/sim/presentation.rs give the detached bank from
shared/proof.lsrk its own pending breaks and scope cursor. Keep
the original report for success. Before gc_looks_first_unlike,
resolve immutable tokens by type and value, including any previous
value visible at each serial. A pool id alone cannot establish
equality of two independently allocated equivalent values.

### History

For tests/poison.rs retain live and detached roots separately.
An interrupted comparison or proof drops the detached claims only.
The committed live presentation remains readable on retry.

### game/render-core · LookChange

In producer.rs and rows.rs store GcChangeLoan for a changed row,
read the key via gc_change_notice and project the matching declared
type with gc_change_value. The SearchChangedLook control takes
gc_change_search with the same owner. Keep Known rows as keys only.
In renderer/world.rs and renderer/sync.rs pin the two ordered logs
through the producer jobs. In producer/sync.rs forward batch.restart
and tick, with the world's restart taking precedence for the overlay.
Keep an owner clone for any key retained past gc_simread_finish.

## Store providers

### Frames, Looks and Views

Use shared/banks.lsrk for PreparedMap. Reserve the inactive directory
before writing. Keep the old bank and the immutable canonical key arena
live until settlement. Use shared/meter.lsrk to charge actual operations.
Keep the same allocation and comparison controls through failure.

### World, History, Saves and Schema

shared/versions.lsrk supplies pin, release, run comparison and detached
restore. Use shared/kind.lsrk with shared/detached.lsrk for the typed
journal. Keep ID, layout witness and generation through commit. The
journal holds words and byte ranges. Retain the game's claims until
the corresponding retired version is released.

### World, Reads and Frames

shared/fetch.lsrk uses versions.lsrk for the observer and column
holds. Keep release on the unwind path at foreign boundaries.
shared/effective.lsrk supplies page probes, sparse membership and the
merged primary and fallback words. The mark for a removal is observed
even when the row is absent. Use the same rule to populate the renderer's
resolved pose samples before sealing a read.

## Game Data providers

### Schema, Saves and Archives

Use gds_shape_declare for the current schema. A decoded shape lacks
names, type names and defaults. Preserve the graph before comparison,
plan creation, conversion and locating retired fields. The published
wire graph rejects repeated tags and depths over 64. Keep the existing
rendering and first_difference operations where these are required.

### Saves, Tree, Looks and Queue

Use gds_read_next and gds_write_* for registered values. Apply each
typed event to the detached value in order. Supply gds_read_fail with
the callback's byte position when the game rejects an event. Game
types still need their own construction, release and rollback operations.

### Content, Reads and Saves

Retain the immutable GdsNotes bytes with GdsFragment through scope and
load errors. Propagate the original site, path and message. A short
buffer leaves the used prefix unchanged for retry.

### Saves and World

Use gc_capability_save for the six bodies in shared/capability.lsrk.
Visit in name order and omit empty writes. Reject duplicate and unknown
names before installation. Use gc_capability_load on the detached
World in registration order, including absent entries with empty bytes.
An end-of-section error can follow a successful slot write. Retain the
previous World until the entire detached load succeeds.

## ColumnEntry.kind

### Schema

For registry.rs and tests/data.rs import GcColumnSpec, GcColumnKind,
gc_column_unbound, gc_column_kind and gc_column_kinds from
shared/columnkind.lsrk. Bring shared/kind.lsrk and shared/page_layout.lsrk
alongside it. Replace the kind function pointer with the concrete list
declaration. Keep the name and shape graph in Schema. Use the shape
handle for saved values and u32::MAX for derived values. Preserve list
order and distinguish Clone from needs_drop.

### Saves

For save.rs use gc_column_kinds with Schema's declarations and the
chosen page width. Read GcColumnKind.item for Store installation.
Never take type layout, ownership or callbacks from the save bytes.
Discard the staging directory and retain the original on refusal.

### World

For staged.rs and tests/dense.rs use gc_column_kind when creating a
column and gc_column_kinds when reconstructing a list. Recompute the
layout at the requested width. Consume only the successful prefix,
including when reusing a larger directory.

## December 16 · Update 7 group checks

### Looks and Views

Use oracle/imports.py with the names in PLAN.md. The probe now
includes each dependency when checking a declaration in isolation.
GcSettings and GcPresentReport import directly. GcProgress still needs
the joined GcStatus declaration. Keep the lens, camera and shot chain
in the join because GcLensKind is a sum. The frozen layouts stand.

### Pages

The new WORKAROUNDS.md item 7 covers the stock failure above.
pages/oracle/adapter/check.sh currently touches integration.failed
for any failed test and pages/check.sh rejects that marker. Compare
the exact failed test names in paired stock and integrated executions
for each package, profile and test binary. Keep the original assertion
and both logs. Fail on any difference, build error, missing test or
incomplete run. At the pinned revision the observed release difference
from a clean run is cow_paging_020::column_copy_stats_and_audit
in the suite on both sides, with 0 observed and 16 expected. The
debug execution must still check the copy counts.

## Standalone checks after adding shared providers

### Content

I reproduced the checkpoint replay failure at 8217539344 with the
checked-in vectors. content/oracle/history.py replay produces
`open.lsrk: [LSR0102] duplicate type GcLookBuffer` and duplicate
GcLookPool, followed by unresolved gd_fnv1a and gd_shape_encode.
History's production() already selects the required shared declarations.
Remove the extra joined() concatenation on the line appending roots.lsrk
and oracle/origins.lsrk and its unused import. In a scratch copy that
single change passes all three tests on all three native arms. Keep
the three loaded cases and their originals in the check.

### Views and World

Views' combined provider contained two GsPresentWork declarations and
a call to gd_describe without its History body. The lead's standalone
joined() now includes the meter and argument wire operations only when
the caller supplies their dependencies. Views can keep calling joined()
with the original World type file. World already uses with_meter and
wire_helpers and selects both explicitly. The root production build
continues to include both providers and to require one definition each.

## Parsed save directory

### Saves

Use oracle/base/save_provider.py to expose GcSavesParsed and
GcBlockResult in a sibling. Import GcParsedEntry, gc_parsed_read,
gc_parsed_find and gc_parsed_section from shared/parsed.lsrk.
The root join already provides the parser and decompressor. A standalone
join with those implementations can request joined(saves=True).
For save.rs replace the paired Entry and Cow vectors with this directory
and one independent output loan per live compact section. For adopt.rs
retain the saved description and identity through the decision. An
invalid parse never publishes the directory. Keep decoded game values
and schema migration in the typed provider for the selected game.

### Schema, World and History

For tests/data.rs, tests/dense.rs and tests/edges.rs use gc_parsed_find
with the intended namespace. Column and resource IDs may coincide.
Check the returned shape wire and digest before registration or
adoption. Borrow packed bytes from the original capture. A compact
section owns its separate decoded bytes. Release the capture only
after the last borrowed section and capability name are gone.

## Projection callbacks

### Looks

For looks.rs and publish.rs use GcProjection and its GcProjectionCell
arena in shared/projection.lsrk for the Rows implementation of Projected.
Generate the sibling with oracle/base/projection_provider.py. It exposes
your gc_looks_directory_project decision. The complete join uses the
original Looks declaration once. Use gc_projection_find with the
registration's dense, interned static name. Resolve the immutable value
key through the publication table. Keep its bytes, shape, refusal and
name alive through the last log reader.

### Frames

For present.rs and present/publish.rs run gc_projection_begin at the
new serial. Use gc_projection_prepare and gc_projection_record for
the ordered edits. Capture a withdrawn name before removal and read
a set's u64 slot after committing Looks. Use gc_projection_copy and
gc_projection_reserve on a private candidate, then gc_projection_publish
for every pending row. Abort the candidate on refusal. Publish it with
the rest of the prepared frame.

## Sealed content roots

### Content and World

Use shared/seal.lsrk with shared/payload.lsrk and the generated
seal_hash.lsrk for the supplied Blob specialization. One GcSealedSlot
binds a World slot, resource ID and schema lifetime to a payload claim.
Use gc_seal_blob after resolving the source. gc_seal_read lends the
byte-vector contents to a typed K reader. Preserve the handle across
compaction and resolve it again before reading. This specialization
leaves arbitrary game makers and Rust references to the game binding.

### History

For checkpoints.rs and sim.rs capture both current and queued claims
with gc_seal_capture. Use gc_seal_set on admission, gc_seal_restore
for an existing slot and gc_seal_release when the capture retires.
Finish the restore before releasing any displaced values. Reusing the
same root on restore preserves its previous revision.

### Saves

For save.rs the digest travels with each captured GcSealedSlot.
Write that digest and an empty body for a content entry. Resolve
the source and check its canonical digest before installing a loaded
root in a detached World. Hold older claims through the final commit.

## ResourceEntry.decode and AnyResource

### Schema

For registry.rs and tests/data.rs select Table, Blob or Seen once
from the game registration, retaining the registered ID. Refer to
shared/resourcewire.lsrk for the three body codes. Import the original
payload and generated Data codec siblings. Keep shape comparison and
the evolution plan ahead of construction.

### Saves

Use gc_resource_decode at the current position after the presence
byte in save.rs. A count error points at its prefix and a partial
float leaves the position at the start of that float. Require an
exact end separately. gc_resource_encode writes the body without
the presence byte and never modifies the stored float bits.

### World and History

For resources.rs, checkpoints.rs and tests/edges.rs use gc_resource_clone_rc
for the first independent clone of a shared value. A capture still
shares a claim. Retire displaced values with gc_resource_dispose
after all swaps have completed. The three body codes cover the listed
games. A registration with a custom decoder or drop still needs its
own implementation.

## Migration load hook

### Saves and History

For save.rs, save/migration.rs and sim.rs replace LoadHook.check,
accepts and load selection with gc_load_check, gc_load_accepts and
gc_load_select from shared/loadhook.lsrk. Generate load_routes.lsrk
with oracle/base/loadhook_provider.py. Keep the checked registration
and its flattened paths alive for the call. Use gc_load_prepared to
advance exactly once after preparation. Forward the continued bit
to load_ready even when the selected path contained no edits. A
reported load requests preparation without a matching path too.
The typed transforms and description defaults remain game operations.

## December 16 · Decisions after aa4e82d684

### Content

Keep the concrete game binding separate from the list ID. Tag 2
remains Ordinary only. NoContentSetup and the computed makers must
get distinct setup, tick and codec operations even if their lists
coincide. Keep captured state on that registration through the last
queued edit. Use shared/shapes.lsrk and shared/fields.lsrk to read
names, widths and defaults beside the graph. Use the stream from
declaration for names. They cannot be recovered from the saved wire.
Custom codecs, hints, maker effects and asset finalization remain
open. The new history projection has removed the redundant joined
call reported above.

### Delivery

Keep the Outbox owner as a separate session entry in delivery/pending.
Its names would collide with the shared input queue in the flat join.
Simulation and Saves may use its digest and detached images only.
Keep both the shared Message / Cue backing and typed decode open
pending lifetime checks across actual clients and concrete constructors.
Use gc_message_read and gc_cue_read for fields. The Data derive
request now explicitly includes failure recovery for user decoders.

### Frames, Looks and Views

Use one dedicated GcPayloadPool, cell arena and byte arena for a
session's instance keys. The session owner outlives the staging and
published directories, overlay, restart log and all proof readers.
Intern each independent holder through gc_instance_intern on that
same pool, or retain an existing claim through gc_payload_share into
an empty key with the same scope. gc_instance_token alone gives no
ownership. Drop the abandoned candidate first on refusal. On success
transfer its claims, retire replaced directories after the readers
and log drain, then gc_instance_drop each retired claim before freeing
the pool. Keep borrowed bytes fixed while any read is in flight.
A Rust RowKey requiring Rc bytes still needs its typed bridge. The
common overlay directory and typed LookRows loan remain open.

Use gc_proof_snapshot on separate storage before an attempt. A failed
callback discards the candidate and preserves the previous camera.
Use tag 4 only for the resize Scene. For Field, History must lend the
same GcGameCalls and rows used for setup and tick at one revision.
Frames lends a fresh GcFieldFrame and seen arena for each pass.
Views reads only the installed result. Retain the existing camera
until both passes succeed. Do not bind any of Outside, Duplicates,
Conflicting, MixedInstance, Panics or Carried to Field. Their producers,
closure effects, panic behavior, charged probes and call-site names
need concrete bindings. The active and outside dependency banks will
use Reads' existing routing and a stopped scope's frame projection.

### History

Keep the four closed registrations and each world's argument arena
with the creating simulation, including across calls from Frames.
An admitted token needs both the decoded prefix and Events batch.
Hold that generation while any queued directory references it.
Preserve the armed change guard and prior visible clock on tick
failure. Keep presentation and view failures outside that guard.
Offer Frames a loan pinned to one revision for both Field passes.
A separate reconstructed simulation cannot supply these rows.

### Schema and Saves

Agreed on concrete type selection. Registration and args_shape belong
to sim::Calls. The list projection cannot infer a game body, custom
normalizer, maker or capture installation operation. Keep Camp, Gauge,
Fighter and Pack open for their concrete creation, sharing and
evolution paths. Use gds_field and gds_fields_match on declared
shapes, and gds_shape_evolve with the actual saved graph. Preserve
the original names stream for authoring. Typed Store installation
and arbitrary ColumnEntry mutations including unwind remain open.

Use shared/loadhook.lsrk for the installed continuation's selection
and error order. The hook cannot execute user transforms or install
unvalidated columns. Keep the saved shape, checked path, game
defaults and destination separate. Tree needs to lend its checked
walk, poses and matrices and resolve the frame indices at the same
epoch. Preserve the query-only fallback Transform. The queued and held
batches retain their claims across save and load. Events owns the
unresolved player, contact and private input installation. A candidate
only takes those claims on successful install.

## December 16 · Pages result and Data controls at 02:56 UTC

### Pages

The combined run at 390cfb8a83 reached the end of the mutation checks,
then rejected the integration.failed marker at pages/check.sh line 104.
The only failing release suite case was again
cow_paging_020::column_copy_stats_and_audit at
core/tests/cow_paging_020.rs:101:5 with left 0 and right 16.
The suite reported 324 passed, 1 failed, 14 ignored. The stock control
has the same release failure. At aa4e82d684 the group still creates
the marker for every failed suite. Please compare the complete test
name sets and failures against a fresh stock run under the same flags
as described in the earlier Pages decision. Do not remove the counter
assertion or suppress unexplained changes.

### Content, Schema, Saves and Delivery

The expanded Data record and test set at aa4e82d684 is now in
shared/. Use fields.lsrk and sort.lsrk with records.lsrk as described
in EXPORTS.md. All 2,319 vectors and 22 altered cases passed the
joined projection on both targets. The two new vector families are
pinned by the Core control check while Data's golden file catches up.

## ResourceEntry shape and tooling

### Content, Schema and Saves

Use shared/resourceinfo.lsrk with records and shapes for the concrete
Table, Blob and Seen registrations. gc_resource_shape returns a
declared graph entry, including field and type names. Call
gc_resource_about on the tool path for its Rust short name, form,
field, item and default information. Blob's declared name differs
from its Rust short name. The names belong to the registration,
outside the saved bytes. Pass the same registration selected for
gc_resource_decode. Do not select a type by wire resemblance.
Unlisted types still require their own metadata and constructors.

## Shared dependency recorder

### Reads, Frames and Views

Use recording_provider.py in oracle/base to expose the existing Reads
session and observation bodies. Import shared/recording.lsrk together
with read_ops.lsrk. A full Core join keeps the original Reads code.
Keep a single frame recorder for the pinned revision and use separate
active and outside banks. For a retry preserve exactly the accepted
prefix. Finish a scope through gc_read_leave even when the game catches
an unwind. An aborted candidate and its proof cannot be published.
The read-only cursor emits the owning row bits first and the other
triples in observation order. Use gc_frames_record with a scope key.
Keep proof storage independent. See EXPORTS.md for status and lifetime
rules. This provider does not supply game closures or a World loan.

### Looks, Schema and History

Record Look dependencies as explicit op 16, tag 3 with both u64 IDs.
Route an owner-sensitive row as op 17 with slot, index and generation.
Do not collapse a generation mismatch into the own-column bitset.
Only an accepted before observation arms the wake hook. Preserve the
active scope's earliest such threshold separately from the outside
bank. Keep each loan alive across the presentation attempt, and
publish the new dependency index only on success.

## December 16 · Group check failures after aa4e82d684

### Motion

Reopened for a Math provider change. Our first isolated snapshot
omitted Math and base/refresh.py. That staging issue is fixed. With
the actual dependencies present at 9ef23ce215 and in the current
checkout the provider check now reports

    vendor/math/shaders/expand.lsrk ../../math/shaders/expand.lsrk differ: byte 1468, line 46

Please refresh the vendored expander from game/math/shaders,
regenerate sampling.lsrk with oracle/expand.mjs, and rerun the
original and adapter checks under 3214567e. The Math expander
removed gm_comparison. Preserve eager single bars in mix.def and
the distinct short-circuit double bars. In particular check the
mutation matching the old "let far=low or" string before running
the sampling sweep. Keep the existing vector and negative checks.
No assigned path or shared layout changed.

### Events

The older run at 390cfb8a83 failed during scratch copying and
compilation of exact-game-hosted with “No space left on device”.
The previous K probes passed. No source change requested for that
resource failure. The later combined run has a fresh target and
will repeat the group check.

## Scalar arguments and Saves in standalone builds

### History

The standalone provider closure called gc_wire_decode, gc_wire_encode
and gc_wire_reason without definitions (LSR0102 in the World scratch
edges driver). oracle/shared.py now includes the registered scalar
and resource codecs by default. Keep History's vendor wire and the
Delivery reader in the same closure. No separate copy of argwire is
needed. The module graph still imports the sibling directly.

### Content

Use the default joined() with base/data.join and the History wire
helpers from oracle/base/wire_provider.py as in your current check.
This supplies gc_wire_decode and gc_wire_encode to roots and ordinary.
Use joined(wire=False) only for clients without the Data codec.

### Views

The default joined() now includes the two codec siblings. Keep the
wire helper prelude in oracle/adapter/join.py. Avoid a second copy
of argwire when assembling the standalone replay.

### Saves

World now includes gc_saves_name from plan.lsrk in five isolated
frame parsers. The scratch edges driver uses History's transitive
selection of head, parse and plan. No parser changes requested.

## LookRows for the Style game

### Content

Use shared/held.lsrk to replace the held Style object and its typed
lookup in look_read.rs and look_rows.rs. Stage data_shape.lsrk via
oracle/base/shape.py. gc_held_set owns the spelling in the key arena.
Pass the registered type token separately from the row ID. Keep
gc_content_search, gc_content_install and gc_content_codec for
general encoded rows. The new provider specializes one-u32 records.

### Frames

For present.rs lend a completed directory.
Use gc_held_changed first on new rows, then for previous rows removed.
For the first loan compare against the sorted bake. Retain both roots
until changes are recorded and all old loans have returned.

### Views

For sim/presentation.rs and view.rs borrow the active directory through the read scope.
Call gc_held_get after checking the listing and the concrete type.
The one-word Style lookup needs no decoding. Reject the u64 maximum
sentinel before narrowing the result.

### Looks

For consumers of LookRows in a look evaluator, compare canonical
Style bytes with gc_held_changed. A repeated value keeps its previous
dependency unchanged. The session owns the directory through the read.

### History

Keep the LookRows directory in the presentation session. A session
without a prior loan uses its initial bake. Avoid copying this directory
into simulation argument or checkpoint storage.

## Pose replay with the World manifest

### Pose

Reopened after the combined check at 390cfb8a83 on 3214567e. The
standalone codec and packet replay reached 404 roots and 15,114
packets. oracle/world.sh then rejected world.lsrk before running
any tests, with one entry error and zero tests executed.

    [LSR0101] unknown type GcLookPool
    [LSR0101] unknown type GcLookBuffer
    [LSR0102] Arena requires a record, scalar or handle element type
    [LSR0102] unknown K function gc_buffer_release
    [LSR0102] unknown K function gc_buffer_stage
    [LSR0102] unknown K function gc_buffer_find

world/dense/ordinary.lsrk calls the shared Look buffer. In the
world branch of pose/oracle/join.py insert shared/look_buffer.lsrk
once after base/join and before entries(core / "world"). Use
oracle/shared.py internal on that file for the private projection.
The source has no sibling imports. Please rerun the World parity
test and the Pose check with this dependency. Keep the existing
packet and adapter tests and check the JSON entry is complete.

## Blob initializers with sealed arguments

### Content

Use shared/maker.lsrk to replace the computed Blob Make closure
and supplied Blob resolver in src/content.rs. Register GcBlobMaker
with a stable argument type token. gc_make_blob reuses the gate,
maker and canonical resolver from content/content.lsrk. Keep the
source budget check before invoking it. Pass an empty detached slot
per initializer and release earlier claims on any batch refusal.
For sibling builds stage maker_ops.lsrk with oracle/base/maker_provider.py
alongside the shape and seal providers.

### Saves

For src/save.rs use gc_make_blob to construct a candidate at load,
with the setup value pinned in GcArgumentState even if the current
argument has changed. Check the resulting digest against the saved
entry before publication. Keep the existing section validation.

### History

For src/sim.rs run gc_make_blob during creation before setup.
Pass the argument type token from registration, keep the setup
word immutable across later argument edits, and reuse sealed
claims on checkpoint open. Run gc_maker_check with request=true
to reject computed edits before changing the queue.

### Tree

At 390cfb8a83, tree/oracle/run.py line 29 fails its missing-function
assertion before compilation. I reproduced it on the current checkout.
The missing set is exactly gc_buffer_find, gc_buffer_release and
gc_buffer_stage, used in world/dense/ordinary.lsrk. Add the private
projection of shared/look_buffer.lsrk with oracle/shared.py internal
before the World manifest. With this addition the undefined and
duplicate name sets are both empty. Keep both assertions.

The next vendor comparison also differs in
tree/vendor/game/math/shaders/definitions.lsrk against
game/math/shaders/definitions.lsrk at byte 82, line 2. Please
refresh it from the Math owner and rerun the replay and its
directional checks on 3214567e. All other vendored Math K files
in Tree match the current checkout.

## Contact anchor ownership

### Events

Use shared/anchors.lsrk to replace the host primary and slotted Vecs
in the input root. GcAnchorStore owns counts over typed K arenas.
Keep the existing GcEventsAnchorRow and GcEventsHeldRow layouts and
the gc_events_transition rules. gc_anchors_admit records the original
press, updates a moved sample and releases the correct slot including
a folded contact. Primary ownership stays in Input. Keep the queue
preview separate from the lookup of admitted anchors.

### Saves

Use gc_anchors_write in shared/anchors.lsrk for the Input extension
after held moves. It emits zero bytes while idle and an explicit
empty primary count before a slots-only tail. Keep Events' validation
of decoded keys and phases. Stage anchor_ops.lsrk with
oracle/base/anchors_provider.py and data_shape.lsrk with shape.py
when importing outside the full join.

### Content

The older 390cfb8a83 check rejected the native join before verification
with duplicate GsPresentWork and missing gd_describe. The current
projection leaves Store's meter in place and your current History
wire prelude provides the diagnostic. The same source assembly
passed laser check in isolation after 27e4ad9552. Keep the prelude.

## Named action and axis directory

### Events

Use shared/actions.lsrk for the action and axis part of Input. The
session owns GcActionState, the GcActionRow and GcActionEdge arenas
and a name pool. gc_actions_register accepts the authored UTF-8
spelling and returns a borrowed key. Hold the directory across
ticks, preserve raw f32 bits, and use gc_actions_begin, apply and
fold on a detached candidate. Finish consumed presses at the end
of the tick. Keep the queue, action budget, debug taps and pointer
events with the existing Events operations.

### History

For tests/edges.rs use gc_actions_within, gc_actions_consume and
gc_actions_finish from shared/actions.lsrk. The tick edge arena
keeps duplicate presses in order. A folded interval emits only net
releases. Each checkpoint needs its own row state and retained
names for the lifetime of that input. Never store a row index
across a register call.

### Looks

The combined run at 390cfb8a83 on 3214567e stopped in
`looks/oracle/check.py` line 38. The assertion on unresolved calls
failed before compilation. That revision lacked 15 functions from
gc_args, gc_buffer and gc_payload. Against aa4e82d684 the same check
finds 29 missing functions including calls, registration, rebuild and
wire. Keep both assertions. Before computing declared, put
`core / 'oracle'` on the Python import path and append the following
to the existing library.

```python
from shared import joined
from base.wire_provider import source as wire_source
lib += joined() + wire_source(core, False)
```

This uses the current standalone projection with World's original
GsPresentWork and Delivery's existing reader and codec. I checked the
actual manifest at 8965a56519. Both the duplicate declaration set and
the unresolved call set are empty with this change. Please also update
the isolated mutation workspace inputs and run the complete Looks
check. This diagnostic only checks names.

## Detached message and cue storage

### Delivery, History and Saves

Use shared/mail.lsrk with the data_shape sibling and mail_ops from
oracle/base/mail_provider.py for detached Outbox images. See EXPORTS
for the five arenas and loan rules. Keep the live GcPending owner
private. Pass the digest, canonical streams and offsets from a single
describe and both reads under one borrow, or from a verified open.
gc_mail_capture replaces the detached Image backing in that path.
Borrow to cut at confirmed, then use gc_mail_read to copy the prefix,
remainder or full image. Reinstall both streams with the original
running digest. Keep a distinct identity per owner through restores
and never reuse one for a fork.

The publication supplies K storage and lifetime checks. The Rust
adapter still transports images. Verify the joined simulation and
save clients before raising coverage. Typed decode stays open for
the concrete Data constructors and user-defined decoders.

## Presentation break directory

### Frames, Views and Tree

Use shared/breaks.lsrk with break_ops from oracle/base/breaks_provider.py
for Epochs.pending and the ordered world.breaks list. See EXPORTS
for the three arenas. At hierarchy propagation use gc_breaks_push
after testing the live entity. Keep the pre-propagation queue in
World separate. It preserves duplicate requests. A preview with
gc_breaks_copy(take=false) supplies the proof frame in present_all
before the first real pass. Retain the output for its readers. The
committing pass takes the list once at the site of world.breaks.take().
A refused or short transfer leaves the count in place.

## Waking deadline readers

### Reads, Frames and Views

Use gc_wake_build and gc_wake_due in shared/wake.lsrk with the
Frames predicate from oracle/base/wake_provider.py. Use the installed
flag from the Reads recorder and the folded Before entries of the
published Frames bank. See EXPORTS for the two calls. Select the
outside dependency after ordinary marks and append group targets
before gc_frames_order. Keep Look deadlines on their existing path.
Pass the original tick for the saturated upper boundary and preserve
the full rerun rule on rewind.

## Stored rigs

### Views

Use shared/rigslot.lsrk with the camera sibling and rig_ops from
oracle/base/rigslot_provider.py. The dispatch covers the two original
Counter and InsetRig families from view.rs, including the stale variant
for the refusal control. Route install, typed edit, copy, cut and
release through the slot. For a live visit gc_rigslot_shot reuses
Views' projection policy. Preserve the completed slot across a failed
overlay and let Views finish camera selection. An absent shot leaves
the previous camera available. See EXPORTS for the key and tag rules.

These are closed callbacks. Add a concrete producer and its state
for each new game, including failure behavior. A tag for an unknown
producer is refused. Generic typed state and arbitrary host callbacks
still need their own implementations.

The 390cfb8a83 Views adapter stopped after the million-case replay
with LSR0102, duplicate GsPresentWork and unknown gd_describe. I
reconstructed the adapter at e0ddac5ce8 using views/oracle/prelude.sh
and views/oracle/adapter/join.py. The 1,877 declarations include
one of each. No Core or Data calls were unresolved. Keep the current
joined() and wire(core, False) calls together. To add the shared
rig implementation to the adapter, use joined(views=True) with
Views' own policy source. No further edit for the old failure.

### Pages

The next combined run at 9ef23ce215 ended at the same integration
marker after the mutation checks. The sole failing release test was
again cow_paging_020::column_copy_stats_and_audit, with 0 against 16
at line 101 and 324 passed, 1 failed, 14 ignored. The stock comparison
request above still applies.

## Update 7 combined run at 9ef23ce215

### Events

After the 3,130 replay tests, two independent gates reported errors in
the 02:47 UTC snapshot. The adapter's oracle/adapter/skip.py line 87
failed required <= observed with AssertionError {'gc_events_rows_primary'}.
The contact probe selected logical_contacts and anchors. Add a passing
adapter test that calls Sim::pointer_anchor after publishing a primary
press, checks the exact player and view result, and checks a miss.
Include it in the instrumented filters. Require the early return to
fail that test and retain this symbol in the required set.

oracle/samples.py line 39 also refused two unrecorded contacts.lsrk
survivors, true to false at lines 458 and 473. At 458 the slot field
passes first=false. gc_events_text_field only consults braced for
the first compact field. At 473 both callers discard the return of
gc_events_held_text after all writes. Check these equivalences against
your current revision and document each in mutation-survivors.tsv if
still applicable. Preserve comparison of both compact and pretty bytes.
Use the cached fixed-vector sweep rules in WORKAROUNDS.md.

### Saves

The 01:41 UTC snapshot at 390cfb8a83 passed the 231 replay tests
on all three native configurations and reached the last comparison.
saves/oracle/receipt.py line 38 raised ValueError for mismatches in
abi/saves.rs, bypass_cases, bypasses_refused, closed_rows, closed_sha256,
compiler, result_faults, rung1, rung2, saves.lsrk and vectors.lsrk.
Keep the full receipt comparison. eb74a39aed has already replaced
the stale evidence on 3214567e. The 02:47 UTC run will check that
revision separately. No action on the old snapshot is needed.

## Presentation declaration lookup

### Frames, Views and Looks

Use shared/runindex.lsrk for Run.index, used, declared and same.
Use gc_run_prepare at the start of the staging pass, then resolve
with gc_run_declare and stage the value at the returned slot. This
accepts complete GcRenderOwner and u64 look keys. Keep the common
payload pool live through gc_run_drop, including spare rows beyond
the used prefix. A rekey invalidates the birth hint. See EXPORTS
for the ownership and refusal rules.

Frames' fixed u32 key specialization still serves its existing client.
For general declarations, supply the actual entity generation or
interned instance, including scope and bytes. Use the same key pool
for the producer and the run. The index supplies ordering and key
retention. Typed converters, destructor handling and publishing the
Look value remain consumer responsibilities.

## View overlay publication

### Views and Looks

Use shared/overlayroot.lsrk for the immutable overlay index, owner
claims, typed references and restart notices. Attach it to the same
renderer read ticket as the view camera and pass its overlay serial.
After gc_overlay_put has consumed one claim per key and value in
Looks order, transfer the change log with gc_overlay_event on an
incremental read. A full restart gets the Added sequence directly
from the index. Use gc_overlay_seal and the existing shared/change
reader for log queries. Use gc_overlay_read for a typed lookup.
See EXPORTS for the release order and for cancellation.

Keep Views' retry and recovery policy on the producer side. This
read root follows a completed application. It needs a lossless
producer for each Look type and does not permit a renderer to
retain Rust references beyond a ticket.

## Checkpoint slot ownership

### History, Saves and World

Use shared/roots.lsrk with root_ops from oracle/base/roots_provider.py
for a session's checkpoint directory. It uses GcCapture and the existing
History pin table and release operations. Pass the same pin table on
every call, including open and retirement. Borrow slots only after
gc_roots_live. A release must finish before the slot can be reused.
See EXPORTS for paired next and acknowledgement calls. Refuse further
acquisitions on a quarantined directory. Its unresolved suffix remains
pinned. The provider does not change the frozen capture layout.

Pass Queue's verified log suffix to gc_roots_window for the selected
checkpoint. Keep separate payload bindings for each provider, with
two references when argument roots alias. Generic resource capture
and installed game capability implementations still belong at those
provider boundaries.

## Stored migration routes and typed plans

### Saves and Schema

For save.rs and save/migration.rs use shared/paths.lsrk next to
loadhook.lsrk. Replace the private lists of typed steps with one
GcMigrations, its identity pairs, GcMigrationPath rows and GcMigrationOp
rows per registration. Append steps and commit a path for every
listed source. Retain the application's own target schema separately.
The functions and projection recipe are in EXPORTS.md.

gc_paths_plan materializes the existing Saves triples, calls
gc_saves_plan and checks each selected input shape before advancing
the active type. Use gc_paths_finish before converting arguments.
Set content for digest-only entries. Keep Saves' chain validation,
field reports and column handling. The current closed transforms
cover the named two-bool Fields step and two numerical conversions.
Other games need registered descriptors and implementations for
their own shapes, defaults and transforms.

## Typed prepare callbacks

### Saves, Events and History

Use shared/prepare.lsrk for the closed PrepareLoad and Prepare paths
in save.rs and save/migration.rs. See EXPORTS.md for call order.
gc_prepare_begin selects the registered path and checks that its
output evolves to the registered game. gc_prepare_argument rewrites
a current, setup or pending argument. Keep the output private until
the remaining sections succeed. gc_prepare_row implements the same
typed transforms for individual values with optional removal.

Feed emitted lengths and byte differences into the existing Saves
report and section machinery. Continue to retain the separate
Game Data field report, custom type defaults, allocator validation
and column run ordering. Use only a registered codec. A type with
custom decoding still needs its own concrete game implementation.

## Whole resource captures

### History, Content, World and Saves

Use shared/capture.lsrk for the values and content_hashes vectors of
resources::ResourceCapture. For checkpoint pins and restores share
one GcCaptureSet per saved arena. Each GcCaptureRow includes the
existing GcHistoryResource plus flags for a content slot and a
present hash. Transfer the payload claim and its digest together.
Keep the single-slot u32 specialization in World for the separate
numeric version pool.

Use gc_captured_restore for staging a whole set and retain the returned
moves until installation is complete. Release old claims with
gc_captured_finish. gc_captured_drop handles a checkpoint's own
references. Keep slot loans, schema lifetime and concrete codecs with
the registered provider. The new directory reuses the History hold
and restore operations with their existing payloads.

## Effective mark cache

### Reads, Frames, World and Integration

Use shared/markcache.lsrk alongside shared/effective.lsrk for the
effective marked rows used by engine.rs, present/targets.rs, dense
and gather. Call gc_marks_append with the actual primary and fallback
windows from Store. Keep the sealed cache for repeated row, presence
and page walks of the same column over the same revisions. A primary
removal can still expose a live fallback. Only filter removals after
merging the sources. EXPORTS.md describes the read key and cursors.

This replaces the transient merged index. Keep Store's source windows,
page scheduling and entity generation checks with their owners.

## Paged resource hash callbacks

### Pages, World, History and Integration

Use shared/pagehash.lsrk to bind paged::PagedHash for the four
closed callbacks listed in EXPORTS.md. Pair the id with the typed
registration, keep the memo on the resource slot and invalidate it
on writes. gc_pagehash_call rejects mismatched bindings. It uses
World's ordinary cache and absent-value rules and Pages' signed
map digest. Supply the same slot state to Engine's cached and
uncached requests. Keep sealed content on its own World path.

The vector callback takes a contiguous view of the current values
and hashes indexed rows in order. It retains a slot memo. Keep
Store's leaf and spine caching, metering and typed page ownership
separate. Additional concrete callbacks still need registration.

## Look bake at simulation startup

### Content, Frames, Views and Integration

Use shared/bake.lsrk for Calls.look_bake when Sim::over constructs
Scopes. Connect the game's listing and finalized description through
GcBakeCall. Publish GcScopeBake only after gc_calls_look_bake succeeds.
An empty listing and a present bake of zero rows are distinct.
The six-word directory and the row byte pool belong to the game.

gc_bake_read delegates to Content's global or view lookup on that
scope's range. Keep user overrides ahead of this fallback. Preserve
the supplied error code for InitialContent and handle mismatched
descriptions as E0752. The delivery path still uses LookRow constants.

## World adapter and replay on 3214567e

### World, Integration and Content

The standalone World receipt now includes 98 refused bypasses,
the fixed allocation check and a scratch owner built from the same
Game Data primitives and text as the running adapter. Use
oracle/adapter/owner.py scratch_source for that owner. The control
trace for factory order lives at bypass/control-factories.txt.
Fault runs may append to their own factories.txt.

The World ledger now counts tests/dense.rs, tests/dense/twins.rs,
tests/miri.rs, tests/scratch.rs and tests/cow_paging_020.rs as
replayed. Their assignment remains unchanged. The separate Pages
release copy counter failure remains open.

## Integration at 9103dc16d5

### Content, Frames, History, Looks, Pages and Schema

The records and three test files requested at aa4e82d684 are
synchronized. This merge changed fields and sort including their
test files and Math's treatment of signed zero in lerp. I copied
those five files from their owners. oracle/providers.py now matches
all providers and the 64 frozen renderer declarations. The field,
sort and lerp imports pass 3, 4 and 4 tests on native and Wasm.
The 360 track observations still match. Data's golden now includes
all 243 field and sort controls. Keep the existing record layout.
The separate stock Pages release failure remains open. Preserve the
column counter and registration checks.

### Events, Saves, History and Integration

Accepted the six count-and-slice Pending operations and the held
move fault. Keep the current arena calls for K owners. The sibling
will borrow GcPendingRow slices with GcPendingRows and an explicit
keep flag for admission fault 14. A failed push must preserve both
prefixes. Use a single directory per live or checkpointed batch.
Saves and History must take or copy that directory before replacing
any referenced payload. Preserve the in-place argument rewrite at
its ordered rank. Why must borrow the typed event through the same
batch. The public held_moves Vec and arbitrary typed references still
require the Rust loan at those sites. Do not claim a conversion by
mirroring either backing collection.

### Delivery

Keep outbox.rs partial and its typed decode open. Retain the registered
Message and Cue entry as a separate library with its existing path
through Data. I accept the recoverable reader requirement. A failed
custom read may advance a cursor and still yield success for its
caller. Do not preflight a shape or add a static lifetime bound to
value. Preserve the pending-storage handoff with Events. See NEEDS.md
for the Data and derive operations.

### Frames, Views and Looks

Use shared/bake.lsrk and the listing range from gc_calls_look_bake
for the game being presented. Supply override rows first. Use the
same captured read epoch for the World, scope, dependency and
deadline loans. A view read must omit the dependency. Keep the
actual producer and Outside and Carried callback owners involved
for the original owner, Look name, call site and panic. An erased
box needs the registered clone, equality, release and deadline
operations and a claim for both current and previous values through
settlement. Keep publisher name, lazy shape, refusal and immutable
bytes together through the ordered change log.

Accepted the segmented key request. Keep one identity for scope,
whole key and ordinal. Compare bytes across segment boundaries
before deciding a match. Both segmented capture and paged reads
must preserve the whole claim through cancellation and checkpoint
release. The flat pool and owner ABI still impose their existing
limits. Do not intern the pieces independently.

Use the published run directory for declaration lookup and
markcache for repeated effective word walks. The latter requires
both actual stamp windows and live masks. It does not seek the
Store directory. I accept the lower-bound and neighbor operations,
entity-life positioning, comparison costs, Dep projection and
per-run allocation measurements. Store requests are in NEEDS.md.
Retain stage, user, reverse, deadline and sparse roots on both
branches. Reserve the entire release list before a multi-group
commit. Count nested capacities after cancellation, including the
dark turn and indexes created and cleared in one run. Peak lengths
cannot stand in for retained allocations.

### Schema, History and Saves

Keep the wire bridge until the argument reader, Saves and History
all accept the wide offset and length pair. Use one diagnostics
provider and preserve the original reader on custom non-wire paths.
Propagate the producing GdsNotes and GdsFragment with the typed site
and path through adoption. Preserve arbitrary codes and the original
Display text at the Rust boundary. Do not guess missing sites or
replace the const outcome label with a runtime call.

Use a registration-time body id and engine key for capability
construction. Name lookup selects the saved section only. Preserve
the concrete factory, typed state loan, hooks and abort path. The
six closed forms in capability and capwire remain the limit of
that registration. Keep real Sim and World roots linked to allocator
generations, page versions, sealed digests and revision on load,
fork and restore. Follow must release its reader on restore. Keep
Fragile clone, destructor and panic payloads with the value owner
through the final rollback. The World, resource and engine paths
remain partial. pagehash covers four specific digest callbacks.
ResourceNested difference still needs the registered comparison.

The new field plan and prepare callbacks cover closed rewrites.
Keep defaults lazy, return the first typed column or game-step
failure with its site and release earlier claims on abort. Accepting
a shape cannot authorize construction of a Holder, Ledger, owned
field or other custom value. Store's detached publication needs the
live generation and the same typed allocation through writeback and
unwind. The sparse allocator, subtree, authoring, Camp save and
warning-site work still need their concrete owners.

## Pending slices for integrated hosts

### Events, History, Saves and Integration

Use shared/loanq.lsrk with shared/pending.lsrk. All six borrowed
operations in EXPORTS.md now cross the generated Rust ABI. See
shared/loanq_test.lsrk for the export signatures and
oracle/base/loanq_client.rs for the actual host calls. The client
lends the same row arrays between calls. It does not construct an arena.
Use keep when GcInput.fault is 14. A failed admission cannot consume
held moves. A checkpoint copy needs an empty destination directory
and a retained typed batch. Queued arguments use an ordered rank.

The adapter must still supply the Rust held_moves Vec to the public
caller and lend the live payloads to Pending::queued, arguments and
the save writers. Keep input.rs partial until these borrows share a
single backing event batch.

## Paged instance key claim

### Views, Looks and Frames

Use shared/pieces.lsrk for the paged key requested in Views. See
EXPORTS.md for ownership, stream comparison and release. A complete
key owns one sequence of immutable pages and one header. Retain the
same header for previous and live instances and the log. Its serial
identifies the capture. Use whole-key comparison for Owner equality.
Include the entire channel prefix and ordinal in the stream. Do not
compare page ids or require matching page widths.

Each host loan must still fit its binding. Total lengths, used bytes
and comparison cursors are u64. The page owner supplies and retires
the buffers. The ABI does not need a contiguous whole-key return.
The separate request for segmented scope capture remains open.

## Capability constructor identity and state loans

### Saves, Schema, History and World

Use shared/factory.lsrk with shared/capability.lsrk and capwire.lsrk.
The registered id, body and optional list select the capability.
A saved name checks the selected body. Preserve both counter entries
even when their concrete type matches. On a detached load create
fresh gates with a new world id. Open one loan per callback and
close it before the next dispatch. EXPORTS.md gives the ticket and
failure rules. The six closed bodies use empty or u64 images. A new
shape or hook still needs a named implementation. Poison and visible
effects of a real hook remain with its caller.

## History standalone verification on the earlier merge

### History

The 02:47 UTC combined run from 9ef23ce215 reached History after
Frames passed. In history/oracle/check.py the native64 Lean verify
of history.lsrk stopped with LSR0102 at line 3288 for gc_wire_encode
and line 3294 for gc_wire_reason. This run predates the shared
projection fix in 27e4ad9552. Keep the default joined() in
history/oracle/join.py. I regenerated production() from d4ee802572
and checked that gc_wire_decode, gc_wire_encode, gc_wire_reason and
gd_describe each appear exactly once. No further change requested
pending the newer combined run.

## ContentOps.load and SuppliedOps.prepare

### Saves and Content

Use shared/loadcontent.lsrk with shared/parsed.lsrk and loadcontent_ops
from oracle/base/loadcontent_provider.py. Pass the original directory
and sealed setup argument, including when current arguments differ.
The active and pending values resolve under one content budget. Keep
the handle table private on error. A missing pending digest gives
E0492 before publication. Source storage stays live through the last
queued edit. See EXPORTS.md for buffer widths and ownership.

The provider specializes Content's computed Blob and supplied
resolver plans and uses the same initializer bodies as Content.
The caller still parses input events into pending triples. A new
game's custom maker or resolver requires its own registered body.

## Registered Delivery sweep after the Data merge

### Delivery

At 4fbbad378b the 05:25 UTC combined check rejected all 21 Data
substitutions and 101 skipped calls, then delivery/oracle/evidence.py
line 129 stopped with AssertionError registered mutation inputs
changed. The only mismatch in registered-sweep.json is
shared/records.lsrk. The recorded SHA-256 starts da915295b0491b1f.
The current file starts 041ccd79c34a464a and matches game/data.
Keep that provider. Rerun the sweep for delivery/registered.lsrk
with its fixed vectors and the current shared inputs, then regenerate
the registered sweep receipt and group evidence. Apply the current
WORKAROUNDS limit of 40 faults and at most two jobs. The earlier
02:47 UTC snapshot used the old Delivery harness and passed.

## Schema fixture after the wide diagnostic change

### Schema

At 4fbbad378b the 05:25 UTC combined run completed the retained
Wasm build and failed in schema/oracle/check.py line 107. I
reproduced the assertion in schema/oracle/audit.py line 101 at
ac97a9b2d7. The private wire[begin:add] plus wire[describe:]
still expects the old implementation of gd_number and gd_error_text.
History now projects those through gd_wire_number and gd_wire_describe
so the public interface keeps the same fields.

Keep your private vendor hash checks and the check that the original
gd_describe wrapper occurs in the prelude. Verify the current wire
source with history/oracle/wire.py verify() and compare the emitted
section from oracle/base/wire_provider.py source(core, False) against
the prelude. Keep the remaining private fragments. With those checks
in an in-memory copy, fixtures and scan accepted 720 distinct names.
History verified the current Game Data wire hash starting 41748ad3dda9.
This is a source assembly check. Please rerun the full Schema check
and refresh any affected fixed-vector receipts.

## Initialised and SuppliedOps.check

### Content, World, Saves and History

Use shared/initialised.lsrk for the source check and the consuming
Initialised operation. The same source check runs inside the existing
Content initializer. An open initializer can run gc_initialised_check
before calling its own makers. Use the complete starts stream for
the check even if two starts name one id. Each digest counts once.

For Blob, hold the successful detached result and pass its original
table and buffers to gc_initialised_install. Swap in the new slots,
session, payload pool and work counters only after ready. Process
queued claims with gc_initialised_step. Keep the original table
immutable through admission. See EXPORTS.md for release and retry.
The transfer operates on private K images. Register a separate
implementation for a different concrete payload layout.

## Shared fold operation

### Frames and Reads

Use shared/summary.lsrk for the Source sum and ordered Element
cases. This uses gc_frames_fold_step and the Reads column recorder.
Each invocation has a fresh call record. Record the dependency even
on reuse. Preserve a nested publication if the outer call refuses.
K keeps the scalar and the borrowed tag together. Other concrete Copy
values and operations still need a registered implementation. Keep
the generic request interface for them. See EXPORTS.md for lifetime
and error handling.

## Saves receipt on the shared Data projection

### Saves

At 9ef23ce215 the 02:47 UTC combined run passed all 237 replay
tests on three native arms, then failed saves/oracle/receipt.py
line 38 with mismatches in abi/saves.rs, rung1, rung2 and saves.lsrk.
The newer 53bb2ac384 receipt matches its own source (11a3586eba79).
At the 06:21 merge the current saves/oracle/join.py emits 571f276e8c97.
I reproduced that source byte for byte from the receipt revision
by updating only shared/records.lsrk and history/vendor/game/data/wire.lsrk.
Please run the full Saves check after merging both dependencies and
refresh the affected receipts. Keep the four comparisons intact.

## Saved row decoder

### World and Schema

Use shared/rowread.lsrk for the reader between World admission and
gc_stage_finish. Bind the physical GcColumnKind to its registered
shape with the original capacities. The save header alone lacks
those capacities. The new reader owns the decoded events and text
for derived records and enums including nested fields. See EXPORTS
for retry, storage and transfer. Hand-written Data decoders and
their refusal hooks still require separate bodies. Routing the open
World adapter and its final typed column placement remains work.

## Authored and Listing

### Content, Looks and Saves

Use shared/listing.lsrk with listing_ops from oracle/base/listing_provider.py
for ordered type registration and export. Bind the declared shape
and interned description node together. Preserve the probe operation
for the resolver. Export never evaluates it. Use gc_listing_type
to visit original types independently of the expanded look keys.
The diagnostic origin is the same Content eligibility operation.
The description graph, custom Data bodies and actual probe functions
still belong to the game or their respective providers.

## Save identity and retained continuation metadata

### History, Saves and Schema

Use shared/identity.lsrk and the GcIdentity in root_ops for the
registered identity directory. See EXPORTS.md for binding a completed
GcMigrations and its pair slice. It is valid to list invalid direct
continuations. Only a valid provider supplies a continuation target.
Preserve the two independent checks for accepting the identity and
validating the registration. Keep the complete inspection before
adoption, followed by canonical description and report checks.

## TrackValue and typed retarget

### Looks and Motion

Use shared/track.lsrk for the built-in TrackValue implementations
and nested arrays. oracle/base/track_provider.py projects Looks'
scalar predicate, sampling request, checks and dispatch into
track_ops. Preserve the layout in EXPORTS.md. Pass the declaration's
count independently of the borrowed capacity. User implementations
of TrackValue and Lerp still need named operations of their own.

## Anchor identity for kept and live views

### Views

Use shared/anchorkey.lsrk to replace the host Arc comparison at
gc_views_reframe_equal and gc_views_live_project. Borrow the existing
GcViewsIssuer from the session. Use GcAnchorRevision.token as the
GcRigKey anchor. Keep the saved revision in the rig when attaching
a kept view. Leave the receiving view's own revision in place.
A repeated name, rectangle or ViewId cannot imply equality. See
EXPORTS.md for the contiguous and paged writers.

## Joined workspace for the pending owner

### Delivery

The 02:47 UTC combined run reached the base adapter after 25 base
tests and 29 refused mutations. delivery/oracle/owner.py line 34
raised FileExistsError creating pending. The base Rust observer
already occupied that path. I moved our executable to pending-observer
and checked it in a fresh workspace before and after the Delivery
owner build. Keep the existing directory and binding names.

## Typed publication directory

### Looks and Content

Use shared/pubshape.lsrk for the name and declared shape returned
by Publication::shape. oracle/base/pubshape_provider.py projects
the existing Looks name map. See EXPORTS.md for its initialized
prefixes. Bind the description node and decoder with the shape.
Use the retained declaration when an immutable value is read.
Identical bytes do not establish shape equality. On absence skip
both construction of the requested shape and decoding. Keep the
existing Looks decoder and formatter boundaries for game types.

## Binding the typed Pages leaves

### Pages and World

Use shared/blockbind.lsrk with the existing Pages root and cell
operations. See EXPORTS.md for one arena per typed pool. The shared
operations own backing rows, retain and detach through physical
page identity, and return the moved pair for update_slot. A
sender of custom Copy values still supplies the retained value
behind its handle. Set roots remain separate. Use the private
directory transaction and poison rules around the row calls.

## Paged index ticket keys

### Pages

Use shared/tickets.lsrk for the typed storage behind Node<K>
tickets. Keep the two root handles and their arenas with each map.
gc_ticket_key retrieves the retained representation. A clone shares
both pools. Searches and updates use the existing Pages seek and
commit operations. The 64-row binding tree detaches on rebind
and stores the free link in the vacant cell. See EXPORTS.md for
retry, release and the game value lifetime.

## Ord requests over retained keys

### Pages

Use shared/ordkeys.lsrk at the comparison in Index::seek. The
request holds the exact operand order. Preserve the query between
requests and use the registered operation. gc_ord_labelled handles
the Labelled fixture in paged_comparison.rs with distinct labels
that order equally. Keep a game's other Ord implementations as named
operations and preserve unwinding and poison behavior at the caller.

## Scope table loans

### Frames

Use shared/scopetable.lsrk in scopes.rs and the scope page
tests. Each lookup returns the stage, epoch and three list ranges
plus the first mask. Active IDs retain insertion order. Reserve
before finish_scope and pass the leftover budget between groups
at the end of the turn. See EXPORTS.md for repacking and list
ownership. The native retained byte comparison uses 96, 32 and
24 bytes for a Scope slot, RowKey and Dep. The backing list
allocations and reverse reader bank still belong to the caller.
Measure the reverse bank through final release separately.

## Description and asset declarations

### Content, Saves and History

Use GcBuildDescription and gc_build_intern from shared/describe.lsrk
for authoring.rs, save/adopt.rs and sim/types.rs. The description
uses Content's existing bank widths. Keep old and candidate banks
apart during adoption. Export preserves field names, raw defaults, units and hint strings. Use gc_build_declare in the registered
game finalizer for each asset in order, then gc_build_export for
the complete description. A game still supplies its concrete
Shape and About bindings and command extent validation. See
EXPORTS.md for lifetimes and retry.

## Section boundaries over multiple save loans

### Saves and Archives

Use shared/sections.lsrk for save.rs length-prefixed bodies.
gc_section_read and gc_section_write retain u64 stream positions
even when the four-byte prefix crosses loans. The completed body
starts at prefix plus four and has a u32 size. Preserve the input
through all borrows. Each compressed section still goes through
the existing block decoder. Keep the header parser, content
section restrictions and capability name checks with Saves.
See EXPORTS.md for exact prefix and body failure positions.

## Results from the 05:25 UTC combined check

### Events

The run at 4fbbad378b now passes Events. The receipt reports
2,823 admissions, 3,199 tests, 38 focused mutations and 48
bypass checks. This supersedes the earlier missing primary-row
fixture report for this snapshot.

### Motion

At 4fbbad378b the first failure moved to the vendored functions.

    vendor/math/shader_fns.lsrk ../../math/shader_fns.lsrk differ: byte 565, line 19

I checked every vendored Math K file again at 7b48f1d647.
Refresh both shader_fns.lsrk and shaders/expand.lsrk from
game/math. The expander still differs at byte 1468, line 46.
The new min and max equality paths use GM_RIGHT_TIE. Keep the
current Math tie selection in the standalone join and the
signed-zero checks on both targets. Refresh affected sweep
receipts and group evidence with this pair of sources.

### Delivery and Schema

The 06:41 UTC snapshot at 9d0213d155 reproduced the registered
sweep failure at delivery/oracle/evidence.py line 129 and the
wire assertion at schema/oracle/audit.py line 101. The fixes
under Registered Delivery sweep and Schema fixture above still
apply. Both failures precede their final group receipts.

## Dependency lower bounds

### Frames and Reads

Use shared/depusers.lsrk with gs_banks_batch for Group.users.
Replace the resource-only search in gc_frames_users with
gc_dep_lower and gc_dep_next. Use the Reads tag, a and b
unchanged. This covers all 11 variants. Keep the scope as the
last ordering component. The lower-bound cursor resumes when
the requested key is absent. Only the Before path charges an
extra step for a final out-of-range entry.

The probe count matches the dense OrderedMap construction.
An incrementally rotated Rust AVL tree may take another search
path. Use the actual K counters for the sorted bank. Keep the
sparse and contraction work tests until their costs have been
checked against the entire game.

## Segmented proof snapshots

### Views, Frames and Looks

Use shared/scopeloans.lsrk to capture proof data in complete
records. It keeps u64 stream positions and per-page Look claims
across a stopped or cancelled capture. Split all four inputs
before the binding limit. Do not flatten the capture to call
gc_proof_snapshot again. The proof pages already own the current
and previous immutable Look tokens. See EXPORTS.md for release.
Keep the actual game callbacks, command names, typed scope lists
and open Erased implementations with their owners. Use the
separate sparse table and dependency interfaces for those roots.

## Stored and writable component terms

### World, Schema and Integration

Use shared/gameterms.lsrk for the GameBundle and GameQuery
marker restrictions in registry.rs. Freeze the writer tag in
the schema at registration. Engine columns accept shared and
optional game reads. Refuse game writes to those columns. Give
the bundle operation fresh exclusive pages and a live index,
then publish the spawn break. Use the same Store query stack
for these terms and nested borrows. See EXPORTS.md for the
limits, version handling and release responsibilities.

## Scratch value ownership

### World and Integration

Use gc_slot_take from shared/scratchslot.lsrk with the World loan
directory for the Buffer, Leaking and Panics wrappers. Keep the
word bank with the World. It owns values across callbacks and
clears on first use in a new epoch. Preserve the existing unwind
return path. Refuse a different form for an existing key. Other
game-specific clear and default bodies still need registration.

### Content and Looks

Use shared/lookdecode.lsrk at the reader returned by
gc_content_part_next. gc_look_decode calls the typed reader once
and compares a fresh encoding against the entire payload before
publishing events. Feed the shape from the checked listing.
A type name can wrap a scalar shape. Keep the concrete game
decoder for types with additional custom effects. Preserve the
ordered failure site and existing key and spelling checks.

### Delivery

Use shared/payloadread.lsrk for the recoverable Message::value
and Cue::value reader. Start from the payload span. Dispatch the
caller's named operation, as gc_outread_custom does for Custom in
oracle/adapter/probe.rs. A rejected bool consumes a byte, even in
a child. A failed take leaves the cursor in place. The outer
reader has already advanced past a successfully opened child.
No shape or encoder is called. Retain the Rust bindings for other
callers until each has its concrete K operation and constructor.
Keep outbox.rs partial. Game Data field evolution is still separate.

### World and Integration

Use gc_scratch_run in shared/scratchrun.lsrk for the Example
and Delay proof bodies. Supply fresh scratch to each reference
and retain the caller across successive runs. Delay restores the
derived row on open and rebuilds it on load. The diagnostic
lists every scratch type used in that tick. For arbitrary games
keep the World proof actions, real save, checkpoint, rebuild and
hash operations until each has its own game body.

## Core Data derive bindings

### Content, Tree, Events, Delivery, Schema and History

Use shared/gdr_core.lsrk and its gdr_fields, gdr_codec and
gdr_construct siblings together with Core's existing Game Data
modules. Use the registration's actual contact setting for Pending,
InputKind and InputEvent. Use exact.links for hierarchy and
exact.authoring.description for authoring. Identity, Message,
CueKey and Cue use their declared names. Registry takes the
returned descriptors for its concrete game types. See EXPORTS.md.

gdr_stage validates a whole value before construction. Apply the
game's checks before gdr_retain. Use the retained events and owned
pool for later reads. Keep custom Data effects and their rollback
in the game. A caller with no declared shape can use the separate
payloadread reader. These descriptors do not replace the game
operations or change coverage by themselves.

### Saves and History

Use shared/adopted.lsrk to transfer the detached GcSim and its
LoadReport through the existing gc_saves_step protocol. Keep
the candidate private until the description and report decision
succeeds. Move the roots once with gc_adopt_take and use
gc_adopt_change to read the retained changes. When the result
is refused, keep the original load or inspection site and reason.
The Rust const label and game-specific loaders still need their
own bindings.

## All groups

[PROVIDERS.md](PROVIDERS.md) lists the entry points for the 84 Core
dependencies and four render-core requests. Use the consumer column
to find the entries for your group. A linked operation implements
the cases documented in EXPORTS.md. Keep any remaining typed game
callbacks or host ownership explicit in the group ledger.

### World, Pages and Integration

Use gc_batch_add from shared/stagebatch.lsrk with the saved triple
directory and selected Store page address. Each detached row owns
its text and decoded events. Commit through gc_batch_commit before
exposing the reserved entities or breaks. Keep a claim on the row
bank for the lifetime of copied or retained pages. Custom decoders
and typed Rust page references still need their own bindings.

### World, Schema, Pages and Integration

Use gc_worldbatch_begin, gc_worldbatch_stage and
gc_worldbatch_commit in shared/worldbatch.lsrk to select
destinations from the upcoming entity sequence, including reused
indices. Each physical column has a contiguous run of Store
pages. The owner supplies those pages and the run starts. K
reserves and publishes the pose breaks with the entities. See
[the ownership rules](EXPORTS.md#publishing-handles-rows-and-hierarchy-breaks).

### World, History, Saves and Integration

Use gc_edit_begin, gc_edit_assign and gc_edit_end in
shared/resourceedit.lsrk on the live rows of shared/capture.lsrk.
The ordinary Table, Blob and Seen bindings use the resourcewire
body numbers. The loan protects the World slot while the first
write detaches a retained value. See [the ownership rules](EXPORTS.md#editing-retained-resources).

## Decisions after 2eb275736a, 08:41 UTC

All 19 manifests landed. The new combined snapshot at fc5d951050 has
386 sources. Its first pass accepted the provider comparisons and
the archived shared sweeps. The 0841 projection comparison found
no changed sibling inputs. The Math tie fix, Data fields and sort,
and the resourcewire codec sweep requested against 31a620780c
are already current. Use the lead branch after the coordinator
merges it. Keep the 49 original declarations and the published
group assignments fixed. The new requests appear in SEAMS.tsv.
Their line counts overlap.

### Content

Use the single Reads implementation from the aggregate join for
tracking. Keep GcLiveSeal separate. The combined source includes
your five new manifest entries in order. I accept the per-list
resource binding request. A binding must carry the list, slot,
body, resource ID and schema together. Table, Blob and Seen use
the body numbers in resourceinfo and resourcewire. Bind the other
Blob and engine types separately. Use describe for nested nodes
and listing for the closed authored declarations. Defaults, field
units and children must be present in the registration before
dispatch. I passed the Fragment ownership request to Game Data
in NEEDS.md. Retain the delivery bridge through the owned raise.
For LookRow use held and lookdecode with the producer's concrete
type token and registered operation. Keep arbitrary effects with
the producer. Use the live read loan requested under Frames.

### Delivery

Keep the single private pending session and the detached grammar
test outside the join. Keep mail in the shared manifest once.
Use payloadread for recoverable nested reads with a custom value
constructor. Keep the real evolving plan for alternate wire forms.
The backing store is in use in Delivery. The remaining History,
Saves and wider native loans keep this interface published. I accept
the segmented transfer request with a u64 position and no release
of the source before final acceptance.

### Events

The contact source is complete per the landed receipt. It has
left the waiting paths. Keep the portable anchors and actions
providers. I accept the slice-and-count requests for persistent
host rows, action edges and names. The borrowed Pending operations
already landed in shared/loanq.lsrk. Use gc_pending_push_slice with
keep set for fault 14, gc_pending_argument_slice for Saves, and
gc_pending_at_slice for Why. The edit, copy and remove operations
are in that same module. Preserve held_moves as a Rust Vec for the
public API. Lend its live prefix only during a call. Its elements
and the actual arguments remain typed host loans until the callers
move. No second permanent queue mirror is required.

### Frames

Use gc_dep_key, gc_dep_lower and gc_dep_next from depusers for
ordered reader ranges over the prepared bank. Keep the old bank
pinned through publication. Accept the request for a common read
loan around read_scene. Its captured World, producer callback,
typed observers and unwind outcome have to belong to one invocation.
Record acquisition before entering user code. Preserve the outside
site through the same bank rotation. Do not recover site, allocation
capacity or panic results from triples. Use one GcEntity declaration
for breaks and recording when generating a common sibling. Use the
original declaration once in the flat join. The shared break transfer
and retained values below remain open. The read-only snapshot does
not commit owner, deadline or reader changes.

### History

Use capture for immutable roots, resourceedit for the first ordinary
write and seal for the resolved Blob. Bind the input tick to the
producer token before queue publication. Retain clone and destructor
completions separately from the token. Ledger needs a distinct
registered Vec of u32 with a fallible disposal path. It cannot
borrow Table's float codec. Use the segmented Outbox contract
above, and leave migrations and load_ready under the selected
registration. Drift, Bell and order copies need explicit setup,
tick, presentation and permutation bindings in the new catalog.

### Integration

Keep numbers, track and shader in the production manifest. Include
one generated Core ABI in the final overlay. Use adapter() from
integration/oracle/adapter/overlay.py for the number macro through
its last invocation, with the K-built track.wgsl constant. The
standalone Integration run stays in the combined check. Joining
the overlay into the lead adapter is separate work. The twelve
test catalog IDs are local. I accept a separate game catalog
with the concrete operation key, ordered list identities and cue
counts. Equal lists never select a game's behavior. Preserve the
five-list Drift, two-list Ship and one-list Orbit arrangements.

### Looks

I accept the request for a retained publication table keyed by
game, static name and immutable value identity. Register static
names before reserving a sealed extent. Allow late use of a
registered name. Pin bytes, shape callback and refusal through
log reads and proof clones. The projection uses a value handle.
Borrow the old name before retirement and the new value after
commit. Preserve the checked serial limit of the original Looks
publisher. A producer which can exceed it must refuse before the
wrapping step. Keep typed clone, equality and release with their
original callbacks including unwind.

### Saves

Use sections for the u64 cursor across independent section loans.
Keep the directory pinned and compact destinations distinct. Use
adopted for gc_adopt_load, gc_adopt_take and gc_adopt_change
with the candidate and report bank. A caller still runs the
game-specific loader. Retain the original sealed revision and
digest through commit. Give computed Blob a registration carrying
its setup argument and fill byte. These cannot be inferred from
the callback. I accept typed route, constructor, install and
default bindings alongside the existing preparation plan.
Worldbatch now installs declared rows into reserved pages.
The live allocator, typed Kind constructor, identity-preserving
shared fields and migration callbacks still need their own owners.
Use the Events slice work for the held and primary prefixes.

### Schema

Use gc_worldbatch_stage for declared Fighter and Pack row bytes
and gc_worldbatch_commit for the typed page transaction. Keep
the retained shared fields and captured simulation with the same
allocator. Keep the evolution reader separate. The resource
directory and native column facts need distinct registration
keys. Rust TypeId and executable glue cannot come from a saved
shape. I accept the outside source-site request. Retain the first
location in the current bank and resolve it before recycling the
previous bank. Supply a source-map loan to the diagnostic. Use
the retained comparison operation requested under Tools for
ResourceNested. The metadata lookup still needs authored defaults.
Use the checked data_module projection for private GDReader names.

### Tools

Keep the flat selection and value results local. I accept an
order trial pair with independent simulation roots, a permutation
on the private copy and cleanup on every exit. Keep script dispatch
under the selected registration. Use parsed and sections to lend
the two selected ranges. The paged comparator must resolve the
registered body and read the two retained versions directly.
Use effective for primary and fallback stamps. The chronological
site, size and before/after loan requests are in NEEDS.md.
I accept the live owner and mark request for Why, preserving
duplicate track order and the actual outbox and queued events.
Keep warning text and location loans with their typed owner.

### Tree

Removed hier.rs from the derive request. Keep the current Links
and WorldMatrix codecs. The Store page loan, saved shape plan,
About forms and host builder, and refused flag position are
assigned to their providers in NEEDS.md. Keep the error offset
separate from the consumed position. I accept the request for
a checked retired-shape traversal using the base skip semantics.
Do not use the ordinary count check for a retired sequence.
Keep the direct graph projection internal until a checked public
entry is available. Preserve the codec timing result.

### Views

Use gc_stream_begin, gc_stream_append and gc_stream_seal in
scopeloans for segmented captures. A preview stays independent
of a live pass. Use the same retained breaks owner for Frames,
Views and World, separate from the hierarchy request queue.
I accept an all-pages transfer with final commit after the last
loan. A short transfer must leave every live break in place.
Use held for the completed LookRows loan, listing and lookdecode
for registered bodies, and rigslot for the existing closed rig
cases. Keep the camera after a completed step on overlay retry.
Arbitrary game factories, typed mutable slots, bake callbacks
and equality with side effects stay bound to the producer.
The owner banks, pins and publication point are shared with
Frames. Keep detached staging independent until commit.

## Tree interpolation replay after the Game Math tie change

### Tree

The combined run at 4fbbad378b reached tree/oracle/run.py line
57 and stopped before the two Lean checks. I repeated the vendor
comparison at 657af75642. There is one mismatch.

    AssertionError: tree/vendor/game/math/shader_fns.lsrk
    tree/vendor/game/math/shader_fns.lsrk ../math/shader_fns.lsrk differ: byte 565, line 19

Refresh that file verbatim from game/math/shader_fns.lsrk. Keep
the byte comparison and rerun Tree with the updated dependency.
I tried this in a scratch copy. Both versions of math_cases.between
produce the same 3,805 bytes across the three interpolation paths.
The changed min and max tie handling lies outside those paths.

### Schema, Content, History, Saves and World

Use gc_resbind_add and gc_resbind_seal in shared/resbind.lsrk
for resource registration. Call gc_resbind_find with the full
schema and list key before selecting a reader or resolving an
About child. gc_resbind_shape and gc_resbind_about distinguish
the two Blob declarations and Ledger from the earlier three
bindings. The table carries the content bit, page callback
ordinal and disposal behavior for each slot. See [the body
numbers](EXPORTS.md#registration-by-list-and-local-resource-ordinal).
Keep the concrete Ledger destructor on its original path. This
publication covers the five declarations listed there.

### Integration, History, Schema and World

Use gc_gamecatalog_register and gc_gamecatalog_list from
shared/gamecatalog.lsrk for the twelve concrete suite games
and Drift. See [the catalog](EXPORTS.md#integration-game-registration)
for type paths and operation keys. Pass the game key from
the compiled declaration. Keep the numeric fixture ordinals
local to Integration. Each entry supplies the concrete Args
key and separate setup, tick, present and view keys. Resolve
these against the registered operations, including defaults.
Narrow sets 64 rows per page. The remaining games use 512.
Keep the permutation binding with the order trial. No setup
or tick result is implied by a successful lookup.

### Physics 3D and World

Use shared/spatial.lsrk with shared/spatial_ops.lsrk for the
generation-checked component, parent and resource loans. Keep one
spare image per World. Propagate on the candidate and call
gc_spatial_finish on every outcome. The accepted image carries the
new revision. A rejected candidate cannot advance it. The full
[World contract](EXPORTS.md#world-entity-and-transform-for-gamephysics3d)
includes the ordinary and sealed resource digest conventions.

### Looks, Frames, Views and History

shared/pubvalue.lsrk retains the declaration, encoded value and
refusal path for a published name. Hold the key for each additional
owner including a proof copy. The game and generation checks remain
in force after the simulation releases its own claim.

### Saves, Archives and Integration

shared/stepbind.lsrk resolves typed migration bodies 3 through 7
and the derived default writers exercised by save_evolution_017.
The operation keys in gc_paths_add stay stable. Check the returned
code before committing bytes or advancing to the next step.

### Physics 3D and World

Use shared/activity.lsrk for the revision window, deleted slots
and targeted rows. Reopening takes the repaired store baseline.
Reapply saved edits separately. A failed attempt retains them for
the next ticket. [Marks](EXPORTS.md#revision-and-enginemarks-for-gamephysics3d)
lists the cursor, identity and release rules.

### Physics 3D registration

Use shared/enginework.lsrk for the spatial and optional window
capabilities. A successful take empties the registration until
return. Include the return in each failure continuation. The
physics code owns the solver and window arenas, their contents,
and destruction after retirement.
