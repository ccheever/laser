# Game core port evidence

## Shared contracts

[observed] The two shared guard tests passed Pilot, native -O3 and
ASan/UBSan. The initial native join verified 7/7 Lean sites. Pure type
files without a function returned `K: expected a nonempty function or
block`. A span guard and a checked phase constructor now exercise the
types. K rejected `ConfirmAhead(through: u64, now: u64)` with
`expected one fieldless variant per line` (see lane BLOCKERS.md).
Fieldless tags and owner-relative detail rows stay in K. Nothing
verifies the payload selected by an arbitrary caller. Keep these records
inside the joined implementation. The store's Entity and the math pose
fields are local value projections. They do not port those providers.
Record declarations alone earn no behavior coverage.

[observed] The offline locked debug control first failed registration
with `error: Bun 1.3.14 is older than the pinned Bun 1.4.5`
(558 suite passes, 1 failure, 17 ignored). Prepending the installed
pinned binary fixed it. The entire rerun passed 887 including 74
doctests, with 19 ignored. This is reference evidence only.
Rustdoc warned about Sim::first_difference and private InHierarchy links.

## Baseline rule

Use the shipping Rust release with overflow checking and K -O3 with Lean
and no float contraction on this host. Compare the same addressed draws
and compact sections, validate every result before timing, retain a
second Rust run as a noise control, rotate order, exclude warmup and
report paired medians and the middle half. Collect process peak RSS and
describe ownership of input, output and scratch. A leaf timing cannot
establish an integrated simulation result or justify replacing Rust.

## Numeric roll slice

[observed] The first join passed four three-arm tests, including both
Garden cases. The native and Wasm builds each approved 14/14 Lean sites.
2,160 outputs agreed with Rust Sim.edit and World.roll_n_at across four
seeds. Four single-source mutations failed individual K tests. A clock
substitution reproduces the delayed event failure. The direct K fixture
maintains the Drawn sequence in an arena and checks allocation results.
It exercises no arbitrary game registration. The real Sim runs in the
oracle. K borrows the clock and retains no state between rolls.

## Addressed chance

[observed] The widened join passed seven three-arm tests and rejected
14 single edits. Lean approved all 24 library sites on each target.
The comparison covers 2,160 garden addresses, 16,384 seeded addresses
and the id. It checks both key words, every result and the status on
native64 and wasm32. Native K also agrees with Rust str validation on
131,072 two-byte name and purpose inputs. The oracle uses the stock
RollKey implementations and supplies the returned words back to the
public World method as a custom RollKey. Invalid strings have no Rust
str equivalent. K rejects the purpose first, then a selected text key.
The id is pinned to the literal hash and checked against both providers.

[observed] Local dependency `base/fnv.lsrk` implements exact-game-data's
fnv1a. Its byte loop and the mix are adapted from examples/game/digest.lsrk.
`base/utf8.lsrk` validates K input in place. The join avoids crossing a
module boundary with a record. External code calls a checked export
through the generated binding. The fixture injects the bad tick only
in tests. No production Rust is linked into the K library.

[observed] In [the first chance sample](oracle/base/roll.csv) one million
numeric calls with purpose growth took median 11.691 ms in World.roll_n_at
and 7.897 ms via the generated K binding. Paired change −32.44% (quartiles
−32.81%, −32.15%). Repeat Rust −0.02%. All median process peaks were
2,304 KiB. No per-draw heap storage. This measures a specialized K entry
with the purpose literal in its body against the public Rust method.
Inlining, constant propagation, ABI costs and World access may differ.
The measurements include neither simulation setup time nor a full game.
They do not establish replacement parity.

## Transition to recorded replay

[observed] At the ede7efbc integration snapshot, game/data provides
gd_fnv1a and gd_utf8. Vendored text and digest replace both local
implementations. Earlier timing and verification numbers describe
the previous join. Keep their source revision fbc43a51 for comparison.

[observed] The reference harvest runs all default test binaries with
three input logging calls inserted into a private copy. It records
per-thread order and interns exact repeats of these pure calls only.
No Rust test is edited. A separate program links the untouched release
library and includes the original private save/lz.rs by path to obtain
answers. It checks Invalid's message as well as recording the offset.
Rust source and inputs stay outside the generated K implementation.
The initial vector reader failed to compile with E0599 for
`split_off_first_chunk`. Taking a checked prefix with split_off fixed it.

[observed] The compressor join initially failed with
`Lean certify gate failed on \`lz\` (72 residual site(s)): function 8 failed Lean cutpoint check, function 9 failed Lean cutpoint check, function 10 failed Lean cutpoint check`.
Binding the division before the loop fixed it. The resulting isolated
encoder approved 36/75 sites. The decoder uses forward copying for both
overlapping and disjoint matches. It validates even with no space for
output, so the first malformed offset still wins. The section prefix
stays committed through a failed write. The discarded suffix may have
changed. The next call can reuse it.

[observed] The largest decoded fixture, 1,048,581 bytes, exceeded
`FixedArray[T, N] requires positive integer length N <= 1048576`.
One replay instantiates the same decoder over a K byte arena. It does
not change any operations in the loop. The original slice version runs
on that fixture in Wasm and the adapter. See lane BLOCKERS.md for the
arena and Wasm limitations. The adapter allocates a Vec of K's selected
capacity for returning bytes to Rust. K owns the logical allocation,
hash table, format, validation, rejection and publication. There is no
Rust algorithm fallback. The adapter and reference byte loans must fit
the u32 slice ABI. Portable offsets are independent of host usize.

## Compiler change during replay

[observed] The compiler moved from af0e038d to dc92ac9b during the
first clean check. I stopped its replay (exit 143, `Terminated`) and
started a fresh run. The script now captures the compiler pin immediately
before the first K command after harvesting and checks it again before
writing evidence. Native integer-only record imports do not replace the
join. A public GcEvent with a GcTick field produced
`public record fields require a fixed-width integer`. We also pass
records across the joined source boundaries. No two K files duplicate a
shared declaration.

[observed] Two independent harvests had identical call sets and different
raw file order because process ids affect traversal. The updated harvest
sorts by test name and content hash, keeping each thread's operations in
order. A separate K size admission checks the raw byte count before an
oversized native input would be narrowed to the wire width.

## Bench smoke run

[observed] One invocation of [check.sh bench](oracle/base/bench.csv)
on af0e038d measured the same growth workload as the original sample.
Median Rust 11.925 ms, K 7.921 ms, repeat Rust 11.919 ms. All three
median peaks were 2,304 KiB. Checksum 3377166750727705179 on every
arm. This run predates the compiler rollout. The workload and full raw
pairs are available for the coordinator. No performance gate was applied.

## Trace scope

[observed] The retained vectors cover all 480 calls in the two roll_at
cases, including duplicates and the intentional bad world tick, plus
166 small codec examples. Inputs for this group are harvested after
trait dispatch at the chance fold and at the two private LZ entries.
Selector vectors separately compare the constructors with Rust. Other
test files exercise many additional paths still in Rust. Passing through
the harvested operations does not establish that an entire such file
has been replayed. Keep those test files untouched until their assigned
writer has compared every relevant behavior.

## Replay on dc92ac9b

[observed] The default core test run produced 238 test-thread traces,
1,585,385 roll calls, 60,658 compression calls and 11,956 decode calls.
Of 217,327 distinct input vectors, 209,624 were rolls. The recorder added
584 distinct boundary and seeded block inputs and 1,528 decodes of
compression results. Another 18,545 comparisons included constructed
keys, late and on-time draws and the chance id. Native optimized,
ASan/UBSan and Pilot matched the 237,984 answers in 46 replay tests.
Twelve other tests passed, including the two previously restated
Garden cases and a replay subset for mutation checks. All 29 source
mutations failed tests. The native call boundary additionally checked
both roles for every two-byte string against Rust UTF-8 validation.

[observed] Lean approved 171/245 sites on both library targets. The
74 remaining checks include 48 overflow sites and 26 bounds sites.
Of these, 59 are in section handling and 15 in the vendored data files.
The native test join has 247/335 approved, 88 residual. This verifies
the requested claims under entry assumptions. It does not prove that
every decoded byte is correct. The encoder's 4,096 u32 hash slots use
16 KiB of local storage. The Rust adapter returns an owned Vec. It
zeroes the K-selected capacity up front, unlike Rust's original growable
output. Malformed high-length headers within the decode cap can therefore
cost more backing memory in this experiment. Keep capacity limits at
the K caller and do not infer a production allocation win.

[observed] The [clean run](evidence.json) on dc92ac9b passed 887
unmodified core tests, including 74 doctests, with 19 ignored. The
same adapter passed 16 tests in the real dependent exact-game-drift.
The freestanding Wasm binary matched all 237,984 vectors, including
the largest decode with a slice destination. The adapter replaces the
chance and compact codec bodies and four World roll methods. The other
World and Sim operations remain in Rust. Of the 166 rows in
[coverage.csv](coverage.csv), three are complete and one is partial at
rung 3. No other row earns credit from the integration run.

## Joining parallel groups

[observed] On dc92ac9b [the importer experiment](oracle/imports.py)
checked each of the 49 unchanged record layouts with public visibility
in isolation and a real field read. An initial unused import probe
returned LSR0202 and was discarded. Seventeen layouts passed. GcPhase
remains private to enforce admission. With a public projection of the
five plain chance records, all four chance tests passed using a sibling
module. The native roll and address replays now import those declarations.
No second copy is maintained. The source of truth stays frozen.

[observed] Even the single-record two-module probe failed explicit
target builds with `--target requires a standalone K or Beam source file`.
LSR0203 also ruled out record inputs and results crossing modules.
See lane BLOCKERS.md for the other reduced cases. The joined production
library without test-only growth code built from outside the checkout
with RUST_TREE unset. Both targets approved 169/243 sites with 74 residual
checks in the eight-source join. This is the first merge at c1d03708,
before additional group implementations.

[observed] The first combined run after c1d03708 passed the eight-source
production build, the full lead check including all 237,984 answers per
arm, 29 mutations and the integrated Rust suites. The earlier receipt
reported the default rustc 1.93.1 from the scratch working directory.
That toolchain could not link the game library (E0514). The workspace
actually builds with rustc 1.100.1. The updated receipt reads the
version in the workspace. An attempted standalone link with only
release/deps also failed with E0463. Use Cargo's artifact directories
for the procedural macros. No change to the test or measured program.

[observed] The newly available WORKAROUNDS.md warned about duplicate
constants silently overriding one another. The production join now
rejects duplicate declarations with both source locations. No variable
eq_at needles occur in the lead sources.

[observed] The join also guards unbound gc_ and gd_ helper calls. Scratch
probes with duplicate GC_WORLD_SLOT and a missing gc_missing condition
both failed before reaching the compiler. This scan covers these two
prefixes. It cannot catch unknown builtins or all errors in other modules.

[observed] At 4c2a6677 the eleven-source production join passed both
targets, approving 256/493 sites with 237 checks retained. The World
check matched 3,153 events and rejected 43 edits. The base harness
reached 887 passing integrated core tests, 19 ignored, and 16 passing
Drift tests. I edited the adapter script during that run. Bash then
reported the following while reading more of the file.

```text
oracle/adapter/test.sh: line 15: unexpected EOF while looking for matching `"'
```

[observed] Both stored script versions passed bash -n. Running the
remaining Wasm step separately matched 209,624 rolls, 9,815 blocks and
18,545 other calls. No aggregate receipt was issued for that run.
Subsequent checks use a fixed copy so a merge or a script change cannot
alter an active test.

[observed] At a4758abd six new groups joined World. Delivery is the sole
production user of GDReader and its vendored codec and shape. Each of the
29 source files joined once. Both target builds approved 834/1,468
sites and retained 634 checks. The group checks run in manifest order.

[observed] The a4758abd group checks passed for delivery, schema,
pages, events, motion, World and pose. The pages and pose scripts log
a negative run after their clean one. Those are intentional mutations.
The World [observations](world/NOTES.md) give the refusal, rollback,
scratch and resource coverage. The seven-path receipt matched 4,206
events per arm and rejected 89 edits. The base suite runs separately.

[observed] The following production build adds the dense example and
the a4758abd store operations. It joins 36 sources with no Rust tree,
approving 1,013/1,748 sites per target. Native emission reported 732
checks and Lean left 735 residual. Use the verification JSON for site
counts. See [the snapshot](world/vendor/game/SNAPSHOT) for game/store
and game/math. World implements the missing game/store column row hash
and root locally in dense/digest.lsrk using the published game/data
SipHash. It implements the game/core save digest only for the closed
Twins schema. No generic save coverage follows from that example.

[observed] A scratch copy with a duplicate GC_WORLD_HEAD and one
deliberately failing group command exercised the combined runner.
All seven command markers appeared in order. The runner reported
`Checks failed: joined pages` and returned failure before the adapter
or aggregate evidence writer. The unchanged 36-source production build
then passed both targets again. Group logs now separate a command
failure from output generated by a deliberately failing mutation.

[observed] The clean aggregate check at 5c4aae5d succeeded at 09:22
UTC. The 29-source join passed all seven groups, 887 integrated core
tests (19 ignored) and 16 Drift tests. The new adapter used the joined
library for the clock and ordinary resource hashing too. The rung 3
file list remains conservative. The original 237,984 answers per arm,
131,072 extra native admissions and 29 refused base edits all passed.
The World receipt from that run is committed at e853767d. Its successor
adds the dense example and store operations. The 09:20 fetch was up
to date at a4758abd and started a clean 36-source run at 67758244.

[observed] The Hot specialization in world/column.lsrk uses two
exclusive row banks and a per-page directory. It supplies the missing
game/store behavior for one checkpoint and one ten-word Copy type.
World vendored the published a4758abd column_stats.lsrk unchanged.
The audit comparison is test scaffolding. Sim.copy_audit and general
paged maps stay with their assigned groups.

## Compiler change during the 36-source run

[observed] The 09:20 check began on dc92ac9b. After World matched
all four Wasm streams it stopped with `compiler-pin /dev/fd/63 differ:
byte 1, line 1`. The current compiler had become 378c10b8. I stopped
the obsolete base harvest, so the final line was `Checks failed:
world base`. The runner issued no aggregate receipt. The previous
29-source result remains specific to dc92ac9b.

[observed] The silent-results report identifies only unused declarations
in the projected pose math subset for this crate. The new dense math
projection also takes a closed set of dependencies. No leading group
uses a variable eq_at needle. With 378c10b8, all 38 production sources
including the Hot column built without unknown names. Native64 and
wasm32 approved 1,030/1,815 sites, leaving 785 residual. The native
record experiment still accepts 17 of 49 layouts.

[observed] For game/store holds the World guard implementation uses
the published bounded projection from a4758abd. It rewrites arena
accessors to loaned slices for Wasm. The join checks the projection
against the vendored original during the group check. Forty production
sources built with RUST_TREE unset on 378c10b8. Both targets approved
1,115/1,960 sites and left 845 residual.

## Eleven group manifests at ff3c572c

[observed] Delivery, Motion and Pose now cover all their assigned
paths at rung 3 in their individual ledgers. Pose reports one ignored
mid-tick diagnostic that fails on both sides. The aggregate counts
include ten dc92ac9b group receipts and World on 378c10b8. The 09:27
run has no receipt. Its last line is `Checking world`.

[observed] On 378c10b8, the 103-source native and Wasm production
builds approved 4,060/7,566 sites, leaving 3,506 residual. Moving the
three shared reader dependencies into [base/data.join](base/data.join)
preserved the joined source byte for byte. Delivery and Events still
use local manifest entries when built alone. A base/join addition
would duplicate their declarations in those builds. The new extension
is shared only by builds that need the additional data operations.
All 49 shared record probes gave the same results on this pin.

[observed] Delivery passed its 23 initial replay tests, 129,318 folds,
Wasm and 49 mutants before the first new adapter build stopped with
``error[E0425]: cannot find function `gc_resource_digest` in module
`crate::gc``` and the same error for gc_world_tick, gc_world_hz and
gc_world_dt. The lead overlay assumed every caller supplied libjoined.a.
Delivery supplies libgc.a. The root runner now requests --joined and
keeps those extra four calls specific to the combined production build.

[observed] World now implements the missing game/store sort for a
dense development walk in [dense/order.lsrk](world/dense/order.lsrk).
The page and row comparison is the unchanged store/query/mask.lsrk.
K owns ordering and the temporary banks in a caller loan. The count
observer and its limits are in [the World notes](world/NOTES.md).
The 35 traces matched 244 tick folds and all 18 mutations failed tests.
This provides no general order script or sort work accounting.

[observed] The first scratch bridge preserved the original trait,
typed Rust payloads, histories, formatted diagnostics and refusal text.
Nine tests selected by the scratch filter passed with one ignored.
The follow-up exports the required metadata size from K. The full
group check now links the base and World library and runs both original
Rust packages. Keep the preceding receipt until those runs pass. Each
ticket, epoch, first-use decision, retry and mismatch key is selected
by K. The callback and ownership of the arbitrary typed S stay in Rust.
The extra host token table and metadata loan have no measured cost yet.

[observed] The 103-source Pages run passed 54 Rust tests, 672 Wasm
edits, 25 three-arm tests and its initial mutations before numeric.rs
reported Rust E0463 for exact_game_core. The saved Pages dependency
path identified d3bb236c3dc068fb (debuginfo 2). The top-level
libexact_game_core.rlib had the same inode as 4cebd7e7b9c95802,
built by a simultaneous standalone World check (debuginfo 0).
The combined runner now isolates Cargo artifacts by run. Its groups
still share the cache in sequence. This consumes more build space.

[observed] Replaying the Delivery adapter stage against the original
libgc.a passed the 887 default core and 16 Drift tests. The 15
additional cue, hash and roll fixture cases passed with native trace
equality. Schema passed 151 three-arm tests, Wasm, 120 refused edits
and 887 core and 16 Drift tests. Neither result converts the failed
combined run into a passing receipt.

[observed] The exact Pages numeric probe, retried with the archives
identified by Cargo's saved metadata, passed all 34,815 operations
and the signed boundary round trip on 378c10b8. This isolates the
failure to library selection. The first failed run skipped the
following store and adapter steps in Pages. A complete combined
rerun is still needed.

[observed] The two-call plan for Resources::hash leaves typed data in
the application. K can reuse a sealed or cached digest without borrowing
that data. An absent paged value returns to the planner without the
page callback. The actual byte path calls the existing K digest. The
new recorder covers 194 actions, including the rehash fault at both
content sizes, and 16 rejected mutations. See [World](world/NOTES.md)
for the distinction between supplied callback results and byte hashing.

[observed] At 72514729b the 106-source production join passed with
RUST_TREE unset. Native and freestanding Wasm each approved 4,087 of
7,630 Lean sites, leaving 3,543 residual. This measurement predates
the resource restore work. The 54 automatic edits of hash_plan.lsrk
included one equivalent survivor, explained in the [World
list](world/mutation-survivors.tsv). The automatic tool cannot by
itself distinguish a compiler rejection from a behavioral failure.

[observed] Resource checkpoint traces cover five original cases and
one seed. The 33 captures and 35 restore lists agree on all three K
test arms and Wasm, including all 42 deferred references. Four tests
passed and 19 targeted mutations failed. The new adapter supplies
identity tokens only while both owners are pinned. K compacts a loan
of five words per resource into ordered writes of four words per changed
slot. The temporary host Vec adds an allocation on nonempty worlds.
K chooses the writes, marks and digest options. Rust still owns type
erasure, the Rc lifetimes and invoking destructors. Integration of this
version needs a new check.

[observed] The first small map replay calls the existing Pages
numeric implementation. Its two tests compare old values, iteration
and release as well as contents. All 242 operations matched in three
arms and Wasm. Twelve mutations changed results on Wasm. No interpreter
for Rust unsafe code was involved. The [World notes](world/NOTES.md)
describe the remaining miri.rs scope.

[observed] Saved column selection is separate from decoding. The new
selector finds physical slots in a sorted id directory, rejects an
engine writer, and handles the default and custom schemas in 92 Rust
observations. Two tests passed all three arms, Wasm matched and 11
edits failed tests. The bridge adds one lazy metadata allocation to
the immutable Rust schema on the first staged write. A registered
payload still uses its real Rust decoder and store. Full integration
of these additions is pending.

## Seventeen group directories at d45a2a5d3

[observed] The earlier 108-source join on 378c10b8 passed native and
freestanding Wasm with 4,100 of 7,666 sites approved per target. The
next merge adds two runnable groups and four planning directories.
Reader, codec and shape appear once. The record probe still accepts
17 of 49 layouts. The shared file digest has not changed.

[observed] The first ledger refresh stopped at the Pose file
hier/affine.rs. All 166 Rust files at fa6a2bcc end in a newline and
each wc -l value is one below the corresponding brief count. Pose,
Queue, Views and Archives used these newline counts throughout.
The aggregate checks for a uniform convention within each group and
can verify all lengths directly with RUST_TREE. Views names the Exact3
pin rust. Planning-only groups must have only untouched rows and no
check.sh until they include evidence. None receives a nonzero rung.

[observed] Verification of the 112-source production join stopped at
tree/batch.lsrk:114 with LSR0105, expected u64 and found GcPoseCount.
A second caller in tree/frames.lsrk:57 converted the entire record.
In a disposable joined source I checked the batch overflow flag before
using count and projected count for the zero-based frame charge.
Both targets verified on 378c10b8 with 4,213 of 7,831 sites approved
and 3,618 residual. Both release builds passed, with 504,604 Wasm
bytes. The group owns these changes. No test or coverage claim uses
the scratch build. The new diagnostic helper mapped the failed JSON
back to the correct path and line in the manifest.

[observed] The registered write bridge at 68cf10553 switches Rust
Slot from two independent mark and hash cells to a single generated
GcResourceStamp. K chooses when to copy on first write and when to
publish relative to release, including the deliberate early-drop
control. A focused 28-test native adapter run and a 151-event Rust
replay in four three-arm tests and Wasm passed. The replacement test
caught the real destructor panic and checked the next cache lookup.
Sixteen targeted mutations failed. The additional kmutate pass
refused 40 of 41 and accepted an unused argument change documented
in world/mutation-survivors.tsv. The full root rerun is outstanding.

[observed] World now uses gs_listed_slot from game/store at 887c49379.
The [vendored excerpt](world/vendor/game/store/base/listed_slot.lsrk)
copies that function with its declaration and contract unchanged.
The rest of base/component.lsrk includes an unrelated entity codec.
The new K resource directory uses a slot for content membership and
a type id for paged callbacks, preserving registration order. The
adapter builds two temporary vectors of widened numbers at construction
and retains one list/base vector per Resources instance. Rust retains
typed names and callbacks. The original content allocation tests passed
in a focused integrated run. The cost of those extra arrays is unmeasured.

[observed] Five Rust fixtures including the seed gave 23 bindings and
75 slot queries. Three three-arm tests and Wasm matched, with 13
targeted changes refused. The focused runtime adapter passed 18 paged
and scratch tests (one ignore), 21 content tests and three seeded cases.
Lean approved 670/1,229 sites for the World library on both targets.
The complete crate and Drift run remains pending.

## Merge 57ddbe47c

[observed] The lead launched a clean 118-source check on 378c10b8.
The native import experiment still accepts 17 of 49 shared records.
The production verification stopped at tree/batch.lsrk:114:4 with
LSR0105, expected u64 and found GcPoseCount. The generated offset moved
to line 11624. The prelude and two new sequence sources introduce
no duplicate declarations. The independent checks still run after
this failure. The seven-group combined receipt remains historical.

[observed] The new Pages receipt withdraws eleven rung 3 claims. Its
development suite reports Bun 1.4.2 below 1.4.5 in the registration
test. Release reports zero copies against 16 at cow_paging_020.rs:101
on the integrated build, also reproduced on stock Rust by Pages.
These results lower the aggregate to 39 highest-rung-3 rows.

[observed] The test-only [owned row model](world/owned.lsrk) matched
372 events on the 378c10b8 compiler. All three native tests passed,
the Wasm loop matched, and 19 targeted edits failed. The Rust observer
retains a pointer comparison as a boolean while both rows are live.
The replay compares row locations after detach and accounts for every
cloned or inserted value through either explicit removal or final
release. This bounded case uses 4 KiB of payload pages and 36 bytes
of metadata. Allocation behavior for longer strings, unbounded stores
and general Rust destructors is outside the experiment. No production
join changes. The miri.rs row stays partial.

[observed] The new [scratch proof driver](world/proof.lsrk) takes
six u64 words and requests each action from the caller. Rust keeps
the histories, callback bodies and unwind guards. K now controls the
order of capture, reset, stepping and hashing, the first divergent
tick and the release of both shadows. The fixed trace is 509 events
across 14 proof calls, including two empty calls and seven mismatches.
Both three-arm tests and the Wasm replay passed. Twenty-one targeted
mutations failed tests. The integrated adapter passed 19 focused
tests, one ignored. This is a new round trip for each operation and a
48-byte control loan. Its cost has not been measured. The full World
receipt predates this change.

[observed] The new [liveness projection](world/liveness.lsrk) supplies
Pages with tagged generations. The EntityMap test joins the two actual
owners. It compares all 104 operations on the original reused-index
case and five generated worlds. Seven tests passed all native arms.
Wasm matched the bytes, digests and removals. Each map load is separate
from the live map, and all K pages return to the pool. The original
test still relies on the Rust Sim to verify the whole save.

[observed] All ten EntityMap edits failed a K test. In particular,
comparing just the live bit retained a stale key, and omitting the
out-of-range branch admitted an invalid index.

[observed] Three existing K operations in [boundary.lsrk](world/boundary.lsrk)
now have generated native entry points. The edit parameter passes
GcBoundary by exclusive reference. The adapter lends a per-schema hook
presence table on each request. The no-hook fast path stays unchanged.
The previous resource trace still passes five three-arm tests. The
World library built on both targets with 697/1,262 sites approved
on Wasm. The hook table costs a byte per capability plus the vector
header and its lazy initialization cell. Rust owns typed access,
store freezing, payload execution and propagation of a panic.

[observed] The boundary adapter passed 19 tests with one upstream
ignore. Each of the three original boundary cases ran. The write
refusal preserved its panic text and the armed destructor observed
zero releases during unwind. These tests run against the World
library by itself. The 120-source root build on 378c10b8 still fails
at tree/batch.lsrk:114:4 with LSR0105, expected u64 and found GcPoseCount.

[observed] A capability can expose effects through as_any.
Precomputing the type table visits entries that Rust never visits.
The [K search](world/capabilities.lsrk) therefore asks for one
comparison at a time and stops on the first match. A writer uses
shared probes before the final exclusive downcast. Rust retains
the typed objects, downcasts and panic. The registration count
must fit u32. Four cases gave 102 searches with 62 misses.
The isolated adapter emitted the same probe and access sequence,
including repeated types. The library compiled for native and
Wasm with 698 of 1,264 sites approved on Wasm.

[observed] The [resource word](world/access.lsrk) adds eight bytes to
each typed slot. The K open and close transitions serve the bounded
Counter pool and the typed adapter. The backing RefCell still protects
Rust references and reports conflicts with non-game borrows. Reading
takes one K call, writing two including a preflight before slot lookup.
Each successful guard makes a final K call on release. The world
restriction takes precedence even for an unregistered resource. On
2f0700f0 the focused World build produced 87,217 Wasm bytes, 697
of 1,264 sites approved. Unwinding two shared readers then a writer
left the last value visible and allowed another writer to enter.

[observed] On 2f0700f0 the layout probe still admitted 17 of 49
records. A Tick passed to and returned from a second module now
passed a native three-arm test and both explicit target builds.
Each consumer imports the type directly. The shared source hash
stayed fixed. The [base replay](oracle/base/replay.py) now uses six
shared layouts including GcBlockResult. The initial block check
reported LSR0102 for GC_BLOCK_OK, GC_BLOCK_RAW, GC_BLOCK_INVALID
and GC_BLOCK_FULL. Projecting the four original constants alongside
the type import fixed it. One Rust roll, three block vectors and all
18,545 supplementary addresses passed across five three-arm tests.
The first 8,903-address consumer also built on Wasm with 118 of 161
sites approved. Its calls to gc_draw now return a record across
files. The full crate still needs a join for 32 other layouts and
sums. See [the build instructions](PLAN.md#native-imports-and-portable-builds).

[observed] Merge 9a723f226 replaced the two stale Tree composition
callers. On 2f0700f0 the 143-source join verified with Lean on both
targets, approving 4,875 of 8,973 sites on each. There are 17 group
checks. The aggregate derives its counts from the plan and the
authoritative group rows. Removing coverage.csv from a scratch copy
reproduced both the combined source and the 166 rows byte for byte.
Archives calls its second rung differential. Its receipt records
three tests, 32 recorded observations, 177 Wasm prefix cases and
four mutations. The initial ledger reader rejected that alternate
key. The new reader checks all four counts and the replay command.
Motion's six claims now use rung 1. The combined check is pending.

[observed] The retained difference adapter supplies two opaque
identities pinned by the live borrows, plus a 13-byte stack loan.
K compares the identities and writes the two presence labels when
exactly one resource is set. No backing pointer enters the trace.
The original typed callback still produces the field path and the
value-specific text for distinct present rows. The comparison
replay approved 21/23 sites on Wasm. The full isolated World build
approved 703/1,270 and emitted 87,413 bytes of Wasm. The integrated
subset passed 19 tests with one upstream ignore and the added
comparison test. The complete World and group suites are pending.

[observed] The 144-source build on 2f0700f0 approved 4,881 of 8,979
sites on both targets and emitted 575,127 Wasm bytes. At 11:58 UTC
origin/port/exact3 still pointed to 9a723f226. The isolated base
replay matched 209,624 distinct roll inputs in 17 batches, 9,815
block inputs in 26 batches and 18,545 addresses in three batches.

[observed] The setup for the first miri.rs test supplies one frame
to the [Drift replay](world/oracle/drift). The single parent, its
checkpoint and both forks fit in twelve pages. Their three-entry
directories take 48 bytes and the body words take 12,288 bytes.
The wide page holds the live prefix in a separate 2,400 bytes. A
short pool leaves the page shared and refuses the write. The
recorder adds eleven more frames of expected results. Each has
150 bodies. Both the schedule and the exhaustion test passed the
three native arms. Wasm approved 197 of 300 sites and matched the
trace. The test uses [game/math turn](world/oracle/vendor/turn.lsrk)
from 2ecdccd96 unchanged, with the three required records from its
types file and [the upstream license](world/oracle/vendor/libm-LICENSE.txt).
The recorder still uses Rust setup, hashes, save bytes and load.

[observed] The [Transform replay](world/oracle/transform) compared 360
public operations on a single 32-slot World. All six stale inserts
unwound in Rust and returned zero in K. The probe checked the replacement
entity's row after each stale read and take. The K cursor returned all
83 expected handles and their 830 raw words, with six end markers.
Two three-arm tests passed. Wasm approved 111 of 255 sites. All 14
targeted edits failed a test. The complete generic Store, revision
clock and dynamic guards remain outside this specialization.

[observed] The 11:38 UTC combined run completed Delivery on 2f0700f0.
Its group check passed 51 K tests, 129,318 Wasm folds and 55 mutations.
The adapter passed 887 core cases with 19 ignored, 16 Drift tests,
27 runtime comparisons and the extra 15 integrated fixture cases.
The next group is Schema.

[observed] The new [combined adapter](oracle/adapter/test.sh) first
installs the base and World overlay. The Delivery overlay then replaces
the outbox on the same core. Runtime and declaration paths use the
group's own separate names helper. The 144-source joined archive
passed its 27 comparisons and a direct rustc test of staging,
lending, boundary hooks, scratch, proof and cue behavior. That run
passed 24 cases with two upstream ignores. The focused run leaves the
full crate receipt unchanged.

[observed] Running the same combined probe as a Cargo example also
passed all 27 comparisons. With the Schema overlay applied first,
the direct rustc harness included the unmodified declarations tests
from the core suite. The 144-source archive passed the 27 comparisons
and 29 tests with three upstream ignores. Schema creates the scratch
tree, registration and engine bridges. The lead changes the archive
name and generated ABI path and attaches World's per-schema caches.
Delivery follows. Only the root check has all three groups. The
standalone group checks keep their separate build and attribution.

[observed] On 2f0700f0 the independent base check using the 11:36
World snapshot passed the unmodified core suite before and after the
replacement, 887 tests with 19 ignored each time. Drift passed 16.
The comparison ran 46 replay batches and 12 other three-arm tests.
All 29 targeted edits failed. The native oracle also checked 131,072
two-byte text admissions. Wasm matched all 237,984 inputs. This run
precedes the combined Schema and Delivery adapters.

[observed] After aa1a78cb3 the 17 group ledgers plus the 12 pending
rows give exactly 166 distinct paths. Directly comparing status and
rung on every row to the generated report found no differences.
Six groups use historical 378c10b8 receipts. Eleven use 2f0700f0.
The combined run has yet to confirm those receipts on one pin.

[observed] Merge aa1a78cb3 supplied 172 sources for the combined
production build at 0d92ac9e1. Lean approved 5,959 of 10,838 sites
on each target with 4,879 residual. Wasm size was 713,396 bytes.
The 11:38 run completed Schema including the 178 replay tests on
native and Wasm, 134 mutations, the 887 core and 16 Drift tests
and its separate Camp replay. The combined run advanced to Pages.

[observed] The [fallback driver](world/oracle/fallback) reads 4,095
handles from the first observed frame of dense.rs. Slot 1,101 was
reused with generation one. The child at 589 references 588. K
matches all 16,380 ten-word WorldPose results using the production
Pose functions. The second driver joins World Copy with Tree's
propagation decision. A checkpoint forced 8 and 64 copies on
4,096 and 32,768 marks respectively. Only the seeded walk visited
4,096 roots. The original Rust tests passed all three cases.
Four pose batches and one cost test passed three arms and Wasm.
The two Wasm builds approved 427/511 and 66/166 sites.

[observed] The [guarded Transform operation](world/transform_guard.lsrk)
uses the same hold stack and serial as the Anchor replay. A further
16 bytes per row records the ticket that last touched it and the
mark that ticket took. The differential reads the Rust revision after
both guards drop. Its 293 events include two guard acquisitions,
four conflict probes, three writes, two drops and one revision check
per round, plus five creation events. Two native three-arm tests
passed. Wasm approved 225 of 451 sites and all 14 targeted changes
failed tests. This is a fixed Transform column with a local clock.
The generic Store remains responsible for marks in the Rust game.

[observed] The 11:33 World snapshot passed at 12:34 UTC. Reassembling
the base and World manifests at b4e08f0b1 reproduced its library byte
for byte. The new group receipt promotes four aggregate rows from
rung 2 to 3, giving 46 at rung 2 and 103 at rung 3. Five groups
retain 378c10b8 receipts. Twelve now use 2f0700f0. The independent
Pages adapter failed on duplicate text exports in Core and Store.
See [the exact symbols](LEAD-NOTES.md#pages-linker-failure-on-2f0700f0).

[observed] The 173-source join at 2f09adfe2 built for native64 and
wasm32 with 5,980 of 10,876 sites approved and 4,896 residual on
each. The separate [watch and panic control](world/oracle/interrupt/replay.lsrk)
compared the Count change stream and pre-panic and reopened hashes
in two layouts. Native and Wasm matched both and detected the
missing-event seed. The 12-row case passed both three-arm tests.
Wasm rejected all 14 compiled mutations. K has a poison state and
separate retained backing. Rust owns unwinding and formats the reason.

[observed] [Dense readers](world/dense/readers.lsrk) tracked both
loop writes and slot reuse. The Rust observer retained all original
comparisons. It emitted 4,663,448 bytes of text covering 162 pairs
of frames. The K check compares seven ordered lists, two work counts
and six presentation fields per frame. Native and Wasm matched
the four 40-tick runs and refused both last-row omissions. Pilot,
native and sanitizer agreed in the 1 and 12-row games. All 16 edits
were rejected. General hierarchy, presentation and rendering remain
separate. [The observer](world/oracle/readers/observe.py) records
the text under scratch and the repository retains its digest.

[observed] [World checkpoint replay](world/oracle/checkpoints/replay.lsrk)
holds private copies of the closed game's rows and allocator.
Native and Wasm matched 1,959 hashes including 151 repeats and
the first divergent tick in four fault streams. Pilot ran the
eight-tick schedule and both seeds. The twelve targeted edits
failed comparisons. The unmodified Rust simulations save and load
halfway. The K replay keeps its state at that boundary, so this
result covers retention and restoration only.

[observed] At faa7a4cae the 175-source production join passed both
targets on 2f0700f0. Lean approved 6,007 of 10,954 sites and left
4,947 residual. Wasm measured 718,240 bytes. The earlier 11:58
snapshot reproduced the Pages duplicate export failure from 11:38.
Events passed in the first run with 967 admissions, 1,115 tests and
38 mutation refusals. The group receipts and the combined runs
remain separate.

[observed] The [block generator](oracle/base/generated.rs) first
offered 72,000 bytes for a 131,252-byte output. K requested the full
size and returned status 3 on the short loan. The corrected backing
allows four maximal generated sequences plus the literal tail.
On seed 0x827d3b164c8fa031, K and unmodified Rust agreed on 389,128
successful decodes, 659,448 refusals, 327,561 compressed outputs
and 721,015 raw selections. The name and purpose stream contained
425,264 valid and 623,312 invalid strings. The native comparisons
include K admission and named and numbered draws against RollKey
and the public World. These are additional native checks.

[observed] The 175-source join and the new standalone World archive
each passed 23 [adapter controls](oracle/adapter/bypass.rs) with
one existing ignore. All 37 early returns at the generated Rust
bindings failed the selected test in each configuration. The
older 11:33 World archive lacks gc_resource_difference. Trying
the new audit on it failed before compiling the tests.
The current World and joined archives both export that operation.

[observed] After the new Transform guard control, the second
automatic sweep refused all 124 edits with no timeout. The first
sweep had 20 survivors among those 124.

[observed] The [generated World staging comparison](world/oracle/generated/rows.rs)
calls both status and staging on 1,048,576 inputs each. Both
matched the unmodified Rust game. The accepted 336,227 values
and 524,288 entity slots matched after commit and before reuse.
This covers the built-in Transform and the four returned errors.
The separate staging replay retains the out-of-batch panic.

[observed] Joining the [dense column encoder](world/oracle/checkpoints/wire.lsrk)
with the existing Saves writer and Delivery codec reproduced
all 332,591 Rust bytes on each target. Four three-arm checks
passed. The Wasm replay detected 12 seeded edits, including a
wrong generation stream, an extra Links row and a missing
compression request. The combined encoder approved 440 of 688
sites on each target. Extracting the payload loop into its own
function cleared the initial Lean cutpoint failure in gc_twin_save.
The case covers the six registered columns of this game.

[observed] At f871cbfb9 the independent ledger gives 30 complete,
44 partial, 78 replayed and 14 untouched files. The 166 rows total
55,081 assignment lines and 54,915 newline characters. The lead
and group ledgers have no repeated paths. Two group receipts
still use 378c10b8. The rest use 2f0700f0. Delivery's tighter
outbox claim lowers that file to partial rung 2. Queue and
Archives now report rung 3 across their assignments.

[method] Use Delivery's one MiB initial loan and validate before
retry on a larger compact section. Keep one definition of
gc_delivery_loan in each joined archive. The root check compares
the two copies of the Rust bridge before applying the Delivery
overlay, so a change of binding cannot evade the omission audit.

[observed] The 179-source f871cbfb9 join on 2f0700f0 approved
6,241 of 11,320 sites on each target. Wasm size 743,720 bytes.
The new bridge refused all 37 individual omissions, including
gc_delivery_loan. The control executable passed 23 tests with
one upstream ignore. This is separate from the pending full check.

[observed] The [reload replay](world/oracle/checkpoints/load.lsrk)
uses the Saves reader, Delivery's shape codec and the Store page
table and header checks from adb5a59d7. The two Store files are
vendored unchanged under world/vendor/game/store/base/page.
Recovering into fresh storage filled with all ones detected
stale state. The saved x coordinate selects the Spin slot, so
the reader visits Transform first. Both targets matched 1,824
hashes, including the first after each of 16 loads. The four
small three-arm runs passed. All 12 edits changed an observed
result. Lean approved 624 of 1,087 sites on each target.

[observed] For the [one-row grammar](world/oracle/checkpoints/generate.rs)
at seed 0x4a81d310fa67942e the unmodified Rust Sim::load and the
native K replay agreed on 262,400 accepted hashes and 786,176
refusals. The generator took 13.82 seconds elapsed and 2,304 KiB
maximum resident memory for the paired process. It compares
admission and hash, without claiming public diagnostics. The
closed fixture assumes the six original columns and the original
layout constraints. General loading and migration belong to Saves.

[observed] The integrated [scratch search](world/scratch_search.lsrk)
now requests each TypeId equality in order. It selects an existing
slot or requests construction at the end of the table. The Rust
bridge dropped its separate HashMap. Rust continues to supply
opaque identity, storage, defaults, clear and unwind. Replaying
the 405 requests across ten traces passed on both targets. The
standalone World join approved 762 of 1,416 sites. The adapter
refused 38 single omissions and all six new seeded edits failed.

[observed] After the Delivery codec refresh from f871cbfb9 the
writer comparison again matched all 16 saves on both targets.
The encoder approved 453 of 701 sites and produced 66,665 bytes
of Wasm. All 12 seeded edits failed.

[observed] The [scratch display driver](world/oracle/diagnostics/message.rs)
compared K with the unmodified debug-build ScratchMismatch over
every valid Unicode scalar. All 1,112,064 names matched.
[The escape boundaries](world/vendor/game/data/escape.lsrk) are
unchanged game/data at ef2bbc8de. The host supplies Unicode scalars
and passes complete chunks to the formatter. K selects the names,
formats the tick and writes the punctuation, escapes and explanation.
Both three-arm tests passed and Wasm matched the 1,767-byte trace.
The first two-byte mutation survived the focused replay because
the initial bit was already set in é. Adding ¢, € and 😀 exposed
that edit. All 14 changes now fail the comparison. The World
bridge refused all 39 individual skips. Separately, the automatic
sweep refused all 23 scratch search mutations.

[observed] The 182-source b4eb9f979 build approved 6,268 of
11,366 sites on each target. Wasm size 754,699 bytes. The new
Delivery probe depends on a generated deep-type fixture and on
private access to its scratch example. Using Delivery's own probe
script in a separate target matched 41 public comparisons and
refused all 24 skipped calls. All three overlaid sources returned
to their starting checksums. The lead executable on the same
archive passed 23 tests with one upstream ignore and refused 39
omissions. The two sets of binding names overlap.

[observed] The 11:38 Pose trace hit three ABI traps while testing
the admission-overflow, composition-overflow and debug mutations.
The current Pose replay passed the same data block, 404 roots
and 15,084 packets in a clean Wasm run. Those three changes
returned semantic mismatches 20, 20 and 15 on data vector 0.

[observed] The new [emission comparison](world/oracle/emission/observe.rs)
records setup and tick attempts and repeats them in frozen
boundary callbacks. It matches the actual panic payloads and
the two work counters, including when both the read-only and
undeclared-cue rules apply. Wasm and both three-arm checks passed.
Fourteen edits were refused. The new World join approved 796
of 1,468 sites per target. The separate omission audit passed
24 tests with one upstream ignore, then rejected 40 skipped calls.
The host supplies the schema lookup, typed encoding and effects.

[observed] The 13:58 build at 880a95fb7 joined 183 sources.
Both targets approved 6,275 of 11,373 sites, leaving 5,098 checked
at runtime. Wasm size 755,730 bytes. The first combined run passed
Tree with 90 matching cases and 82 refused changes. Content passed
887 core tests with 19 ignored and 127 scene tests with two ignored.
The full run remains open.

[observed] Resource access failures use the registered name for
immutable content and the Rust type name for a frozen world.
Checking read-only access first changes the diagnostic when both
apply. The [observer](world/oracle/resource_text/observe.rs) recorded
11 public calls including this overlap. Both three-arm checks and
the 1,576-byte Wasm replay matched. Twelve targeted edits and all
44 automatic changes failed. The separate runtime audit passed
25 controls with one upstream ignore and refused 41 omissions.
The standalone World build approved 803 of 1,475 sites per target.

[observed] The [closed-game proof](world/oracle/proof/games.lsrk)
computed 111 simulation hashes from the scratch payloads, Total
and one optional default Transform. The derived Delayed row resets
on load and survives checkpoint open. Its next use can change
Total. Checking the live game against only one of these histories
misses a seeded divergence. All 37 iterations matched Rust with
seven disagreements. The three-arm and Wasm replay rejected 12
targeted changes. In the independent load test the original save
matched all 492 bytes, then all 27 hashes. Two earlier Lean failures
in the nested restore loop cleared after splitting the forward
steps from the rewind and sharing the hash comparison.

[observed] The 184-source 16de8e801 build at 9d7587d8 approved
6,311 of 11,422 sites per target, with 5,111 residual checks.
Wasm size 751,958 bytes. A comparison by function and site kind
with 880a95fb7 found 42 added checks and 29 removed. This spans
both a compiler update and new code. Schema's run budget, row
shape and next value accounted for 29 additions. Two bounds
checks appeared in gc_resource_difference. Local indices alone
left both. Selecting the complete pair of presence labels and
copying at the same index removed both in standalone verification
on native and Wasm. The Rust control, two three-arm tests and
the Wasm replay matched 13 requests. All 12 targeted edits failed.

[observed] All five additional float records imported through a
single provider. A sibling function takes GcVec3, GcQuat, GcSize
and GcInsets and returns GcRect. The caller imported the same
declarations directly. Native three-arm and Wasm tests preserved
the bit patterns for negative zero, the smallest positive f32
subnormal and the largest finite positive f32. Both builds
approved three of three sites. Shared declarations stayed frozen.

[observed] At 9d7587d8 a local Arena[u8] supplies its initialized
prefix as an exclusive slice. The largest captured decode is
1,048,581 bytes, five over the FixedArray ceiling. The previous
test substituted an arena parameter and omitted compression from
the one-record replay driver. Removing the source substitution
let this test use the production decoder and the ordinary block
comparator unchanged. That full record passed on native, ASan/UBSan
and Pilot in 6.04 seconds. A small local arena also built for
freestanding Wasm. A borrowed arena parameter still cannot lend.

[observed] At 3b5476346, Archives withdrew two full autosave claims.
Looks downgraded name work and restarts, and withdrew the spare
model. Views reduced view.rs to rung 1. The strict inventory rejects
the combination of partial, rung zero and an empty path for spare.rs.
I counted it as untouched in a disposable copy for the provisional
table. No group files or validation rules changed. The 166 paths
total 55,081 assigned lines with 4,724 in 25 complete files.

[observed] f6abb2f3d joined 186 files on 9d7587d8. Both Lean
reports had 6,365 approvals and 5,139 residual sites. Wasm size
was 763,107 bytes. Counting residuals by function and site kind
against 16de8e801 gives 41 additions and 13 removals. Ten bounds
checks moved from gc_scratch_char into gc_scratch_utf8. The call
between them added one precondition. gc_resource_difference lost
the two bounds checks seen in the last join. gc_archives_order
accounts for 22 new checks.

[observed] The 11:38 combined run ended with these results.

```text
matched 18545 additional Rust calls via wasm32
matched 209624 rolls and 9815 blocks via wasm32
Checks failed: pages pose reads looks history
```

Twelve groups passed. The old joined adapter passed 887 Core tests
with 19 ignores and 16 Drift tests. The lead base passed 12 three-arm
tests and rejected 29 edits. These tests spanned two compiler
versions. No receipt was promoted. See [the group failures](LEAD-NOTES.md).

[observed] Some checks leave their fresh receipt in a build directory.
The Pose run from the 12:18 snapshot finished at 9d7587d8 while the
checkout retained 2f0700f0. It passed the overflow and debug edits
that the older observer trapped on. The combined collector now keeps
the output of each check in a private receipts directory, requiring
both pins before counting a pass. Tested with the actual new Pose
and earlier World receipts. A stale checkout with no output, two
candidate outputs and a mixed compiler all failed. The ledger kept
the same 166 rows in a separate provisional inventory check.

## World construction

[observed] The list id from the original boundary fixture was
18052942595596331278 under a standalone constructors crate and
10697544448150582793 under bypass::boundary. The adapter test
passed the assertions but failed the byte comparison. Giving the
Rust-only probe the same crate and module name produced identical
keys across all 36 calls. The registered Counter type and the
factory bodies are unchanged. The 20 opens include 13 refusals at
specific slots. Each failure preserved the panic payload.

[observed] Both K tests passed the three arms. Wasm matched the
1,080-byte trace. All 12 targeted mutations failed. The standalone
World library verified 808 of 1,480 sites on each target, leaving
672 residual. Its adapter control passed 26 tests with one ignore.
All 43 omissions failed, including both new construction calls.
The host owns the boxes and invokes constructors. K selects the
keys, callback order, response to failure and initial scalar state.

[observed] The first automatic sweep rejected 57 of 62 changes.
Five survived on the invalid-plan result, malformed declaration
lengths and an acknowledgement after truncating the registration.
Added direct refusal and unchanged-state assertions. A full rerun
rejected 62 of 62 with zero timeouts. To repeat, put construct.lsrk
and oracle/construct/{factories.txt,private.lsrk,replay.lsrk,vectors.py}
in a scratch tree named source, then run

```sh
kmutate source/construct.lsrk --root source --max 700 --jobs 1 --timeout 40 \
  --out audit.tsv --run 'cp oracle/construct/factories.txt . && python3 oracle/construct/vectors.py && "$LASER" test construct_tests.lsrk --target=native64'
```

## Anchor checkpoint and guard observations

[observed] The eight ordinary tests in the Rust guard probe passed.
The original 373 hold observations did not change. At four additional
sites the cached and uncached hashes agreed. The guarded write
produced 1053747100037220597. Replacing the third row changed
16114507544253216627 to 15987499336350717587. Restoring the saved
column and allocator recovered 16114507544253216627.

[observed] The K test passed all three arms. Wasm matched all four
pairs after the replay linked the same canonical float helpers as
the staging digest. The initial incomplete link reported unknown
K function gd_canonical32. These observations cover the owning
game's saved state. They leave the complete Drift save and hash
open. The ordinary Rust test run does not exercise Miri.

## Update 4 inventory at a7ac1f59c

[observed] The two strict individual inventories passed with 166
paths and 55,081 assigned lines or 54,915 newlines. The spare.rs
replay resolves the earlier assertion. Delivery, Content, Frames,
History, Looks and Views now report 9d7587d8. Eleven other receipts
still report 2f0700f0. Both modes count 26 complete, 50 partial,
78 replayed and 12 untouched paths. The combined check still
requires a single compiler for all receipts.

[observed] Comparing git show at cbfeab835 with vendor/game/data
using cmp confirmed the exact text.lsrk and digest.lsrk files.
The newer game/data provider at 49a000de2 expects base_validate,
base_digits and an external GDSip declaration. The frozen provider
is self-contained. Motion, Looks, Pose, Frames, World and Saves
build smaller programs that include one or both files directly.
Updating the provider requires changing those joins together.

[observed] The first eight Anchor mutations reached the required
comparison sites. An invalid K assignment in an attempted nested
single-line conditional stopped the ninth build. Expressing both
restore omissions as truncated loops gave ten compiled Wasm
mismatches at the specified sites on a clean rerun.

[observed] At a7ac1f59c, 190 sources joined on 9d7587d8. Both Lean
targets approved 6,551 of 11,866 sites with 5,315 residual.
The release Wasm file was 777,825 bytes. Neither the independent
build nor a partial combined run earns a new combined receipt.

## Drift checkpoint replay

[observed] The Narrow specialization now generates the initial
positions, rolls and phases from the seed. It compares all 1,800
Body observations. The same schedule compares 12 pairs of cached
and uncached Sim digests at setup, edits, steps, forks, restoration
and the 512-row load. Two tests passed on three arms, Wasm matched
and 30 mutations were refused. The fixed script's seven pending
events include one axis event. No gust has fired by these ticks.

[observed] The uncompressed checkpoint at tick two matched all
4,227 bytes in a separate three-arm test and Wasm replay. The
argument and input parts include the same 21 and 159 bytes produced
by the public Data implementations. Eight Wasm mutations mismatched
inside the expected sections. This fixture uses the ordinary Rust
test runner. The uncompressed comparison alone does not establish
loading or migration coverage.

[observed] The same Drift game produced the stock 3,551-byte
compressed checkpoint. After clearing its Body and Drifter storage,
K read the allocator and sparse runs, expanded Body with the base
decoder and restored the columns into a 512-row page. The tick two
and tick three hashes matched. Two three-arm tests and both Wasm
comparisons passed. Eight byte edits and eight load and continuation
edits reached their intended mismatches. Only the closed fixture's
own checked frame is admitted to this loader.

[observed] The 15:37 UTC fetch kept 49a000de2. The 190-source
build on 9d7587d8 passed on both targets with 6,551 of 11,866
sites approved and 777,825 Wasm bytes. The older 11:58 UTC
combined run completed with twelve of seventeen group checks
passing. Pages, World, Pose, Looks and History failed as recorded
in LEAD-NOTES.md. World saw the compiler switch during its run.

[observed] The World guard replay now covers required reads and
writes. Three native tests passed on all arms. Wasm matched 1,120
bytes for ten refusals from the stock host. A second read keeps
its own ticket. Conflicting writes preserve the conflict and leave
the text loan untouched. Fourteen manual edits failed. The complete
automatic runs refused 18 of 18 edits in missing.lsrk and 13 of 13
in require.lsrk, without a timeout. The isolated World library
verified 825 of 1,501 sites on both targets and left 676 checks.
The native adapter passed 27 tests with one upstream ignore and
rejected all 44 individual bypasses. The release Wasm host keeps
its numeric error path. This is focused evidence pending the next
complete World run.

[observed] The isolated ignored scratch assertion fails at tick
one. Rust names Buffer and Leaking and the assertion expects only
Leaking. The ordinary run passed five original cases and an extra
observer with the original ignore. The explicit run failed its one
assertion. K matched the actual list and complete message on three
arms and Wasm, 207 trace bytes. Eight targeted edits were refused,
including dropping Buffer to return only the apparent cause. This
tests the observed behavior. Exact attribution remains unresolved
upstream.

[observed] The 15:57 UTC merge at 9bf89c814 had no new group
requests. The 192-source build on 9d7587d8 passed on both targets
with 6,568 of 11,887 sites approved, 5,319 residual and 780,848
Wasm bytes. The earlier 12:18 combined snapshot finished with
seven group passes and ten failures. See LEAD-NOTES.md.

[observed] The ordinary traversal of Twins scans live terms in
entity order, including the Heat ordinal that determines which
slot to replace. The 25 three-arm tests passed. Native and Wasm
matched 21 layouts, 1,912 steps, four watch comparisons, six
digests and 9,092 Shown publications per form. All 16 targeted
edits failed their intended observations. The first Wasm driver
allocated 109,840 stack bytes against the 65,536 limit. Caller
loans for retained and published rows keep the default stack.
Both targets verified 350 of 578 driver sites with 228 residual.
The comparison covers the fixture and the previous look of each
live Count. The generic renderer remains outside this claim.

[observed] The twelve Drift snapshots now also compare 1,800
Reach values. After the direct edit 125 distances still describe
the previous positions. One tick later 40 stationary rows still
carry the old value. The K step refreshes movers and the wide
load rebuilds all rows. Two tests passed on three arms and Wasm
matched the extended 65,184-byte trace. A separate three-arm and
Wasm comparison checks the first Looks transaction from Narrow.
Its default callback emits no looks. The serial advances to one
and the 150 pending breaks appear in spawn order. Six distance
edits and six publication edits reached their intended mismatches.
A first publication build missed the game/data text provider
which the Looks code uses. The driver now includes it.

[observed] The 12:38 World snapshot at 2f09adfe2 completed in
the combined check on 9d7587d8. Its individual receipt is now the
published World receipt. Both targets approved 735 of 1,336 sites.
The group passed 139 three-arm tests with 25,994 events per arm,
427 targeted mutations, 887 core tests with 19 ignored, 16 Drift
tests and eleven adapter probes. The stronger receipt changes
neither the aggregate file counts nor the highest rungs. Seven
group receipts now use 9d7587d8, ten use 2f0700f0. The whole
combined check is still pending.

[observed] Two page reads while Anchor was held for writing
produced different messages. A row selected borrow. The live
query selected query. Eight rustc tests and 373 hold observations
passed. Two three-arm tests and Wasm matched the 303-byte
fixture, including both source locations. The observer normalizes
the temporary path and retains line and column. The Wasm driver
verified 152 of 252 sites with 100 residual. Ten targeted edits
failed. One of the first 27 automatic edits shortened the required
capacity of a query by a byte and survived. A short buffer and a
sentinel on each refusal caught all 27 in the next run. This K
formatter has no connection to unwinding the host call.

[observed] The World check at b7979ac57 finished on 9d7587d8.
Both targets verified 804 of 1,474 sites and retained 670. All
169 three-arm tests passed, with 26,077 observations per arm and
585 rejected mutations. All 41 bypasses failed. The adapter passed
887 Core tests with 19 ignored, all 16 Drift tests and eleven
public probes. Three saved frames, 35 boundary events and 193
callback events now support replayed for scratch_boundaries.rs.
Across the 166 rows the change moves 126 lines from partial to
replayed. The assigned line total remains 55,081. The latest merge
at c1139142e updates Events and Archives without moving a rung.

[observed] The 13:18 combined snapshot failed to assemble the
Schema private fixture. The isolated copy lacked game/data.
The source at d07548364 already contained the needed files.
Copying game/data at each corresponding revision and the shared
base/snapshot tree restored assembly on all ten affected snapshots.
The newer copies include those siblings at capture time.

[observed] The 16:38 join at c1139142e covers 194 sources. Both
targets approved 6,642 of 12,077 sites, leaving 5,435 checks.
The freestanding Wasm binary contains 791,619 bytes.

[observed] A poisoned tick in Twins prevents a hash and explains
how to open the last checkpoint. The full 180-byte refusal matched
for the ordinary and dense loops in the small and full layouts.
Both native and Wasm matched the watch events, poison, message
and checkpoint digest. Four Rust controls and two three-arm tests
passed. The Wasm driver approved 294 of 438 sites. The ordinary
driver passed 25 three-arm tests, 1,912 steps and 9,092 Shown
records for each traversal. Its Wasm driver approved 363 of 591
sites. All 18 dense edits and 16 ordinary edits were refused.

[observed] The Summing recorder took no callback from Twins. A
separate recorder now compares the original five seeded permutations
and a short control. Three Rust tests and one three-arm test passed.
Native and Wasm matched 73,640 visits over 48 ticks and 24 paired
hash comparisons. The driver approved 312 of 499 sites. Forcing
linear traversal failed on every seed despite agreement on the
saved game. Changing the page shift failed only on the large
inputs. The first selector for Spin matched two multiplies. With
the selector limited to the intended call all twelve edits failed
at a comparison. The ledger awaits the full World check.

## Roll workload on Update 4

[observed] At abf69991a on 9d7587d8 I ran the bench entry in
oracle/base/check.sh using the release target of the completed
World check. The runner verified every checksum and measured one
warmup and fifteen shuffled rounds. The [raw pairs](oracle/base/bench-9d7587d8.csv)
give medians of 28.423 ms for Rust, 16.341 ms for K and 35.990 ms
for the repeated Rust run. Process peak RSS medians were 2,304 KiB
on all three arms. The checksum stayed 3377166750727705179.

[observed] The middle half of paired K changes ran from −45.18%
to −12.57%, with median −35.38%. The repeated Rust arm ranged
from −3.81% to +48.74% in its middle half, with median +12.72%.
That spread limits conclusions on this shared machine. These figures
apply only to the addressed roll workload.

[observed] The 16:58 snapshot abf69991a built 194 joined sources.
Native and Wasm both approved 6,643 of 12,078 checks with 5,435
residual. Wasm used 791,976 bytes. No group request changed.

[observed] The noncontiguous registration in the World column
fixture also accepts a u32, a u64 and a boolean. The new K bank
publishes all three together with Transform. It retains the
generation and keeps pending writes apart from live storage. The
first trace passed on three arms but failed Wasm certification at
the large replay loop with 101 of 377 sites approved. Separate
request and publication functions passed on the same tape.

[observed] Extending that tape with each public DecodeError and
the past-ordinal panic gave 75 requests and 5,236 bytes. Two
three-arm tests and Wasm matched. Wasm approved 192 of 451 sites.
The generated native entry approved 143 of 360. With seed
0xf05887264cc1008d, 1,048,576 calls for each type matched the
real Rust stage. The two owners agreed on 458,752 handles and
905,441 published values. The first Rust harness was missing its
package name for the registration macro and its encode import.
The script now supplies both. This comparison covers these registered
inline shapes. A general staged row with an owning decoder still
depends on Store.

[observed] All 16 targeted faults failed on the expanded tape.
They include a wrong error offset, a wrong ordinal, stale access
and failing to clear a pending row on cancellation. The generated
stream supplies the same Rust registrations as the recorded tape.

[observed] The unmodified crate refused a nested scratch borrow
for three different generic type names. After each caught panic
the original value remained usable. Its next loan in the same edit
retained both writes. The K refusal preserved all 609 framed bytes
on Wasm. Five tests passed on three arms, including the short
buffer and exact capacity cases. The earlier mismatch trace still
matched 1,767 bytes and every Unicode scalar. A mutation selector
first matched its own expected string. Selecting the production
expression gave 20 semantic failures from 20 edits.

[observed] The current World standalone adapter passed 28 controls
with one ignored. Each of 45 skipped calls failed a control,
including gc_scratch_busy. The native join approved 910 of 1,724
checks with 814 residual. The full World receipt is still pending.

[observed] The 17:18 merge at 228042409 collected 196 sources.
The first native run approved 6,622/12,230 and failed a cutpoint
in gc_twins_math_large_angle. The compiler binary changed at
17:17:50 and the checker at 17:19:45. The ordinary World ordinal
mutation failed at 247/591 during that interval. With both updates
the same input built on Wasm with 363/591 sites approved. The
angle-only case approved 16/16 on each target.

[observed] The receipt ledger initially rejected the prior Delivery
pin. The individual report now recognizes 9d7587d8 as a historical
build. A combined run still checks a single revision. To catch a
binary replacement independently of the declared revision, World
and the parent record both executable hashes and compare them
before publication. The first conditional test revealed a masked
pin comparison. An explicit return on mismatch fixed it. The
negative tests now refuse a changed revision, compiler or checker.

[observed] The first automatic sweep of fixed_rows.lsrk ran
across the Update 5 switch. 231 of 248 edits failed. The 17
survivors led to tests for zero-sized reservations, short commit
loans, status details, a full pending bank, absent payloads and
the upper bound on the stride. The width threshold admitted an
equivalent edit since only 1, 4 and 8 reach that line. The code
now selects the boolean case explicitly.

[observed] On the installed 91ed8193 pair, three tests passed
on three arms. Wasm matched 5,236 bytes with 191/451 sites
approved. The native generated driver approved 142/360. Across
3,145,728 inputs, the two owners again agreed on 458,752 commits
and 905,441 published values. All 16 targeted edits failed.

[observed] Both targets at 228042409 passed once both executables
were in place. The join approved 6,727/12,230 with 5,503 runtime
checks on each target. Wasm size was 801,003 bytes.

[observed] The pending break replay first passed two of three
tests. The 54th row opens a batch of four and cancels it with
21 live entities. A 24-slot fixture could never open that batch.
With 25 slots, all three arms passed and Wasm matched 1,236 bytes,
including 33 published handles over six presentations. All 14
targeted edits failed. The standalone runtime bridge passed 29
controls with one ignored and refused 49 independent omissions.
Each break omission now runs the same six-presentation observer.
Its 103 observations include duplicate requests, cancelled
staging, a dead generation, live slot reuse and an empty frame.

[observed] Pinning the individual ledger too strictly during the
switch would have compared a fresh combined run with the prior
checkout receipt. During collection the ledger now reads only
the new run's compiler-pin. After publication it requires the
root receipt and each recorded digest. Replaying all 17 captured
14:38 ledgers reproduced the same 166 rows. Supplying 91ed8193
for those 2f0700f0 receipts failed. The post-publication check
refused the missing matching digest. Individual reporting still
reproduced the 17:18 aggregate.

[observed] The initial 17:18 native verification had no entry
diagnostics and 12 certification errors. The join diagnostic now
maps those back to source declarations. The first failing
cutpoint appeared at world/dense/geometry.lsrk line 105.

[observed] Update 5 accepts the same 22 of 49 shared record
layouts as Update 4. The three-file floating-point test passed
one three-arm case, three of three sites on both targets and five
Wasm bit round trips. The six records supplied to the production
native join remain Tick, Clock, Draw, Entity, RollKey and BlockResult.

[observed] The [Update 5 roll run](oracle/base/bench-91ed8193.csv)
on b4923b368 used the same paired workload. After warmup, across
15 pairs the medians were Rust 19.857 ms, K 12.387 ms and repeated
Rust 19.773 ms. All three peak RSS medians were 2,304 KiB. K's
paired changes had a middle half of −41.44% to −26.46% and median
−36.69%. The repeated Rust arm had −22.66% to +19.42% with median
+0.36%. The checksum was 3377166750727705179 on all 48 launches.
These figures describe the roll loop on the shared machine.

[observed] The missing capability observer ran all four Rust
tests. The 102 searches recorded 150 shared calls, 19 exclusive
calls and 62 refusals. The complete tape, including the failing
type paths and error messages, matched 7,208 bytes on Wasm and
three native tests. All 16 targeted edits failed. The runtime
observer reproduced all 6,204 bytes of the name and error table.
The native World archive approved 919/1,742. Its omission check
passed 30 controls with one ignored and refused 50 skipped calls.

[observed] The 17:38 snapshot f1170d791 joined 197 sources.
The matching Update 5 compiler and checker approved 6,732 of
12,244 check sites on each target, with 5,512 residual. The
Wasm module occupied 801,505 bytes. The fresh automatic sweep
of world/fixed_rows.lsrk rejected all 248 edits, with zero
timeouts. Both tool hashes matched at completion. The previous
17 survivors and the changes they prompted are recorded above.

[observed] The pending-break adapter at b4923b368 passed Core
887 with 19 ignored, Drift 16 and all 49 negative controls on
91ed8193. The first standalone invocation inherited Bun 1.3.14
and every_test_file_is_registered failed at registered.rs line
13, with 558 passing in that executable. Selecting the pinned
Bun 1.4.5 as the two check scripts already do let the unchanged
registration test pass. The later capability adapter adds one
more control and still needs its own full run.

[observed] The first string reader matched 1,048,576 calls to
Staging::stage. The recorded trace passed on three arms, then
the Wasm verifier failed a cutpoint in gc_strings_replay at
179/501 approved sites. Splitting request and publication loops
out of the observer kept the same input and outcomes. Compaction
now checks the borrowed workspace explicitly and copies spans
without using a reserved cursor value.

[observed] On 91ed8193 the new [string owner](world/text_rows.lsrk)
passed two three-arm tests. Wasm matched 1,680 bytes for 28 calls
and publication in 27,894 module bytes. The native driver approved
178/451 check sites, Wasm 216/506. Fourteen targeted edits failed.
The generated calls had 337,534 accepts, 83,887 short reads,
83,506 suffixes, 211,722 duplicate refusals, 167,815 invalid
lengths and 164,112 UTF-8 refusals. Both stores committed 458,752
entities with 295,389 strings. The staged.rs row remains partial
until there is a generic codec and live storage replacement.

[observed] The 13:18 snapshot ran the Looks suite after Update 5
with its original 9d7587d8 environment. It emitted the 91ed8193
binary digest under the older pin. The combined runner now checks
the compiler pair at each group boundary before capturing evidence.
Reported tool hashes must match the initial pair at capture and at
final collection. An unchanged Motion result passed. The captured
Looks data failed against the new pin and against the old compiler
hash. Substituting a checker digest and changing the expected pair
before collection were also refused.

[observed] The 17:58 merge brought the Update 5 compiler source
and new Schema and Views receipts. Schema covered seven typed
reader cases and a Rust-only control. Its registry.rs row returns
to rung 3 and stays partial. The merged ledger has 166 paths
with 55,081 assigned lines and 54,915 newline counts. The 12
placeholders still belong to Tools and Integration. Ten of the
17 group receipts name 9d7587d8 and seven name 2f0700f0.

[observed] The two public staging bounds produced distinct
panic payload types in Rust. Of 96 observed calls, 28 succeeded,
34 produced an owned String and 34 a static str. Each suppressed
row uses the same diagnostic. The adapter stores a single copy
for that path. Unknown columns were rejected before each ordinal
check and both typed payloads matched the original application.

[observed] Two ordinal tests passed on three arms. Wasm matched
4,786 bytes, with 50 of 74 check sites approved. Nine targeted
edits failed. The native World adapter build approved 960 of
1,842 sites. Its control passed 31 cases with one ignored.
All 51 bypasses failed, including the new call in the unmodified
commit and drop case. A full receipt for this revision is pending.

[observed] The 17:58 build at 64c1deaf8 joined 198 sources
with the same Update 5 compiler and Lean checker at both ends.
It approved 6,772 of 12,339 sites with 5,567 residual on each
target. The wasm32 module occupied 805,875 bytes. This includes
String staging. The ordinal observer was added later.

[observed] The String resource recorder runs two concurrent
checkpoints through 192 transactions. K matched 30 observations,
20 inserts, 31 pairs of guarded writes, 50 captures and 61 restores.
The first combined publication loop passed the three arms but
failed the Wasm cutpoint at 167/287 approvals. With separate
preflight and publication helpers, two tests passed on three arms.
The 27,531-byte Wasm module matched 5,654 trace bytes and approved
211/291 sites. The native sample approved 178/245 sites. For
1,048,576 calls the presence, length, payload and digest matched
the Rust reference, including 515,593 UTF-8 refusals. All 17
targeted edits failed. The resource row stays partial. The typed
generic adapter still stores Rust cells.

[observed] The isolated World runtime at a3a4ba5a4 completed
against 91ed8193. The native build approved 960/1,842 sites.
Core passed 887 tests with 19 ignored. Drift passed 16. The
instrumented control passed 31 with one ignored and all 51
one-call omissions failed. Both tool hashes and the pin matched
at the end. The automatic ordinal sweep refused all 13 mutations
with no timeouts. This run predates the String resource replay.

[observed] The 18:18 build at d266803cf joined 200 sources on
91ed8193. Native and Wasm each approved 6,815 of 12,410 sites
and retained 5,595 checks. The module was 809,857 bytes. Import
probes still accepted 22 of 49 shared records. Six were imported.

[observed] In seven of 20 propagation calls, hierarchy writes
advanced the store revision after World sampled it. The first
such call read 16 and left 18. World published 16. The cursor in
world/propagation.lsrk keeps the sample through the callback and
clears it on unwind. Three rebuilds and three restores adopted
the resulting revision. The public Rust program and a copy
logging private revisions passed. Two three-arm tests and a
1,393-byte Wasm module matched the 858-byte trace. Lean approved
10 of 16 sites in the driver. All 11 targeted edits failed.
The World native archive approved 998 of 1,904 sites. The adapter
control passed 32 with one ignored and refused all 54 omissions.
Three of those ran the dedicated pose fixture. This is a focused
comparison. The full group ledger remains at its last receipt.

[observed] The 18:18 archive also passed Core 887 with 19 ignored
and Drift 16 in the combined World, Schema and Delivery overlay.
The lead probe refused 51 skips and Delivery refused 69. The
18:38 build at 739c9576f joined 201 sources, with the same Lean
counts and 810,098 Wasm bytes. Both compiler hashes matched at
the end of each run. All 18 automatic pose cursor mutations failed.

[observed] A successful stage protects the same ordinal in that
column against a second submission, even when the new payload is
empty. Another column at the same ordinal stays available. In
704 Rust submissions there were 160 successes, 160 early ends and
384 duplicate errors. In the first K draft the compiler refused
a mixed mask and comparison expression with LSR0010. Explicit
parentheses fixed the precedence. Two tests then passed on three
arms, Wasm matched 4,241 bytes and all 16 targeted edits failed.
The 7,996-byte driver approved 56/92 sites. The native World
library approved 1,010/1,922 sites. Its adapted control passed
33 with one ignored and all 56 skips failed. The typed reader
and move still belong to Store.

[observed] The first automatic staging admission sweep caught
84/86 edits. The word+2 survivor overallocated a bitmap. The
boundary test now requests ordinal 64 in a batch of 267 and
requires exactly two words. Changing > to >= in the cap reassigns
the limit to itself. See world/mutation-survivors.tsv.

[observed] The private Scratches::begin method panicked with an
owned String in six of 21 calls. Even a retry after exhaustion
left the epoch at u64 max. The observer calls the original method
in a copy of Core and the K adapter in a separate executable.
The propagation observer still matched its entire trace after
sharing the dependency lookup. Both epoch tests passed on three
arms, the 11,626-byte Wasm module matched 381 bytes and approved
87/183 sites. Native tests refused all eight targeted edits. The native World library approved 1,015/1,928.
The control passed 34 cases with one ignored and all 56 skips
failed. The adapter now binds gc_scratch_epoch, which calls the
existing gc_scratch_begin internally.

[observed] The epoch sweep caught 28/31 edits initially. With
four header words and only five of six required slot words, the
two incorrect slot calculations both advanced the epoch. The
new test requires refusal with the epoch and output unchanged.
The reruns caught 30/31 epoch edits and 85/86 staging admission
edits with zero timeouts. Both commands exited 1. The remaining
epoch edit delegates the exact short-output refusal to gd_copy.
The staging edit assigns the same limit on equality. Both are
listed in world/mutation-survivors.tsv.

[observed] The 201-source join had 30 Store declarations in
addition to Core and Data. The join now checks gs_ calls too.
A scratch copy of the 203-source join succeeded before the edit
and stopped with the following error after changing a single
Store call in world/world.lsrk.

```text
ValueError: undefined K helper gs_allocator_unbound in world/world.lsrk
```

The World vendors match their recorded providers. The manifest
now names the source and revision of the gs_listed_slot excerpt
already described above. The Store base directory is part of
game/store, separate from the numbered Exact3 base snapshots.

[observed] After a panicking resource clone the previous adapter
refused a still-shared guard with a borrowed string. Rust's
Option::expect produced an owned String. The original fixture
with a lone u32 was rejected at E0080 because the derive requires
inline rows to be Copy. A resource with an owned String and a
manual Clone reproduces the failure. All six retries showed the
payload discrepancy. See the [regression](world/oracle/clone_failure/observe.rs).

[observed] The replacement guard publishes the written flag
before the callback. Its refusal now carries K's reason as an
owned String. The fresh guard copies once. Both tests passed on
three arms, the 8,155-byte Wasm module matched 153 bytes and
approved 41/68 sites. All ten targeted edits failed. The native
World archive approved 1,017/1,930 sites. The adapted control
passed 35 with one ignored and all 56 skips failed.

[observed] The 18:58 build at cacfac6bc joined 203 sources on
91ed8193. Both targets approved 6,832 of 12,434 sites with 5,602
residual. Wasm size 810,977 bytes. All 18 automatic resource
clone failure edits were refused. That fix came after 18:58.

[observed] The resource probe first failed at E0599 because
Sim::world returns Read. The corrected probe observes the private
resource calls through World inside an edit. It recorded 96
operations, including 29 absent states and 67 present ones.
The initial focused assembly omitted access.lsrk and the Rust
bridge passed a cell by value instead of the ABI's shared borrow.
The compiler rejected those drafts with LSR0102 and E0308. With
the dependency and borrow corrected, both three-arm tests passed,
the 22,593-byte Wasm module matched 1,824 bytes and approved
157/208 sites. All 15 targeted edits failed. The native World
archive approved 1,020/1,933 sites. The adapted control passed
36 cases with one ignored and all 57 skips failed. This covers
the presence byte and the stamp through cache, exchange and
restore. Rust still encodes each arbitrary typed payload.
The automatic cell sweep refused 12/12 edits with zero timeouts.

[observed] The 18:58 runtime check at cacfac6bc passed 887 Core
tests with 19 ignored, all 16 Drift tests and 56 lead and 69
Delivery omission controls. At 19:18 the Reads audit moved
read.rs to partial. The [group ledger](oracle/ledger.py) now
counts 24 complete, 51 partial, 79 replayed and 12 untouched
files. The 166 paths cover 55,081 assigned lines or 54,915
newlines. Both views keep the same rung distribution.

[observed] The 19:18 build at 5f701dd5c1 joined 205 sources.
Both targets approved 6,837 of 12,439 sites, with 5,602 residual
and 811,660 bytes of Wasm. This snapshot includes the resource
cell and clone retry. It predates the following seal change.

[observed] The [private control](world/oracle/seals/observe.rs)
found six incorrect panic payload types in the previous adapter.
With the digest removed from a sealed slot, both cached and
uncached hashes raised a borrowed string. Rust raised an owned
String. The original slot survived. Both adapter paths now
use the same K seal check as an explicit digest read.

[observed] All 60 requests matched in both native three-arm
tests and 2,118 Wasm bytes. They produced 30 successes, nine
borrowed strings and 21 owned strings. The 23,501-byte Wasm
module approved 171/225 sites. All 17 targeted edits failed.
The native World archive approved 1,025/1,938. The adapter
control passed 37 cases with one ignored and refused 58 skips.

[observed] The automatic sweep exited 1 with 57/58 changes
refused and zero timeouts. The survivor initialized the output
cursor to one. All four branches overwrote the cursor before
reading it. Starting each copy at that cursor removes the dead
initialization. Both controls, all 17 targeted edits, Wasm and
the 58 adapter skips passed again on the resulting code.
The automatic sweep on the revised cursor refused 54/54
mutations with zero timeouts. It has four fewer literal offsets.

[observed] The 19:18 runtime at 5f701dd5c1 passed 887 Core
tests with 19 ignored and all 16 Drift tests. It refused 57
lead skips and 69 Delivery skips under the original scan.
The lead count covers gc_ calls. That scan omitted the earlier
gs_listed_slot binding. The Store matcher added below has its
own skip too. New World and combined receipts require both.

[observed] The allocator row probe in Rust Store.at has the same
whole-store check and one AllocatorProbes charge as Store.alive.
The new adapter gives the optional row to the Store matcher
already used by K World. The absent case uses zero for the
generation. The presence bit is therefore essential. New cases
ask for a vacant generation zero and a live index with only its
top generation bit changed. The 14 read and write diagnostics
matched 1,602 bytes, three tests on three arms and Wasm. The
35,387-byte Wasm module approved 288/539 sites. The suite
refused 18 targeted edits, including four in the matcher.
The native World archive approved 1,025/1,938. The 37 control
tests passed with one ignored and all 60 skips failed, including
the two Store calls. Changing the scanner from two known prefixes
to all lowercase entries produced the same 60 failures.

[observed] The missing-list check ran four public resource
accesses and a Store lookup with the empty name used in release
Wasm. The 16 refusals now include these five and eleven earlier
guard failures. Two three-arm tests passed and the 9,725-byte
Wasm driver matched 2,452 bytes with 55/97 approved. All 20
targeted edits failed. The native World archive approved
1,030/1,943. Of 38 controls one was ignored and the rest passed.
All 61 adapter bypasses failed, including gc_resource_unlisted.
The empty name comparison models the release input to Store.
The Rust game itself ran on native.

[observed] The 13:18 base check failed after all groups ran.
At d07548364 my adapter copied the Delivery probe without the
probe/deep.rs it included at line 7. Commit 15d5d1486a uses
Delivery's probe runner and its temporary private exposures.
The 19:18 runtime passed that combination. The historical
13:18 check exited 1. See LEAD-NOTES.md.

[observed] One u32 slice for the pending break queue left
room for at most 4,294,967,294 requests. A native Vec of Entity
can exceed that number. The new implementation gives K a u64
cursor and page loans. The small public comparison still uses
the original flat fixture. A separate private observer drained
six queues across three pages with 1,032 returned handles. The
two three-arm tests passed. The 3,552-byte Wasm module matched
8,328 bytes with 32/61 sites approved. Offset tests above 2^32
exercise arithmetic. The largest materialized queue held 517
handles. Ten targeted changes failed. The native archive approved
1,031/1,946. 38 controls passed, one was ignored and 62 skips
failed. The automatic sweep exited 1 with 19/20 refused and
no timeout. Changing less-than to less-than-or-equal reassigns
the identical room count on equality. See mutation-survivors.tsv.

[observed] During the 19:38 build, the compiler changed at
19:45:50 UTC. The stored compiler hash differed before any
receipt could be written. The first 335a4d45 retry then stopped
at GcProgress. The prior script omitted its sum declaration and
recognized only the old field-width refusal. The new probe
supplies all dependencies and checks a scalar field through
nested records. It accepts 37 of 49 layouts. GcPhase stays private.
The twelve others all transitively include a sum. See PLAN.md
for the exact list and provider command.

[observed] A three-module [edit](oracle/record_graph/app.lsrk)
of the unchanged GcCue type passed 1/1 on all three arms, both
builds approved 3/3 and the 1,556-byte Wasm module matched six
edits. The compiler and checker copied to scratch for the long
combined check were each compared byte for byte with the pin.

[observed] On 335a4d45 the [pending pose break page](world/break_owner.lsrk)
stores 256 GcEntity rows in an arena with a 2,048-byte budget.
The host directory retains session handles between calls. K
appends, closes a page to writers and serves reads of the closed
prefix. On reuse it discards the whole prefix, even after an
early return from the reader. A sibling declaration generated
from types.lsrk supplies GcEntity. The owner build keeps the
methods in its entry file.

The [replay](world/oracle/break_pages/owner_replay.lsrk) passed
two tests on three arms. Both targets approved 33/51 with 18
residual. Wasm used 5,493 bytes. The first run failed in the
JavaScript reader because arena growth detached its DataView.
The harness now reserves the old end of memory, reacquires the
view after the call and compares the unchanged 8,328 input
bytes too. It matched six drains with 1,032 returned handles.
All 15 targeted edits failed. The native control linked the
owner and the 1,031/1,946 World archive, passed 38 tests with one
ignored and refused 67 omissions. Five are owner construction
and method calls. Four exercise the packed API in the original
adapter in a second executable. The combined suite and the next
World receipt remain pending.

[observed] The automatic page-owner sweep refused 24 of 29
changes with zero timeouts and exited 1. The five
[survivors](world/mutation-survivors.tsv) affect the byte budget
by one spare byte, the initial flag of the empty page or an
explicit guard duplicated by the checked arena push. The test
that fills 256 rows and refuses a further append also refused
a 2,047-byte arena.

[observed] In the [Update 6 roll run](oracle/base/bench-335a4d45.csv)
at 8400fc740e all 48 launches agreed on 3377166750727705179.
The optimized native build approved 171/245 sites with 74
residual. Across 15 measured rounds after warmup, a million
indexed rolls took a median 23.467 ms in Rust, 14.336 ms in K
and 23.392 ms in repeated Rust. All three peak RSS medians
were 2,304 KiB. K's paired changes had a median of −38.64%
with the middle half from −45.19% to −27.07%. Repeated Rust
had a median of +7.99% with the middle half from −10.05% to
+44.13%. These timings cover the roll loop. The noisy repeat
limits comparisons across compiler revisions.

[observed] On 335a4d45 Schema reached the Rust vector equality
check and failed to compile its private wire fixture with
LSR0102 unknown K function gd_traverse. Game Data at 8bb64ec04a
introduced that entry with a caller-provided traversal stack.
The [shared reader manifest](base/data.join) now includes the
unchanged [traversal](vendor/game/data/traverse.lsrk) from that
commit after Delivery's earlier shape operations. All 186 cases
passed on three native arms. The regenerated source matched
the repaired replay byte for byte. Wasm passed 186 cases with
3,663/4,507 approvals and 844 residual, 391,137 module bytes.
This helper belongs to the Game Data dependency.

[observed] On 335a4d45 [staged row occupancy](world/stage_owner.lsrk)
lives in a K arena per physical column. A native session spans all
calls into one staging. The owner grows only through the requested
word. A duplicate returns the same reason before the decoder runs.
The adapter supplies the selected column and typed reader result.
The K methods keep the bit clear on a failed decode. Rust still
decodes arbitrary payloads, drops their values and commits to Store.

The u64 arena rejected as_slice and as_mut_slice with LSR0107.
A one-word FixedArray lends the selected word to the same packed
checks. The [observer](world/oracle/staging_keys/observe.rs) recorded
704 attempts in two batches, 160 successful reads, 160 truncated
values and 384 duplicates. Three tests passed on three arms.
Wasm matched 4,241 bytes in a 5,629-byte module. The portable entry
approved 84/123 with 39 residual on both targets. A second owner
with eight bytes of capacity checks refusal without disturbing a
previously occupied bit. All 16 targeted edits failed.

The first automatic sweep refused 53/58 with one timeout and four
survivors. Removing push left its loop unable to advance. Counted
growth and adjacent word probes brought the sweep to 61/64 with no
timeouts. The eight-byte budget then detected the changed exhaustion
code. The last sweep refused 62/64 with no timeouts. Both
[remaining changes](world/mutation-survivors.tsv) increase the local
count from 64 to 65 while the ordinal remains modulo 64. Changing
the modulus itself failed. The native adapter passed 38 controls
with one ignored and refused 71 omissions. The full World receipt
still predates both persistent owners.

[observed] On 335a4d45 the [saved column directory](world/column_owner.lsrk)
retains one ordered arena of typed entries per immutable schema. The
first call imports the saved ids, physical slots and writer flags. A
subsequent call passes just the requested id to K. The packed reader
stays in the differential controls. The native session passed 38
controls with one ignored and refused 75 omissions, including the
four new session calls and the packed lookup.

Two tests passed on three arms, including the same 92 requests as
the packed reader. The portable driver approved 32/46 sites on each
target with 14 residual. Its 5,154-byte Wasm module matched all
13,856 input bytes and accepted the expected slot or refusal on every
call. All 16 targeted edits failed. The automatic sweep refused
41/43 with no timeouts. One survivor divides by three. The other
retains a lower pivot and can cost linear work on a miss. Both
preserve the returned result under the entry count bound. See
[the interval argument](world/mutation-survivors.tsv). No new
coverage is claimed from the focused runs.

[observed] On 335a4d45 [GcScratchLoans](world/scratch_owner.lsrk)
keeps the active ticket and last successful epoch for every registered
scratch type in a K arena. An unwind returns the ticket without
advancing the marker. Only a hash comparison requests the packed
projection. The host still owns opaque values, callbacks and type
identity. The older packed path runs in a separate control binary.

The 989 original events partitioned into 80 histories with 9,130
bytes. Three tests passed on three arms, including the live borrow
guard, invalid returns, retry, repeated and fresh clears, and epoch
exhaustion. Wasm matched the trace in a 5,647-byte module. Both
targets approved 137/277 sites with 140 residual. All 24 directed
edits failed. The live adapter passed 38 controls with one ignored
and rejected 82 omissions including seven scratch session calls.
These focused observations leave the published coverage unchanged.

[observed] The first automatic scratch owner sweep refused 137/146
without timeouts. Exercising the same owner with a 16-byte arena
and two tickets left caught both allocation edits and all four
changes to ticket exhaustion. The second sweep refused 143/146
without timeouts. The third survivor changed the size guard from
zero to one. The [wide count fixture](world/oracle/scratch/fixture.py)
passed the first unrepresentable type count to the real size
calculation. Four tests passed on three arms. Repeating that edit
then failed test_gc_loan_limits with a write into an empty output.
The two [remaining edits](world/mutation-survivors.tsv) affect an
initializer always overwritten by start and one unused local word.

[observed] On 335a4d45 [GcResourceLists](world/list_owner.lsrk)
owns an ordered arena of resource list ids and bases. Native lookups
send just the requested list and index. The first matching entry
lends one pair to Store's checked addition. The packed control
continues to exercise the original search across all entries.
A missing list and an overflow give distinct results.

The original 8,072-byte resource directory trace holds 23 bindings
and 75 lookups. The new reader selects the 75 lookups. Two three-arm
tests passed. The driver approved 39/49 sites on each target with
10 residual and matched the trace in a 3,056-byte Wasm module.
All 10 targeted and 12 automatic edits failed without timeouts.
The native adapter passed 38 controls with one ignored and refused
86 omissions, including four session bindings and the packed lookup.

[observed] On 335a4d45 [GcResourceGuards](world/guard_owner.lsrk)
keeps the active readers or exclusive writer and the content flag
of each resource in a K arena. The host retains RefCell to protect
the typed value, including encoder borrows outside the public API.
A guard starts before downcasting. Its drop reports release to K
on normal return and unwind.

Two three-arm tests passed. The driver approved 23/31 with eight
residual on each target. Wasm matched 46,656 bytes in a 2,912-byte
module. These are the original 972 seeded transactions. The guard
replay checks admissions and releases. The older replay checks
the values and hashes. All 15 targeted edits failed. The automatic
sweep refused 20/21 with no timeouts. Its [sole survivor](world/mutation-survivors.tsv)
wrote the unchanged entry back on refusal. The live adapter passed
38 controls with one ignored and refused 91 omissions. Six additional
public tests including the unwind probe passed on that library.
Their 1,014 operations compared byte for byte with the Rust oracle.

[observed] On 335a4d45 [GcResourceCells](world/cell_owner.lsrk)
holds revision, presence and optional digest together in one K arena.
Typed slots reference the session and their ordinal. On the early
destructor path K first publishes the presence change. A successful
release resumes invalidation. An unwind preserves the previous
revision and memo, as in the original fault case.

The 96 observations including 29 absences matched on both targets.
Two tests passed on three arms, 174/231 approved on each target,
57 residual and 15,750 bytes for Wasm. All 17 directed edits failed.
The sweep rejected 47/48 with no timeouts. Both zero literals on
line 8 were changed independently to distinguish the results.
The revision edit failed. The [digest edit](world/mutation-survivors.tsv)
reaches a cache miss which always clears the digest. The adapter
refused 98 omissions including seven cell session bindings and the
three packed operations. The 38 active controls and six public
resource tests passed with one control ignored. All 1,014 observed
operations matched the Rust reference.

## 2026-12-15 · Shared look storage on 335a4d45

[observed] The first dependency census covered 51 partial paths and
24,855 lines. Fourteen files (7,606 lines) still relied on the erased
look buffer or its producer. These sets overlap. The new pool holds
one-word immutable values, checks the look ID and token generation,
counts claims and recycles slots. Data with a custom equality, clone
or destructor still needs game-specific operations.

[observed] The first lifetime test returned 1 because arena_new(2)
budgets two bytes. A 64-byte arena holds two 32-byte rows. An explicit
32-byte exhaustion case now distinguishes the arena budget from the
pool limit. Five cross-module tests passed optimized native, sanitizers,
Pilot and Wasm. Both module builds approved 11/19 sites. An initial
105/113 automatic mutations failed. The new second-slot and missing-row
test raised that to 112/113 with zero timeouts. The surviving private
generation precondition has no zero input.

[observed] Joining a public borrowed-arena function verbatim failed on
Wasm with `Wasm Arena, Pool and Handle values must stay inside a call`.
oracle/shared.py limits the exported surface of the joined copy. Consumers
import the untouched file directly. World's twins producer now retains a
token per live entity and releases the prior claim on replacement. All
25 ordinary tests passed on three arms. Native and Wasm matched 1,912
steps, 9,092 Shown rows per traversal, four watch cases and six digests.
Nineteen targeted changes failed, including skipped stage, old answer
and omitted release. The native driver independently refuses a missing
call that reports success and a substituted output word. These checks
do not establish the full generic Looks row.

[observed] The 209-source build approved 6,875/12,510 sites on each
target with 5,635 residual checks. Wasm shrank from 814,533 to 543,602
bytes. Export counts fell from 1,818 to 819 when arena storage entered
the join. All 817 public K functions including the 800 with explicit
ABI tags remained present. The build now instantiates Wasm and checks
every public name. Do not rely on private linker exports.

## 2026-12-15 · Queued arguments on 335a4d45

[observed] The look build also passed 887 Core cases (19 ignored),
16 Drift cases, 98 skipped lead calls and 69 skipped Delivery calls.
The full per-group run is distinct from this runtime check.

[observed] A game linked against the stock release crate enqueued
ticks 3, 1 and 3, paused, resumed through set_args and continued
from the live history, an opened checkpoint and a load. All 192
observations agreed on native and Wasm for four initial values.
K exercises already decoded roots in the two detached branches.
Construction and parsing of the save remain outside this check.
Four three-arm tests and four Wasm tests passed. Both builds
approved 28 of 48 sites. The native checker refused a skipped
call and a substituted value.

[observed] 71/75 initial mutations failed. Making the read a checked
operation exposes the live prefix boundary even after the arena
retains unused slots. Added initial tick and no-pause coverage.
78/79 final mutations failed with no timeout. The remaining edit
only changes the discarded fold bit during admission.
The 210-source join approved 6,876/12,529 on each target, leaving
5,653 runtime checks. The production Wasm image retained 817 public
entries and 543,602 bytes. The new argument provider runs in its
import tests. No production group has yet replaced its Rust argument
payloads in the joined entry points.

## 2026-12-15 · Closed look equality on 335a4d45

[observed] Extracted the original Compared, Allocated, Fragile and
Touchy methods into a scratch oracle. Across those types, full-width
words and f32 values, all 378 pairs with latch and retry observations
matched on both targets. The native checker rejected a skipped call
and a substituted answer. Three tests passed on all native arms and
Wasm. Lean approved 44/63 on each target. All 112 automatic mutations
failed with zero timeouts. The tests include asymmetric failure,
signed zeros, NaNs, stale claims and out-of-range tags.

[observed] Repeated argument types in a named operation require named
inputs. The positional pair gave LSR0105. The private named operation
now uses labels a and b. A stored tag selects a concrete comparator
by match. The comparison can report a game failure before publication.
The caller still owns rollback and the public error channel.
The 211-source join approved 6,924/12,538 with 5,614 residual sites
per target. All 817 public Wasm functions remain. The three-module
consumer runs the new comparator, which still needs a production
caller from Looks or Frames.

## 2026-12-15 · Cloning and clearing closed looks on 335a4d45

[observed] The allocator, clone and destructor observations for 29
histories matched the original Brittle, Fragile and Allocated bodies
on native and Wasm. A skipped call and a replaced answer each failed.
Four imported tests passed on all three native arms and Wasm. Both
targets approved 46/70 with 24 residual checks. The first automatic
run rejected 146/152. Testing double fill with space available and
checking a plain copy's serial raised that to 148/152. No timeouts.
Two overwritten initial values and two unreachable release errors
remain in shared/mutation-survivors.tsv.

[observed] The 212-source join approved 6,929/12,549 per target with
5,620 residual checks. All 817 public Wasm functions remain in the
543,602 byte image. The combined runs are tracked separately in the
lane report. This comparison checks the published provider. The
consumer groups still own their installation and rollback sequences.

## 2026-12-15 · Owned resource values on 335a4d45

[observed] The reference game holds confirmation to allow rollback.
Without that call the stock simulation returned RestoreConfirmed at
both tick zero and tick one. It opens a checkpoint, writes the live
world and the opened world separately, restores twice, writes again
and reopens. All 160 byte observations matched native and Wasm.
Skipping the K call and replacing a restored byte both failed.
Five tests passed on the three native arms and Wasm with 59/93
approved and 34 residual checks per target.

[observed] The K root keeps a typed generational claim. The first
write to a shared value copies its live bytes. A repeated restore
checks identity. Final release compacts the remaining bytes without
changing root identity. The test game has one owned byte vector.
The specialized resource provider leaves custom clone and drop
behavior to game-specific functions and wire coding to Data.

[observed] The 213-source join approved 6,943/12,590 per target with
5,647 residual checks and 817 public exports in 543,602 Wasm bytes.
The initial sweep rejected 185/190. An added test exercises a pool
at its exact byte limit and zero-length allocations immediately before
and after a nonempty allocation.
The final sweep rejected 188/190 with no timeouts. Initializing spare
capacity that is overwritten before publication and compacting a
zero-byte span are equivalent edits. Both are recorded in shared.

## 2026-12-15 · Prepared declarations on 335a4d45

[observed] LSR1003 requires an editable variable at a sibling call.
Pass the candidate and spare as locals and store each result back
before testing the cleanup status. Otherwise a failed destructor could
run twice. LSR0203 also limits sibling preconditions to u32 and bool.
The entry checks the 64-bit epoch and serial directly. The first
consumer needed all nested record types in its import list.

[observed] Three tests passed on all native arms and Wasm with 56/105
approved per target. They cover retained and changed rows, failed clones,
cancellation, retry, a competing reservation, a full pool and stale
births. The physical hint is useful on a retained key. The initial
linear search remains an expense for large tables.

[observed] All 144 observations of Field from the original
present_cost.rs matched on native and Wasm. Four entity counts and
nine presentations per game cover initial insertion, a change, equal
values and multiple ticks between presentations. The native harness
rejected a skipped call and a substituted value. The first automatic
sweep rejected 174 of 182 edits. A fallback scan can produce the
same result as a retained hint at higher cost. Added a public probe
result and checked exact reads for a hit, stale birth and missing hint.
Also tested conflicts on both a live row and a reserved empty row.

[observed] The revised joined build at core.uByKtHyn approved
6,992/12,660 on both targets with 5,668 residual checks. All 821
public Wasm entries were present in 545,265 bytes. The original
declaration version built at 6,991/12,657 before the probe count.
The current ledger has six published providers for 23 overlapping
partial paths totaling 13,813 unique Rust lines.
The revised automatic run rejected 186 of 189 edits with zero
timeouts. All three survivors affect unused bookkeeping on the
temporary right operand of a comparison. See the survivor table.

## Refreshing the Game Data text dependency on 335a4d45

[observed] The newer gd_utf8 uses Base scalar lookahead. Direct use
at the certified draw entries failed no_trap on both paths through
the roll code. The byte loop from the preceding Game Data revision
can prove the same interface. Keep it private to the roll kernels
and test it alongside the owner's current reader. Both agreed with
Rust on 425,264 valid and 623,312 invalid generated byte strings.
The decoder and compressor each matched 1,048,576 generated cases.

[observed] The full Base files match snapshot 007. The flat join
needs four whole functions, the Sip record, text and digest. Verify
the extracted bytes at build time so an owner change is visible.
The joined native and Wasm builds in core.zvm65BMl each approved
7,003/12,676 checks with 5,673 residual checks. The module exported
825 public functions in 542,358 bytes. The standalone Wasm replay
matched 209,624 rolls, 9,815 blocks and 18,545 additional calls.

[observed] The small block vector subset from small.py is required
for the targeted mutation tests. With it the tests rejected all 29
changes. The clock sweep rejected 19/20. Its sole survivor changes
the initial draw at world_chance.lsrk line 26. Every branch assigns
a draw before returning the record. The first chance run rejected
153/160. Check the reset of the upper continuation bound, the last
three-byte leading value and every zero field on both error paths.
The revised sweep rejected all 160 edits with zero timeouts. The
clock survivor is recorded in base/mutation-survivors.tsv.

## Setup and tick through the queued argument record

[observed] Scene from examples/physics_baseline.rs, Field from
tests/present_cost.rs, Ordinary from tests/content.rs and Example
from tests/scratch.rs select four closed implementations. A persistent
tag selects the game. A named operation creates Field rows and Blob
words and another updates the Field values. Only the prefix selected
by the K count is active. The Blob representation trades memory for
a uniform row type. It takes eight bytes per logical byte here.

[observed] Eleven simulations, twelve observations of four fields
each, gave 528 words identical to the Rust games on native and Wasm.
The harness rejected both omitting the call and replacing a returned
word. All three K tests passed every native arm and Wasm with 37/80
approved on both targets and 43 residual checks. The first automatic
run rejected 180/181. A small arena and a low configured limit can
both reject a setup. Give the arena room while setting the limit to
zero so omitting the policy check becomes observable.
The new test distinguished those paths. All 181 changes were
refused on the repeat sweep, with no timeouts. This addresses one
dependency on eight partial files totaling 4,597 lines. The exact
group changes are in LEAD-NOTES.md. No group row was promoted.
The joined build at core.qoH2H3m4 approved 7,014/12,697 on native
and Wasm with 5,683 residual checks per target. The 542,358-byte
module exported all 825 public entries. This shared provider has no
host-facing production entry. Use it through the simulation root.

## Game registration and argument shape

[observed] The four closed games bind to a core list followed by
at most one game list. Select the list and shape from the same
game tag used for setup. The game's actual module path determines
the second list ID. Binding stores list IDs and counts. Consumers
still need the underlying schema and its typed column descriptors.

[observed] The Game Data encoder takes preorder nodes, including a
zero-length byte array for unit. A standalone registration import
uses the same Game Data files as the joined build. The shape module
is generated from K sources alone. The three tests passed on all
native arms and Wasm with 304/451 approvals, 147 residual checks.
All 128 words from the four Rust games matched both targets. The
native comparison refused a skipped call and a replaced answer.

[observed] The registration sweep rejected 127/135 with no timeout.
The first missing-name test had insufficient storage for two lists.
Two mutations survived because both reached the same allocation
refusal. Preallocate both slots and verify that neither changes
on a bad name. Replaying those exact edits now fails the new test
on all three arms. Rebuilt both targets and compared all 128 words
again, including the native skip and replacement checks. The six
equivalent mutations are in shared/mutation-survivors.tsv. The
standalone World source with the extended prelude also verified
on both targets, with 1,280/2,399 approved on each.
The production build in core.PBYYJp3T approved 7,031/12,717 checks
on native and Wasm with 5,686 residual checks. The module exported
825 public functions in 542,358 bytes. The subsequent two assertions
changed only the standalone test. The complete comparison ran again
against that driver. The waiting list has five overlapping rows
totaling 4,449 Rust lines.
The two new assertions brought the standalone result to 304/453
approved with 149 residual checks on each target.

## Derived column dispatch

[observed] The registration owns a stored tag. Each materializing
body supplies a named K predicate to a private writer. Its four
boolean inputs need labels in the signature and the call. A saved
column has no callback and retains its prefix. A derived column
clears before its body runs. On a failed write the prefix stays
empty and the destination can be retried. Tree still owns frame
calculation and must retain that storage until consumers finish.

[observed] Public WorldPose queries include the Transform fallback.
Counting these alone returns the same total after detachment. Moving
the root to x=1 distinguishes children that really inherit a pose
from unparented local transforms. The original scratch-boundary game
also verifies a clean scratch epoch inside its Cache rebuild. Six
child counts before and after detaching alternate children and
loading the save gave 72 matching observations on each target.
The native comparison refused the skipped call and a substituted
answer. The 17-child case retained eight inherited poses after
detachment and eight after load. The three tests passed on every
native arm and Wasm at 33/55 approved, 22 residual. The automatic
sweep rejected all 82 changes with no timeouts.
The production build in core.43kKiTUR approved 7,044/12,739 checks
per target with 5,695 residual checks. It exported the same 825 public
Wasm functions in 542,358 bytes. The affected five files account for
4,422 lines already present in the union of waiting paths.

## Closed presentation and view callbacks

[observed] The Field game from tests/present_cost.rs has a fixed
dense prefix with one Seen value per entity. Its retained row is
directly addressable. Prepare the arena before writing any active
values. In a combined loop the standalone native tests passed but
Wasm reported a Lean cutpoint failure in gc_calls_present. Separating
reservation from publication allowed both targets to verify at
52/102 with 50 residual checks. The resize Scene in tests/view_resize.rs
has one numeric overlay. A missing anchor or bad safe area leaves
both the old overlay and the old camera intact.

[observed] Three imported tests passed on native and Wasm. Six Field
sizes including 1,000 and 64,000, nine presentation frames and three
view callbacks produced 228 matching Rust words per target. The test
counts actual reads of retained rows and checks no new rows appeared.
It does not measure allocator calls or the ignored 120-frame timing
test. Frames owns those checks. Both skip and replacement were refused.
The sweep rejected 96/101 with no timeouts. Two changes affect a tag
handled by an earlier return, and three alter the spare row fields
overwritten on first publication. See shared/mutation-survivors.tsv.
The joined module in core.2WLftmuY approved 7,051/12,750 on
both targets with 5,699 residual checks per target. The Wasm
module exposed 825 public entries in 542,358 bytes. The affected
six rows total 4,157 lines. The fixed-prefix proof is limited to
the Field game. Views with a rig and dynamic declarations retain
their own validation and lifetime requirements.

## Pending input and held moves

[observed] The pending and held directories each own a dense active
prefix of GcPendingRow. The payload is a nonzero token in a separately
retained immutable event batch. A directory can be copied without
assuming that events or their payloads have addresses stable across
arena growth. An insertion reserves before consuming held moves and
reports the number of earlier argument changes. Primary pointers
ignore the unused contact field. Contact pointers match it.

[observed] The first automatic sweep rejected 146 of 151 changes.
One change stalled a decrementing loop, so the final traversal uses
a bounded offset. An exact-capacity copy and two additional event
shapes exercised the remaining four changes. The second sweep refused
150/150 with zero timeouts. Four tests passed native parity and Wasm
at 29/64 approved per target with 35 residual. The original held
move code produced 72 matching observations on each target. Both
skip and replacement failed the comparison. The four paths account
for 4,057 lines and still require an owning event batch at their calls.
The joined build in core.TUowIL72 passed on both targets with
7,056/12,775 checks approved and 5,719 residual checks per target.
The production Wasm module occupies 542,358 bytes.
This build and sweep used compiler 335a4d45. The coordinator
advanced the pin to 3214567e during final Wasm compilation. The
build's frozen pair stayed unchanged throughout.

## Closed scalar argument dispatch

[observed] The evolving argument reader applies no field plan to a
scalar. The decoder dispatches on the registered body. GDReader.ty
returns the decoded word, keeping the read bits of noncanonical NaNs.
Encoding uses Game Data's canonical bits. The import helper extracts
the existing reader and codec from Delivery and the number and
description functions from History. The flat World join includes the
two helpers because it has no History module. Core links each once.
The import probe supplied dependencies for all 49 layouts and accepted
37 on 3214567e. Both standalone World targets verified with 1,339
checks approved out of 2,492. The isolated codec passed two native
parity and Wasm tests at 174/209, with 35 residual checks.

[observed] The sweep rejected 106 of 109 changes, with no timeouts.
One widened a precondition beyond every registered game. Both other
edits changed the unused size parameter of the end-of-input operation.
See shared/mutation-survivors.tsv. The seam applies to five remaining
paths with 3,842 lines. Aggregate codecs, named shapes and migrations
still need separate operations.

[observed] Seed 0x46edc70abe60752f produced 1,000,008 scalar inputs
including every one-byte bool, truncations, trailing bytes, signed
zero and multiple NaN payloads. Native and Wasm each matched the
original Reader and Writer for all 257,061 accepted values, 240,988
early ends and 501,959 invalid inputs. The comparison includes payload
bits, canonical output, error variant, byte position and complete
display bytes. Both bypass controls failed at input zero. The twelve
shared suites passed 42 tests on all native arms and Wasm.
The joined build in core.zQPBreNT passed on both targets with
7,279/13,090 checks approved and 5,811 residual checks per target.
The production Wasm module occupies 572,062 bytes.

## Typed look reads

[observed] An erased committed box can be empty, contain the requested
type or hold a different type. The original implementation evaluates
both as_any calls before attempting the typed read when the previous
value is visible. An empty previous value can therefore fail even on
a current type miss. Hidden previous boxes stay unread.

[observed] The test compiles the original Buffer and typed helpers for
two game types. Three current states, three prior states, two visibility
choices and two requested types give 36 cases. All 144 words matched
on native and Wasm. Empty boxes gave the original message. Short
destinations and mismatched handles were also tested. Both bypass
controls failed. Two tests passed on every arm at 37/64 approved and
27 residual per target. The sweep refused 52/52 with no timeouts.
Four waiting paths account for 3,734 lines.
The joined build in core.pcJnFR46 passed on both targets with
7,284/13,095 checks approved and 5,811 residual checks per target.
The production Wasm module occupies 572,062 bytes.

## Instance key storage

[observed] For Owner::Instance the scope tuple sorts before the
canonical byte key. In particular an empty key is valid, a prefix
sorts before a longer spelling and byte 255 is unsigned. The handle
is stable through payload compaction. Each registration and pending
declaration must keep its own claim while retaining the token.

[observed] On compiler 335a4d45 the unchanged implementation rejected
98 of 100 edits in the initial sweep with no timeouts. Removing the
early occupied-destination check still reaches the same refusal in
both downstream claim operations. A stale token check was missing
after a slot had been reused. With the new assertion, the edit
suppressing the live-claim guard failed test_gc_key_retire on all
three arms of 3214567e. The four waiting files contain 3,723 lines.

[observed] All 576 ordered pairs of 24 Rust Owner values matched
on native and Wasm, including both extreme scopes, duplicate keys
and embedded zero bytes. Skipping and replacing the K answer both
failed. The shared harness requires a completed version 2 report for
each named file, all three arms, exact test names without duplicates,
all statuses passed and no entry errors. Six malformed or incomplete
reports were refused. Every Wasm test count is checked against the
corresponding native count. The join passed all 46 shared tests.
The joined build in core.JqxcjymQ passed on both targets with
7,290/13,111 checks approved and 5,821 residual checks per target.
The production Wasm module occupies 572,062 bytes.

## Registered capabilities and checkpoint restore on 3214567e

[observed] The waiting files are src/registry.rs, src/world.rs,
src/checkpoints.rs, src/save.rs and tests/poison.rs, 3,315 lines
in all. The new arena holds the closed capability bodies and their
state. It rejects duplicate names, preserves type lookup order across
two Counter factories and leaves the Tally word intact on an interrupted
restore. It does not own arbitrary user effects or the Probe tick log.

[observed] The first constructor matched 120 Rust observations, but
two of 124 mutations survived. One changed an overwritten initial
value. One changed the answer after a refused allocation. Returning
the same failure from the duplicate and allocation paths and using
one constructor removed both sites. The version with Double rejected
all 130 seeded edits with no timeout. The two three-arm tests and
Wasm tests passed. Each build approved 37/88 checks with 51 residual.
The Rust fixture imports the original poison Tally and both Counter
registration orders. All 120 observations matched on native and Wasm,
including the interrupted restore and retry. Both the skipped call
and replacement answer failed the comparison.

The same implementation supplies the separate checkpoint and restore
callback request for three of those paths, 1,879 overlapping lines.
Those calls are covered by the same comparisons and mutation sweep.
The game-defined Door, Follow and Stranger use Pages accounting and
require a distinct binding. No row changes status on publication.
The joined build in core.2Y2vdDF3 passed on both targets with
7,304/13,125 checks approved and 5,821 residual checks per target.
The production Wasm module occupies 572,062 bytes.

## Math interpolation and Store page providers on 3214567e

[observed] The merged e8e8008207 contains Math's interpolation graph
and Store's loans and initialized slots. oracle/providers.py compares
all three copies with their owners before every build. The join
includes the bodies once each. The two Store consumers are unchanged.
The Math consumer adds a Core trace using motion/sampling.lsrk,
including all five curves and both precision modes at the u32 carry.
The test crosses a track start, distinguishes exact endpoints from
normalized interiors and compares two colour channels and four
quaternion words for each of 60 samples.

[observed] All 360 observations from the original Track::at and
Track::at_fraction matched on native and Wasm. The missing call
and changed answer both failed. Four interpolation tests passed
with 155/198 approvals. Three loan tests passed with 22/37 and
four slot tests with 16/47. Each ran on all three native arms
and Wasm. Their underlying implementation files remain unchanged.
The new Core test links the owner's exact implementation. No
mutation result is claimed here for the upstream files.

This publishes the Lerp request for src/looks.rs with 1,222 lines.
Open typed Store operations remain listed in NEEDS.md. Byte slots
do not represent destructors or native references. No additional
files are complete based on these checks.

[observed] All 18 native reports matched the discovered source test
names. Four same-count substitutions of a different name in the
interpolation, loan, slot and instance reports were rejected. The
first Rust trial used a missing Quat constructor. The K test passed
an immutable slice for an output. Explicit Rust fields and a mutable
K slice corrected the consumer. No provider changed.
The joined build in core.F4fxNk9Z passed on both targets with
7,379/13,254 checks approved and 5,875 residual checks per target.
The production Wasm module occupies 572,062 bytes.

## Retained look deadlines on 3214567e

[observed] The callback covers four partial paths with 3,315 lines.
It owns the maximum over a retained prefix of tracks, checked end
arithmetic and the Fragile countdown. The boxed look must still be
live. Empty boxes bypass dispatch and a successful tick zero differs
from no deadline. The caller retains the clock fields with the claim
and the callback state with its registration.

[observed] The first sweep rejected 85 of 87 edits. A descending
pair exposed the unconditional assignment to latest. With this test
the second full sweep rejected 86 of 87, with no timeouts. The sole
remaining equality case writes the same tick and is documented in
shared/mutation-survivors.tsv. The original Still, Timed and Fragile
bodies supplied 148 words, including 64 ordered pairs and nine calls
that cover failure and retry. The Rust fixture uses the Core reexport
of the original Store trait.
The joined build in core.OOmC7B5a passed on both targets with
7,384/13,262 checks approved and 5,878 residual checks per target.
The production Wasm module occupies 572,062 bytes.

### Separate the private Schema reader from the production reader

On 3214567e the b60fa6fb0a combined run passed Delivery but Schema's
private replay rejected duplicate base_digits. It imports both
base_digits and base_scalar. Generate the same shared text implementation
with only those identifiers scoped, and compare the generated source to
the vendor files on every build. The next replay reached GDReader.absolute
in the current game/data/slots.lsrk. The production Delivery reader predates
that field. Supply the record and codec from the same Game Data revision
to Schema's private checks through base/schema.join. Capture Schema's fresh
evidence from that private tree. No assertions, answers or compiler flags
change. The first 12 focused native text checks passed on all three arms.
The joined build in core.BiBJg31u passed on both targets with
7,384/13,262 checks approved and 5,878 residual checks per target.
The production Wasm module occupies 572,078 bytes.

### Render owner across jobs

The comparison probe clones the original Rust owners, drops the initial
vector and compares all 256 pairs. The K client independently constructs
entities, repeated keys and reversed prefix order, retains the job claims
and releases the sources. The resulting order and equality matched on
native and Wasm. Empty claims, saturation, stale slots and world versus
view zero have direct tests. Both bypass controls were refused.
The joined build in core.kxX8taLz passed on both targets with
7,400/13,280 checks approved and 5,880 residual checks per target.
The production Wasm module occupies 572,078 bytes.

### Follow the Schema fixture owner after integration

The isolated check at d4b296be60 passed 199 native replay tests, the
generated suites, the original Core suite (887 passed, 19 ignored) and
16 Drift tests. The coordinator's next Schema update pins the fixture
revision and checks prelude names itself. Retire the temporary staging
tree and scoped prelude. Keep both new scalar tests and the ten upstream
text tests in the base harness. Delivery keeps the original reader.

### Sim publication and read lifetime

Use the original Field game in present_reads.rs with six Transforms.
Two edits each change indices 2 and 4. Collect clocks, pose bits, the
changed page, marks and first/last interval on four presents, including
an unchanged frame. K consumes the corresponding publication records,
retains and filters marks, and retries each read with a fresh ticket.
The 64 observations matched on native and Wasm. Both controls failed
as intended. Direct tests include an absent marked pose, width 64,
the highest 512-row page, sparse runs and a replaced lifetime.
The joined build in core.rlD5bni5 passed on both targets with
7,553/13,545 checks approved and 5,992 residual checks per target.
The production Wasm module occupies 592,820 bytes.

### Camera publication and rig history

Compare 16 observations of the original rig/rig.rs Scene, both with and
without a rig, including a repeated tick, a manual shot, a cut and a
return to the hidden rig. The 96 words matched on both targets and the
two bypass controls were refused. K also checks the lens boundaries,
each component's effect on predecessor visibility, NaNs, signed zeros,
invalid update atomicity and loan invalidation.

### Registered boundary hook

The World hook captures ticks before an error, preserves the read-only
boundary and retires the Dropper at teardown. Three K tests and 112
Rust observations matched both targets, with skip and replacement
refused. Two additional allocation refusal checks closed the first
mutation gaps. All 48 faults failed in the second sweep.

### Detached presentation proof

The root captures a physical slot prefix, dependencies and pending
breaks with independent retains and unwind. Five tests and 120 Rust
observations matched on both targets. Both bypasses failed. After
strengthening the failure and cleanup cases, the second mutation run
rejected all 143 edits, including the 14 missed in the first run.

### Scoped look changes

The Rust oracle runs the Hinted game in tests/hints.rs. It first
retains a cursor across two presents and reads an added row after
its removal. A third present reuses the physical slot. The next
read starts over, then an entity changes with a visible predecessor.
The K comparison uses the retained owner and value pools with real
Sim loan expiry. All 54 observations matched both targets. Both
bypass controls failed. The direct path checks a slot and birth.
The independent search takes no slot or event.

### Renderer mutation controls

The owner sweep rejected 126 of 135 seeded changes. Four empty-key
and stale-order mutations failed the strengthened tests. The remaining
five are equivalent for live claims. Camera rejected 197 of 202.
Testing maximum finite horizontal shift, the cut flag and a post-clear
loan rejected three more mutations. Two low mantissa masks leave the
infinity comparison unchanged. Both updated drivers passed on all
three native arms, executed on Wasm and matched the original vectors.
See shared/mutation-survivors.tsv for the individual equivalences.

### Store shared dependencies

The new Store publication supplies all six operation families previously
requested in NEEDS.md. Vendor the seven defining modules, including the
Kind prerequisite, and the original import tests. Store retains the
type contracts. The lead makes the files available in the common join
without modifying another group's code. Cross-file availability alone
does not promote a Rust path. The live game-specific bindings still
belong to the groups listed in LEAD-NOTES.md.

[observed] All 23 Store import tests passed on three native arms
and Wasm in core.QMwaNBIB, bringing the shared total to 104.
The Store meter and World's Store snapshot both define GsPresentWork.
The two assemblers compare all 15 fields before omitting the World
copy from the combined source. Standalone World clients still keep
their own definition. The 3,030 Core and 1,088 World declarations
were unique. Changing gathered to u32 in one source and adding a
second GsWorkBank in a private fixture each stopped assembly.
The Core source after factoring out this check matched the build's
joined.lsrk byte for byte.

### Renderer read bounds

The initial Sim mutation run refused 271 of 307 edits. Changing the
range increment to zero timed out on a present run. Of the 35 surviving
edits, two preserve both integer quotients for the accepted widths.
See shared/mutation-survivors.tsv. Two additional tests cover reused
page and pose storage, exact mask lengths, one-byte arenas, clipping
at adjacent pages, and independent generation and view changes.
A directed replay over every matching operator and literal position
rejected all 41 non-equivalent edits tried, covering the other 33
survivors. The five tests passed on all native arms and Wasm, with
93 of 143 checks approved and 50 residual per target. The original
64 observations and both negative controls still match.

The renderer join at 344c7c34ea in core.gucLuRbL produced a native
archive and a 592,820 byte Wasm module exporting all 881 ABI functions.
Lean approved 7,640 of 13,658 checks with 6,018 residual per target.
The earlier camera, boundary and proof joins passed both targets
with respectively 7,585/13,579, 7,589/13,585 and 7,613/13,627
approved checks per target.

The LookChange sweep rejected 147 of 154 edits. The added test
exhausts the log arena, checks the empty before token on a matching
serial and expires an instance claim under a live ticket. Six more
edits failed in the directed replay. The remaining threshold edit
leaves invalid restart 3 unchanged. Four tests passed on each native
arm and Wasm with 117 of 211 checks approved per target. Both controls
were rejected and all 54 Rust observations still matched.

### Store join with all four renderer providers

The joined build in core.QMwaNBIB passed on both targets with
7,773/13,989 checks approved and 6,216 residual checks per target.
The production Wasm module occupies 592,820 bytes.

### Game Data shared providers

Core copies the four Game Data files and three client tests unchanged.
The modules bring private copies of Data helpers. The single-file
projection prefixes their private declarations and references in code
to retain module scope. It leaves byte literals, public Gds identifiers
and fields intact. This keeps Delivery's earlier GDReader and its
users independent of the newer private layout. The provider check
compares every copy with the owner before assembly.

The data.sh check rebuilds the Rust vectors offline, checks the golden
answers and uses Game Data's replay generator. The driver calls Core's
projected bodies beside Game Data's own public declarations. The nine
families cover 2,048 inputs and 14 altered answers. Separate import
drivers check the original sibling modules. The interfaces expose
events and references. Per-game construction, migration callbacks,
claim retention and destruction stay with the consuming groups.

[observed] All 36 replay tests passed on three native arms and Wasm
with the 2,048 original inputs and 14 altered answers. The Wasm replay
build approved 2,252 of 5,112 checks with 2,860 residual.

### Registered capability codecs

The two Counter registrations, Double and Tally each save a little-endian
u64. Probe and Dropper save nothing. The registration selects the load
callback and a separate finish step checks the remaining bytes. The
staged slot changes on a complete u64 even when the end check then
fails. A short read leaves the previous word unchanged. The caller
owns detached-world rollback and section name validation.

The Rust observer compiles the original six bodies and varies the
section length from 0 to 9, then saves the result even after refusal.
Both K import tests passed on the three native arms and Wasm. All 300
observations of error, cursor, error position, length and bits matched
on both targets. Both negative controls failed comparison. Lean
approved 199 of 271 checks per target with 72 residual.

[observed] The capability codec mutation run refused 54 of 55 edits
without timeouts. Its finish operation ignores the size argument,
as recorded in shared/mutation-survivors.tsv.

### Renderer client across a failed publication

The combined client imports the nine sibling modules and uses all four
interfaces in a single transaction. It reads a view event using a direct
loan and a key search, compares the signed-zero camera and pose bits,
abandons the first attempt, retries and retains an instance key past
the commit. Prior cursors, expiry and release are checked together.
The new test passed all three native arms and Wasm. Lean approved 116
of 191 checks per target with 75 residual. The focused suites remain
the Rust comparisons. The joint client tests the K ownership protocol.

### Renderer compatibility and joined evidence

The first published declarations from c3e350bf3b, 320d25c5e1,
5852af0a40 and 344c7c34ea supply the compatibility list in
oracle/renderer.tsv. The build checks 55 declarations in the four
renderer modules and nine dependent record layouts. In a private
checkout, swapping camera fields, changing a change argument label,
widening a payload field and removing a read edit mode each failed.
An additional function passed. No implementation bytes are frozen by
this comparison.

The separate World production join built with the new shared modules
on native64 and wasm32. Lean approved 2,467 of 4,806 checks per target
with 2,339 residual. Its Wasm size was 87,574 bytes. The 37 shared
test drivers passed 121 tests on three native arms and Wasm, including
the combined renderer client tested after the production snapshot.
The four focused renderer suites account for 15 of those tests and 470
Rust observations. The independent clients refused all eight skipped
calls or replaced answers. The K-only joint client adds one more test.

### Roll baseline on Update 7

[observed] The [raw pairs](oracle/base/bench-3214567e.csv) from
check.sh bench record a warmup and 15 shuffled rounds of one million
growth rolls each. Rust, K and the repeated Rust measurement returned
checksum 3377166750727705179 in every round. Their median times were
44.873, 24.905 and 40.219 ms. Process peak RSS medians were 2,304 KiB
for all three. Relative to the first Rust measurement the paired K
quartiles were −64.12%, −56.00% and −34.78%. The repeated Rust
quartiles were −55.21%, −1.64% and +49.11%. This heavily shared
machine showed considerable timing variation. These samples cover
only the roll operation.

### Production join on Update 7

The 266-source join at f3d57a307e matched the verified production
source byte for byte. The build produced a native archive and a
Wasm module with all 881 public ABI functions. The renderer clients
use sibling imports so arena loans stay within K.
The joined build in core.khUxgROA passed on both targets with
8,526/15,610 checks approved and 7,084 residual checks per target.
The production Wasm module occupies 592,820 bytes.

The separate run of all group checks at 344c7c34ea still needs
a combined receipt. The per-group ledger remains at 26 complete,
45 partial, 83 replayed and 12 untouched paths. Publishing providers
does not measure adoption in another crate or complete the remaining
per-game bindings.

### ColumnEntry.kind on 3214567e

K computes the concrete Store registration and page layout from a
game declaration. The page calculation is a byte copy of
game/store/base/page/layout.lsrk checked by oracle/providers.py.
The production join removes its two ABI markers. A sibling consumer
can import the original file. No Core type or Store field changed.

The Rust probe compiles the original lists in tests/data.rs,
tests/dense/twins.rs, tests/scratch_boundaries.rs and tests/miri.rs.
It invokes ColumnEntry.kind for ten types at 64 and 512 rows and
checks the associated name. The 240 words include registration and
shape presence, page_bytes, Rust type traits, Layout::extend against the
eight presence words and the caller's shape handle. The concrete
Clone selections come from the lists. The handle is opaque and this
test does not check shape contents. Both native and Wasm matched.
The native check refused skip and replacement. Two tests passed on
all three native arms and Wasm with 49/77 approvals per release build.
A fresh sweep refused all 60 edits to columnkind.lsrk with no timeouts.
The unmodified Store source retains its owner's mutation responsibility.
The waiting paths remain partial until their consumers use the provider.

### Group joins at b7a761e2b9 and 8217539344

The 268-source production join at b7a761e2b9 passed both targets
with 8,540/15,625 checks approved per target and 881 Wasm exports.
Its 38 shared clients passed 123 tests on all three native arms and
on Wasm. This check built without the Rust checkout.

The isolated Views adapter at 8217539344 failed with LSR0102
on GsPresentWork and gd_describe. Its standalone projection now
omits the meter and argument wire providers that require additional
dependencies. The original Views adapter then built with 3,663/6,798
approvals on native64. World selects both explicitly and the generated
World shared source is byte-identical to the one at b7a761e2b9.

Content's isolated checkpoint replay still combines History's selected
providers with a second copy of shared code. The resulting duplicate
GcLookBuffer and missing Data helper failures are recorded in
LEAD-NOTES.md. Removing the extra copy in scratch passes 3/3 tests
on all three native arms. This result is diagnostic only.

### Parsed directory on 3214567e

The shared provider consumes Saves' validated offset triples, keeps
the original shape wire and capability names, and materializes each
compact section independently with Core's decompressor. The sibling
provider selects existing declarations and bodies from the production
sources and exposes the two numeric result layouts. The aggregate
join still defines the parser and decompressor only once.

The private Rust Parsed::read and LZ code are copied from the pinned
source into the oracle workspace. Six generated saves cover versions
3–5, overlapping column and resource IDs, packed and compact sections,
content digests, the setup argument fallback, an empty capability name
and a multibyte name. Both targets matched 312 words, including hashes
of the returned payloads and wire shapes and the Cow ownership modes.
The native client refused both negative controls. Two tests passed on
all three native arms and Wasm with 368/605 sites approved per target.

Five of the first 89 edits survived. The new tests exercise a final
truncation after reading the entries, a failed header with usable
storage, an exact-fit directory and an oversized resource range.
Widening the end calculation to u64 avoids a redundant empty-range
branch. All 87 edits of the revised file were refused without timeout.
Whole-save input beyond one K slice, game-specific value decoding and
adoption are separate work. The five paths stay partial.

### Publication projection on 3214567e

The shared provider specializes the Projected trait object to Rows.
It uses the original Looks directory action with an interned static
name, a pinned value token and a detached K arena. Clone copies the
directory, pending edits and retained events. It does not duplicate
immutable bytes. The presentation owner supplies the committed slot for
a set and keeps the underlying table alive.

The Rust observer compiles the original Projection trait and Rows
implementation, including the release Names directory. A fixture
lends committed Published values by slot. Over nine turns the observer
compares 264 words covering live order, directory lookups, births,
retained log, repeated withdrawals, empty turns and reintroduction.
The first test assumed a one-byte arena could hold one row. The three
native arms rejected that assumption. The corrected test checks the
empty failed destination and checks initialized spare cells after a
successful reserve.

All six tests passed on three native arms and Wasm. Native and Wasm
matched Rust. Skipping and replacing the call both failed the client.
Lean approved 56/118 on each target. The last sweep refused 196/200
edits with no timeouts. The four equivalent edits are listed in
shared/mutation-survivors.tsv. Earlier runs had untested refusal paths
and timeouts in loops. The final version bounds those loops and tests
extent overflow, reserve failure and publication with invalid state.

The preceding joined check at 9225a147e2 covered 269 sources, 125
shared tests and 39 clients. Both targets approved 8,548/15,650.
The 592,838-byte Wasm module exposed 881 functions.

### Sealed Blob claims on 3214567e

The shared slot binds a pool claim and digest to the schema lifetime,
resource ID and slot. The K reader exposes the sequence after its
length prefix and resolves its current offset after compaction.
The fixture uses the supplied game, registration, source, resolver
and edit from tests/content_initialisers.rs unchanged. It observes
Sim::inspect on actual saves and compares Rust pointer equality with
slot and generation equality in K. The original snapshots remain
alive while addresses are compared.

Four Blob lengths and nine checkpoints, admissions, opens and restores
per length produced 252 observations on each target. The test also
checks exact claim counts, final retirement and unchanged revisions
on identical restores. The first sweep left three edits. The revised
tests include an exactly full pool and a malformed three-byte root.
All 90 edits were refused with no timeouts. This specialization does
not supply open game makers, custom drop behavior or a Rust borrow.

All three tests passed on three native arms and Wasm. The native client
refused skip and replacement. Lean approved 134/205 on each target.

### ResourceEntry.decode and AnyResource on 3214567e

K holds the raw value bits in an owned payload and creates a new
claim with independent storage on clone_rc. The observer calls the
actual ResourceEntry.decode, as_any, clone_rc and encode from the
lists in tests/data.rs and tests/content_initialisers.rs. Table, Blob
and Seen exercise every truncation, a trailing suffix, an empty body
and a malformed count. The Table input includes two distinct NaN
patterns, signed zeros and infinity. Rust reads the raw bits and
canonicalizes only on write. The 49 cases compare 441 words including
positions, error offsets, raw and encoded hashes and distinct clone
identity. Both skip and replacement were refused.

Eight of the first 131 mutations survived. The second version computes
the position of an incomplete float from its fixed width after the
count check. It also checks malformed payload extents on encoding.

The next sweep left one change to the reason on a short float.
A check of that reason brought the final result to 136 refusals in
136 edits with no timeouts. All three tests passed on three native
arms and Wasm, both clients matched Rust, and Lean approved 209/309
on both targets.

### Migration hook dispatch on 3214567e

The hook owns selection of preparation, the load_ready loan, identity
acceptance, and the precedence of the two registration errors. It uses
Saves' header and path functions with the checked registration's source
list. Typed field migration, reporting and game defaults stay with
their respective operations.

The Rust observer exercises six actual Game registrations across five
saved identities. These include two direct paths, a chain in reverse
order, matching and nonmatching content, invalid identities, a cycle
and both registration errors. Ordinary and reported loads cover even
a listed path without edits. The observer compares the identity of
the re-saved Sim and its acceptance callback on success. Both targets
matched 450 words. The native client refused skip and replacement.
All three tests passed on three native arms and Wasm. Lean approved
54/82 per target and the sweep refused 70/70 edits without timeouts.

### Data provider change at aa4e82d684

The first combined check at 01cf81d94c refused the previous copy of
shared/records.lsrk. The provider appended four records. Its shape,
value and diagnostic bodies were unchanged. Core now checks the
extended client tests and imports the field and sort modules and
their tests byte for byte. The join isolates the two new modules'
private copies by the same name projection as the older modules.

The fresh Rust harvest then failed Data's committed comparison.
All 2,814 existing sampled controls matched in order, and the extra
243 were exactly 216 gdssort and 27 gdsfields rows. The Data commit
left oracle/golden.txt unchanged. Core checks the digest of all
3,057 sampled rows and runs the provider's original golden check
against all 2,814 old controls while that exact file is present.
A refreshed provider file is compared to the whole stream. Changing
one byte in each of schema, gdssort and gdsfields refused the input
in three independent probes. The replay still uses the full harvest.

The 273-source build at c30eaaa681 passed on both targets, with
8,592/15,738 sites approved, 7,146 residual and 881 Wasm exports.
Its 43 clients ran 140 tests on all three native arms and Wasm.

At 9ef23ce215 the expanded Data projection passed 48 tests per
target, including 22 altered cases and 26 pages of 2,319 Rust
vectors across 12 families. The Wasm replay approved 2,400/5,443
sites. The independent import drivers passed 151 tests across 45
clients on three native arms and Wasm. Of those, 22 exercise the
Data modules. This is separate from the full joined Core build.

### Fixed-vector sweep receipts, December 16

From 02:55 UTC the coordinator caps a pass at 40 faults per file.
Two larger jobs already in progress were stopped. Their partial
outputs earn no credit. For a changed shared client with a Rust
trace use bash shared/sweep.sh "$out" NAME from Core, with the
generated shared directory from the build. The fast command runs
only its optimized Wasm tests and fixed comparison. The surviving
cases also run all native arms. Stop at the first rejection.
A timeout cannot enter the receipt. An equivalent result needs
a matching line in shared/mutation-survivors.tsv.

The joined check verifies hashes of the test, all reachable modules,
both vector files, the applicable JS client code, compiler pin and
both binaries. Six earlier completed sweeps had larger samples. Their
original receipts were recovered from the isolated input trees and
audit tables after comparing the exact K, vectors and JS test bodies.
Only the relative vector directory changes in the isolated client.
The script stores the original audit hash and per-edit decisions.
Appending one newline to the vendored payload in a scratch copy
rejected the cached result. No such jobs run in the shared build.

### Registered Shape and About on 3214567e

The same three resource bodies used by the decoder build the wire
header, validate the name hash and install their declaration into
Game Data's graph. The original ResourceEntry callbacks provide both
Rust oracles. The 111 words compare the shape wire bytes, name hashes,
tags, defaults, forms and item kinds. Table has a named sequence of
floats. Blob has a renamed positional sequence of bytes. Seen has one
positional byte. Mutating a graph ID leaves a second independent
declaration unchanged. The short byte storage probe succeeds on a
retry with exactly 33 bytes. Both native controls were rejected.

Two tests passed on three native arms and Wasm, with Lean approving
567/1,339 on both targets. The old full pass on the prior records
file left 14 edits including unused metadata parameters and spare
storage. After the provider refresh the capped pass refused 39/40.
The remaining Plain parameter has no effect, as recorded in
shared/mutation-survivors.tsv. No timeout counted as a refusal.

### Presentation dependency recording on 3214567e

The sibling generator selects the public entity layout and Reads'
original state, admission, routing, miss, mark, record and teardown
functions. The shared step operation dispatches a single effect to
the appropriate loan and reports its retry target. The original
gc_read_acquire returns GcProgress, which contains a private sum.
The new cursor exposes each dependency to Frames with a scalar
status. It counts u32 spill words and bits separately and computes
slots in u64. An attempted u64 counted loop was rejected by the
compiler. Counting the words then the bits also avoids a narrow
slot limit.

The observer uses the original Rust Dependencies, Recorder, before
and Recording::drop with fixture world clock and wake pointer.
It uses the original Store trait and contraction function. Debug
assertions on the observer enable the real miss faults. Twelve
presentations compare the owner and non-owner paths, outside reads,
same-index stale generations, repeated requests, earlier wake,
a caught unwind and three fault masks. The two clients check 1,572
words including the two padded banks. Both skip and replacement
failed the native comparison.

All four tests passed on three native arms and Wasm, with Lean
approving 117/174 on both targets. The first run exposed short-loan
and high-bit gaps. The final tests resume changed_subtrees after a
full active bank and walk masks at slots 62, 63, 126 and 127.
The capped sweep refused 37/40 edits with no timeout. The remaining
edits only scan already consumed or zero bits. See the shared ledger.

### World frame clients and the standalone codec closure

On the frozen build at 390cfb8a83 the first World staging replay
failed with LSR0102 for gc_saves_name. The Saves parser now calls
the comparison in plan.lsrk. The five direct World parser clients
include that exact declaration privately, while the scratch edges
client obtains the parser and the comparator together from History.
That exposed three missing scalar codec operations in the standalone
History closure. All current default callers of oracle/shared.py
supply the History wire helpers, so joined() now includes the codecs.

At compiler 3214567e the repaired staging client replayed all 2,456
original bytes in Wasm with 886 of 1,500 sites approved by Lean. The
native test passed on all three arms. All ten targeted faults were
rejected. The generated checkpoints, notes, drift and scratch restore
modules passed laser check. These targeted results leave the full
World rerun outstanding.

### Held one-word look rows

The Rust fixture extracts LookRows set, get, work and Sim::lend_look_rows
from the pinned game, with the authored Style, KEYS and two baked entries.
A small Sim fixture supplies the scopes. Eight loans contain 1, 8, 8, 64,
64, 64, 8 and 0 rows. The trace compares spelling and canonical value
hashes, typed reads, search and decode counters, ordered changes and the
length still observable through each prior loan. The K client uses a
sorted arena and a separate byte prefix for keys. Additional cases
exercise a forced equal-hash collision with a longer spelling sharing
the same prefix, type mismatches, publication after a failed allocation
and u32 extent limits. Arbitrary resource codecs remain with Content.

All four tests passed on the three native arms and Wasm at 3214567e.
Both release targets approved 271 of 473 sites. The clients matched
64 Rust observation words and rejected the skip and replacement seeds.
The fixed-vector sweep rejected all 40 sampled faults with no timeout.

### Blob maker registration

The pinned Computed game constructs a repeated byte from a u32 setup
argument. For 1, 8, 127 and 1,024 bytes the probe observes the original
resource, sets its current argument to 8,192, steps and loads from the
saved frame. It then starts the Supplied game with one more byte than
the computed length. The initial attempt selected the second supplied
digest, whose byte 29 violates setup's explicit check for 17. The
recorded probe uses the first digest as the author requires. It compares
the saved ID and digest, length, first byte and a rolling checksum over
the full value. It also checks E0495 on a computed edit with unchanged
save bytes and E0497 for the wrong argument game before setup.
The K tests separately cover metadata mismatches, missing sources,
malformed or changed candidates, resolver refusal and capacity retry.
No general-purpose Rust callback or batch transaction is claimed.

At 3214567e three tests passed on all three native arms and Wasm,
392 of 639 sites were approved on both targets and both clients
matched all 62 Rust observations. Skip and replacement controls
failed as intended. A new occupied-slot case caught a surviving
guard mutation. The repeated sweep rejected 39 of 40 faults and
the redundant temporary-length check is recorded as equivalent.

### Verifying unchanged World fault runs

I listed the fixed inputs for 58 World fault runs. Native vectors
live in their generated single-file test modules. Wasm comparisons
also read named binary cases, save files and hash traces. The wrapper
keys the results on the actual joined K, including all vendored and
shared definitions, so an unrelated provider cannot invalidate a
narrow replay. No Rust build or generator runs inside an individual
fault. The test scripts retain their specific failure criteria.
The input lists and the syntax of every refusal list were checked
against the previous complete workspace. Its older compiler receipt
was excluded from the new cache. An isolated control passed on an
identical second use and forced fresh execution after changes to K,
vectors, script and compiler identity. A failed subprocess left no
receipt. Altered results were rejected. The 03:17 UTC World check
uses the previous direct runners in its frozen snapshot.

### Admitted contact anchors

The two-contact fixture imports the pinned input/contacts.rs and
extracts ContactAnchor and the primary down and release edits from
input.rs. Each of 76 events checks visibility, presence, original
coordinates, both live counts, wire length and the hash of every
saved byte. Rust decodes each save again and checks the full Anchors.
Cases cover suppressed downs followed by visible moves, duplicate
downs, orphan events, independent slots, reversed insertion order,
both release forms, optional rays, signed coordinates and maximum
player and view keys. K grows and edits the typed rows directly.
A record arena cannot provide as_slice under 3214567e. The writer
therefore indexes the arena and reuses Events' scalar and held-row
emitters. The existing decoder remains responsible for incoming data.

At 3214567e all four tests passed on the three native arms and Wasm,
including each short destination for two primary rows. Both releases
approved 305 of 488 sites after trimming unused slice writers from the
import provider. Both clients matched 608 Rust observations and
refused skip and replacement. Cases for a disabled option and an
invalid retained slot caught two surviving mutations. The repeated
sample refused all 40 faults without a timeout.

### Held actions and edges

The observer extracts Held, Axis, Pending, Input, its admission and
finish routines and the PlayerInput readers from the pinned input.rs.
It uses the original contacts module. QueuedArgs is unit in this
fixture because no argument event is submitted. The same six keys
exercise an empty name, a prefix pair, UTF-8 and a shared spelling
on different players. Across twelve ticks the trace compares both
ordered edge lists, held and edge predicates, press windows of 0, 1
and 60, raw axis bits and the post-consumption buffered count.
Normal and folded intervals include repeated presses and releases
and a press and release in the same tick. The K directory retains
registered names across ticks. Arbitrary host input types, queue
sorting, the diagnostic tap tracker and pointer events remain
separate. A short edge arena can refuse without losing a down or
publishing only part of the folded release list.

At 3214567e the three tests passed on native and Wasm, with 280
of 535 sites approved for each target. Both clients matched all
180 Rust observations. Both directional controls were refused.
After adding cases for fresh row flags and teardown of a stale
claim, 39 of 40 sampled faults were refused. The last change is
equivalent because releasing a claim cannot increase pool usage.

### Detached Outbox images

Delivery's live owner exposes one digest and two canonical streams.
GcOutboxImage reuses Delivery's row projections and keeps the original
bytes, including the distinction between an absent source and an
entity with both words at their maximum. Each loan has a serial in
a reusable reader slot. Testing two concurrent loans catches a double
release by a stale copy even within the same snapshot generation.

The Rust observer uses Outbox::take and compares discard on a twin.
Six transfers cover empty streams, three emission ticks, four cuts and
an empty image after draining. For both sides of each cut, compare row
and byte counts and rolling hashes over all offsets and bytes. Also
compare the running digest. This checks 102 observations. The K-only
tests exercise malformed frames, retry after capacity refusal, borrowing,
slot reuse and clearing. End-to-end transport and typed reconstruction
remain with their consumers.

All three tests and all 102 observations passed on native and Wasm
with 336 of 547 Lean sites approved on each. Skipped and replaced
answers were refused. Five initial survivors prompted checks for the
33-byte cue, backing reuse, and invalid or copied loans. The repeated
sample rejected 40 of 40 faults without timeouts.

### PendingBreaks

The Rust index resizes through the largest entity number. Three
levels of 256-way links in K allocate only touched pages of 256
slots. A pair holds two slots so the last possible u32 index can
be addressed without requiring an arena of 2^32 elements. Each
lookup uses the Frames slot check against the live prefix. A drain
can leave a stale slot in bounds after unrelated insertions. Comparing
the actual entity index preserves first-insertion order in this case.

The Rust observer runs PendingBreaks::push over eight turns of 43
updates. It records counts and ordered index and generation hashes
after each update, at preview and after optional consumption. Separate
K tests cover sparse addresses through u32::MAX, short output, arena
refusal and slot reuse across takes.

Four tests and 720 Rust observations passed on native and Wasm,
each approving 27 of 68 Lean sites. Both altered client controls
were refused. Four initial survivors led to explicit parity checks
on the stored pairs and saturation checks on both allocators.
The repeated sample refused all 40 faults without timeouts.

### Wake selector

The callback is installed by Read::before. A spare directory stores
only its readers in group, tick and key order. The outside reader
retains its original bank offset. Two binary searches locate the
group range. The lower bound follows Rust's saturating successor.
At u64::MAX the group search can still return a maximum deadline,
while the strict outside predicate cannot cross it. The caller uses
Frames' separate full-pass policy on rewind.

The observer compiles wake_due and tick_key from Core, with the
original dependency enum and Store PreparedMap. Eleven tick pairs
exercise five groups with equal deadlines, an empty range, u32 rollover,
rewind and saturation. Check the outside selection and the count and
ordered target hash for each group, including an existing target.
The K tests also exercise disabled dispatch, malformed banks, short
output, spare reuse and refused allocation.

Two tests and all 121 observations passed on native and Wasm,
each approving 51 of 102 Lean sites. Both binding controls failed
as expected and the sample rejected 40 of 40 faults without timeouts.

### RigSlot dispatch

The observer compiles the original StoredRig, KeptView, install and
clear operations, camera selection, cut and two test producers from
view.rs. A small host provides size, safe area and anchor identity
and lends a real simulation Read on every visit. The external observer
uses Shot::new for the single non-exhaustive struct update in held,
passing the original camera, cut and suppressed motion expression. The Rust constructor
checks the lens and the host verifies that each producer kept its
orthographic lens. The K operations own the motion and previous
shot, using Views' install and projection decisions.

Twenty-two visits cover no rig, repeat installation, checkpoint copy
and restore, same-tick projection, a collapsed view, cut, handoff to
a different type, the stale producer and clear. The 198 observations
include returned and retained motion separately. K tests also check
the complete key including signed zeros and reject incorrect edit
types. This provider covers these producers. Arbitrary Rig dispatch
and host panic transport are outside this result.

Both tests and 198 Rust observations matched on native and Wasm,
each approving 80 of 91 Lean sites. Both binding controls failed.
The first mutation sample left the upper cut boundary unchecked.
After exercising the final supported type and a refused type the
repeated sample rejected 40 of 40 faults without timeouts.

### Scope declaration lookup

Run::declare starts by matching a previously published sequence in
order. A miss probes backwards through the used prefix below 84
rows. Starting at 84, the first miss constructs an AVL tree over
the existing keys. The K links use stable row numbers and a bounded
48-step path, following Game Data's u32 node bound. Comparisons use
the actual owner ordering and look id. Instance byte order remains
independent of insertion and allocation order. Payload references
stay live while the row is retained. The stages that update values
use the returned row number.

The observer compiles Run::declare and Declarations from
present/scopes.rs with the pinned Game Data OrderedMap. Only opaque
values and the unused parts of Resolved are omitted. Nine passes
produce 54 observations over 1,117 declarations. They include the
3, 83, 84, 83, 3 sequence from scope_turns, mixed entity and instance
owners, look ids near u64::MAX, retained order, a swap and an
unpublished retry. Check the prefix length, row allocation, indexed
and same flags, slot order and birth hints. Separate K tests check
the work bound at 1,000 and 8,000 declarations, scratch refusal,
retained-key ownership and AVL shape.

All five tests passed on native64 (optimized, sanitized and Pilot)
and Wasm. Both replay clients matched the 54 Rust observations and
refused skip and replacement controls. Lean approved 83 of 177 checks
per target. The first fixed-vector pass left five survivors. Mirrored
AVL insertions, exact turn counts and stale owner checks caught four
of those on the repeat. Of 40 sampled faults 39 were refused and one
equivalent sign test was documented. Neither pass timed out.

## Base fixed-vector refusals

The 29 base edits each run the single native fixed-vector test module.
No Rust compilation or generated corpus is involved in that stage.
oracle/base/sweep.py verifies the complete tests.lsrk, including joined
K and test vectors, the test generator, mutation script, verifier,
compiler revision and both executable hashes. It records only after
a successful sweep, verifies every edited file against its replacement,
and requires a named failing K test for every seeded edit. A warm
check requires the full refusal set with a matching digest. Force
a cold pass with GC_BASE_RESWEEP=1. The workspace keeps base-sweep.json.

The pinned run at 390cfb8a83 passed the unchanged 25 tests and
rejected all 29 edits. Its unmodified edit sources and failure logs
were checked against the corresponding single-file test program.
The warm result matched. Changes to each of the six inputs invalidated
reuse. A missing refusal, a damaged edit and a damaged failure log
were each refused without replacing a valid result.

### View overlay root

The root consumes published rows in Looks order, so its immutable
prefix doubles as a binary-search index. Ordinary events own separate
keys, since the current store might already have removed the row.
A restart borrows the row claims while enumerating Added notices.
Both routes pass the original birth to the change reader. Rendering
a previous value requires the current change serial. A stale ticket
invalidates both lookup paths.

A real Rust simulation uses the Seen declaration from hints.rs and
renders eight views with entity and keyed owners. It checks serials,
counts, current and prior values, missing owners and restart order.
The K client reconstructs the corresponding publications in its own
arenas. Its reader is deliberately cancelled after each view to
exercise a previous cursor, followed by full enumeration beyond the
two-publication log. Separate tests check ownership, invalid keys,
capacity retry, ticket retirement and stale births.

Both tests and 112 Rust observations passed on all three native arms
and Wasm. The skip and replacement checks failed as intended.
Lean approved 122 of 234 checks per target. The first fault sample
left seven survivors. Adding duplicate-token ownership, truncated
arenas, wrong-session and invalid event checks caught six. Looking
up the lower of two look ids on the same owner caught the last one.
The final run rejected 40 of 40 faults with no timeout.

### Checkpoint slot directory

A session-owned slot has a generation independent of the thirteen
provider pin counts. Reserving storage first avoids a fallible arena
push after pinning. History rolls back partial increments, including
aliased arguments. A dropped checkpoint becomes inaccessible before
its retirement callback. Only completed releases allow reuse and an
exhausted slot leaves the free list.

The observer uses the public Rust checkpoint and open operations
on an empty game. It retains six snapshots and opens pairs of
children plus grandchildren from eight selections, including two
snapshots at one tick. Compare clocks, confirmation and identity
relations. For the empty game, Rust compares equal saves and K
compares the corresponding immutable state fields. This is a root
identity and state check. General save bytes remain a Saves test.
K controls include stale generations, pin rollback, log suffixes,
an occupied retirement, refused lifetime allocation and interrupted
release.

Both tests and 88 Rust observations passed on all three native arms
and Wasm. Both negative controls were refused. Lean approved 90 of
135 checks per target. The original fault sample left eight survivors.
Checks of the reserved row, damaged directory, stale windows, invalid
release slots and last generation caught all eight on the repeat.
All 40 sampled faults were refused with no timeout.

## Migration definitions and plans

Each registration stores its ordered flattened paths once. A plan
borrows the selected step numbers and carries original and final
record ids and shapes. gc_paths_plan shares the Saves selector through
a visibility projection. The type checks implement Data evolution for
scalar leaves and one two-bool layout. Both renaming and dropping
preserve the current shape. A typed rewrite can change the leaf.
Invalid inputs stop planning before the first row is decoded.

The observer uses the public Registration methods and compiles the
original Plan::new and Plan::finish from save/migration.rs. Their
Schema parameter is used only by test instrumentation in Rust.
The fixture supplies an empty stand-in for that unused parameter.
The Data implementation, Migration values and Wire evolution are
the originals. Six registrations of earlier identities give 36
plans, including incompatible steps, a rename followed by removal,
a named rewrite and an empty continuation. K tests cover identity
conflicts, capacity, unfinished lists and digest-only entries.

Two K tests and 378 independent observations passed on all three
native arms and Wasm, with both skip and replacement checks refused.
Lean approved 50 of 119 sites for each target. Checking the flags of
a zero-step path caught the one survivor of the initial sample. All
40 faults were refused with no timeout on the final pass.

## Closed prepare callbacks

GcPrepare drives the load hook across a fixed argument plan.
The destination is a private loan. An invalid or dropped required
argument consumes the request, and the final handoff refuses an
unfinished sequence. The row alternative allows a removal. The
closed transforms operate on canonical u32, u64 or two bool fields.
This provider handles the typed boundary. Saves retains the parser,
section reader, writer and field report.

The public Rust client saves seven simulations with a queued change
and loads each through both Sim::load and Sim::load_reported.
It reads the resaved identity, current bytes via Sim::inspect,
pending arguments via Sim::holding, and the migrated and changed
record counts. It includes a current and a queued failure at
narrowing, the exact u32 maximum, and a named argument already equal
to the transformed value. The named step and Fields are extracted
from tests/input_current.rs. The test game binds Fields directly.
The separate Canonical custom decoder is outside this registration.

The first joined scan reported a duplicate GcTransform under
shared/paths.lsrk and types.lsrk. A diagnostic pipeline hid that exit
status in the local trial. The migration record is now GcMigrationOp.
The frozen pose record stays unchanged. The joined scan passed across
298 sources. The two paths tests and two prepare tests passed on all
three native arms and Wasm. They matched 378 and 126 Rust observations
respectively and refused each skipped and replaced call. Lean approved
50 of 119 and 237 of 353 sites per target. Fresh fixed-vector sweeps
refused all 40 path faults and 39 of 40 prepare faults. See the width
equivalence in shared/mutation-survivors.tsv.

## Resource capture sets

History can restore each slot using the payload pool. The shared
directory preserves the extra state in Resources::capture and
Resources::restore. An ordinary cached hash is excluded. Each sealed
hash is optional, including Some(0). A changed slot gets the supplied
revision and any captured content digest. An unchanged slot keeps its
existing mark and cache. Changed slots keep displaced claims until
the caller explicitly releases the batch. During a failed restore a
partial batch releases only newly acquired references.

The Rust observer compiles the original capture, restore, replace,
marked and is_present methods on their exercised fields. The fixture
uses Rc<u64> values in place of erased trait objects and the u64
revision representation. It uses actual Rc::ptr_eq and strong counts.
Eight slots include an equal value on a new allocation, two different
kinds of absence, unchanged references and an optional zero digest.
Two restores distinguish one replacement from a repeated visit.

One control test passed on all three native arms and Wasm. Both
release clients matched 292 Rust observations. Each bypass and
replacement failed comparison. Lean approved 51 of 153 sites per
target. After strengthening the controls the fixed-vector sweep
refused 39 of 40 faults. The remaining edit releases an empty
displaced claim and is documented in shared/mutation-survivors.tsv.

## Effective marks over two columns

The cache stores only nonempty changed words. Each row keeps the
effective presence mask separately so removal scans and present-only
passes share one set of probes. Sorted bases support binary search.
Separate iterators merge adjacent changed words into the enclosing
page span and enumerate individual hits without a sentinel index.

The Rust observer compiles MergeMarked and MergePages from Store's
marks.rs. It supplies explicit ordered iterators and a presence-only
Column fixture. Primary alone and both orders of the pair exercise
same-index updates, removal, gaps, full words and u32::MAX. For each
of two page widths it records counts and ordered folds of indices,
presence, page spans and point queries. The K control also checks
allocation refusal, duplicate and unaligned windows, malformed stamp
lengths, immutable seals and all four causes of read expiry.

One control test passed on all three native arms and Wasm. Native
and Wasm matched 42 Rust observations. Both substituted and skipped
calls failed the comparisons. Lean approved 46 of 101 sites on each
target. The first sweep exposed missing stamp-length coverage. After
adding both malformed sides, 39 of 40 faults were refused. An earlier
equality return makes the remaining comparison equivalent.

## Registered paged hashes

The Rust client compiles the original map and vector callbacks in
tests/paged.rs, Value in tests/paged/registration.rs and ResourceNested
in tests/declarations.rs. The latter uses the Data encoding with no
outer presence tag. The input exercises signed extrema, page splits,
overwrites, removal, zero, all four enum variants, optional values and
the absent resource digest. Each live value is compared cached and
uncached. K clears the slot between the first two passes so the
second pass reaches the page cache. A third pass requires a slot hit.

The K callback uses the existing World decision and finish records.
Signed keys use Pages' original sort bias. Indexed vectors sum
canonical hashes using wrapping addition. Their current contiguous
loan does not reproduce the Store tree's partial cache hits or work
counters. The registered nested form borrows canonical bytes supplied
by the record codec. This is a digest comparison only.

One control test passed on all three native arms and Wasm. Both
release clients matched 59 Rust observations and rejected the skip
and replacement controls. Lean approved 404 of 944 sites on each
target. The first 40 faults left three survivors. Testing a busy
page, dispatching directly on the World action and retaining the
publication bit eliminated them. The updated sweep refused all 40.

## Look bake at simulation startup

The Rust client compiles the original first and second Picture games,
AssetGame and MissingAsset from tests/look_bake.rs plus a game with
the default callback. Each probe checks the direct callback against
Sim::new. It reads both pictures after presentation and after a view.
The two listings use the same type and key hashes with different
payloads. The asset cases share a bake and differ in the game's final
description. Both refusal paths must return the same structured error.

The K callback uses the exact Content operations over a game-specific
directory range. It checks bounds and strict ordering before publishing
a scope. Controls cover wrong-game reads, truncated directories, equal
and descending keys, address overflow, missing assets and delivery
selection. The game still supplies its authored constants and schema
digest. This provider does not implement authoring reflection.

One control test passed on all three native arms and Wasm. Both
release clients matched 25 Rust observations and rejected the skip
and replacement controls. Lean approved 189 of 274 sites per target.
The fixed-vector sweep rejected 39 of 40 faults. The delivery-only
constants bit cannot affect a host listing. Its equivalence is in
shared/mutation-survivors.tsv.

## World receipt on 3214567e

The standalone run began with the World sources from 636ac6323c.
After its fixed vectors passed, header mutation 56 in tests/content.rs
line 370 allocated 129 times against a bound of 128. Two temporary
schema lists now share one buffer with 32 inline words and at most
one spill. The unchanged 10,000 mutations passed in isolation and
in the rerun of both adapter suites.

The constructor trace passed its immediate comparison. Two injected
failures later appended five lines to that same file. Move the
successful trace before the fault loop so the receipt checks all 56
lines independently. A repeated resource probe in the same directory
also appended to the old output. A clean resource directory matched
all four files. The scratch owner replay was joining stale Data text.
It now shares the adapter's source function. Repeating the 80 histories
and 24 edits restored the byte comparison against the live owner.
The scratch edit runner caches fixed-vector results only after checking
the tests, driver, histories, scripts, compiler pin and both binaries.

The resumed run issued the receipt after all these stages passed.
Both targets approved 2,607 of 5,084 sites. Core passed 887 tests
with 19 ignored and Drift passed 16. The replay recorded 30,982
events per arm and 1,024 rejected edits. The adapter refused 98
bypasses. Five more test paths have replay evidence. Their 1,417
lines leave 40 partial paths with 21,233 lines in the aggregate.

## Integration at 9103dc16d5

At the 05:21 UTC merge oracle/providers.py stopped on Math's lerp.
Field width propagation, sort refusal checks and both Data tests
also changed. Refreshing those five copies restored exact equality.
The provider check includes all 64 renderer declarations. The field,
sort and lerp clients passed 3, 4 and 4 tests on native and Wasm.
The 360 Rust track observations still match. Data's 243 new controls
now appear in its own golden file with the same digest as the local
expanded set.

The first shared receipt check rejected the old pagehash_ops sibling.
Regenerating each projection found two changed siblings. Pages added
the loan serial guard and History supplied the wide Data formatter.
The argwire, capwire, resourcewire, prepare and pagehash clients were
rebuilt on both targets and the 64-client receipt check passed.
Among the archived sweeps only pagehash, prepare and resourcewire
read either changed file. New 40-fault passes refused 40, 39 and 40.
The remaining prepare edit is the recorded width equivalence.

The waiting ledger adds five operations requested by Events, Views,
Saves, Schema and Frames. The published arena, one-piece payload,
closed capability, flat capture and exact search remain available.
Their additional loans and cursor operations are separate open rows.

## Rust-bindable pending directory

Events reported that the existing arena operations offered no generated
Rust binding for their retained directories. The slice variant borrows
initialized row storage, limits and prefix counts. It validates both
capacities before changing either directory. The native client exercises
the six exports directly. Wasm uses one local driver on the same inputs.
The original arena API remains available to History's K callers.

The observer extracts Input::push and Pending::arguments from input.rs
with the real event and pointer types and the constructor from held.rs.
The storage fixture supplies Vec directories and the single injected
fault selector. It compares all insertion ranks and ordered payload
folds after admissions, an argument rewrite and a checkpoint edit.
Two runs differ only in AdmissionKeepsHeldMove. Separate controls
check contact slot identity, short loans, capacity, copy, take,
invalid positions and absent arguments.

The host and Wasm matched 128 Rust observations. One control passed
on all three native arms and Wasm. Both the skipped admission and
the changed result failed comparison. Lean approved 34 of 84 sites
per target. Adding overreported lengths reduced three survivors to
one. The remaining full-queue comparison is equivalent because the
insertion also refuses exhaustion. The sweep rejected 39 of 40.

The added overreported length checks in 35ff1084e6 hit the Lean
32-variable limit in the contact test. The loop's modulo and
increment retained guards. Isolating the malformed state in its own
test restored the two approvals. The revised driver passed two tests
on all three native arms and Wasm, matched all 128 observations and
approved 36 of 84 sites per target. The fresh sweep again refused
39 faults with the same full-queue equivalence.

## Instance comparisons across page boundaries

The new streaming form stores a nonzero serial and scope per entire
key. Each page carries that serial, its absolute start and a bounded
initialized length. Comparison orders scopes first and advances only
by bytes available in both current pages. A serial mismatch, gap or
short page refuses without changing the cursor. The final claim
authorizes retirement of all storage. The host or K page owner must
keep each page paired with its bytes until then.

Sixteen Rust Owner::Instance values give the complete 16 by 16
ordering matrix plus byte folds and ordered_ordinal results.
K captures the same bytes in one to seven byte segments. The
fixtures include zero, high bytes, repeated keys with different
page widths, different scopes, prefix ties, little-endian ordinals
and a trailing suffix. A separate control resumes after a simulated
equal prefix at u32::MAX. This exercises wide arithmetic and serial
exhaustion without a multi-gigabyte memory measurement.

All three controls passed on the three native arms and Wasm. The
release clients matched 288 Rust observations and rejected the
skip and changed-result controls. Lean approved 39 of 111 sites
per target. All 40 faults were refused by fixed-vector Wasm.

## Capability constructor identity and state loans

The observer instantiates the two original counters, boundary
dropper and probe, double and tally from the Rust test sources.
For each it records the saved width, initial checkpoint and four
load, restore and reapply sequences. The K driver builds slots in
reverse order, matches name bytes, rejects a bad label and processes
the same images through exclusive tickets. Controls cover wrong
registration, body, list, world and shape, competing calls, repeated
completion and exhausted tickets. Two faults initially survived a
slot rebinding between bind and open or between open and completion.
Separate controls now replace the slot at both points.

Two tests passed on all three native arms and Wasm, with all 84
Rust observations matching both targets. Both negative controls
failed as required. Lean approved 39 of 60 sites on each target.
The repeated fixed-vector sweep rejected all 40 faults.

## Saved sessions with active and pending content

The observer instantiates the original Supplied and Computed games.
For four Blob sizes it records eight full saves and the five edit
requests for each supplied game. The driver parses each save with
the actual Saves directory reader. It filters sealed resource entries,
prepares a detached session with Content's source and verifies the
refusal against an incomplete source before retrying. It compares
the active id, digest, size and byte fold on load and after every
tick. Equal ticks keep their insertion order. Repeated id and digest
pairs require only two resolutions across the active and queued rows.
The computed games change their current argument to 8192 before
saving. The loaded content uses the original argument.

The provider projection extracts the same bodies from Content. The
import and combined builds share one implementation. The input triples
are separate from the serialized pending input. The experiment does
not measure pending input parsing or the World resource swap.

The directory control passed on all three native arms and Wasm.
The 116 Rust observations matched native and Wasm. Both negative
controls failed. Lean approved 919 of 1,578 sites on each target.
Seven initial survivors prompted checks for the empty directory,
invalid storage, undersized counts, failed source handoff and
misaligned source rows. The rerun rejected all 40 faults.

## Installing prepared Blob values

The Rust observer starts Supplied with repeated ids, loads a queue
of five edits, reads the starting content and checks six consecutive
ticks. It also constructs Computed from the same size. The K driver
uses the registered plans and detached Content session. It clears
both input buffers after publication. The two payload roots begin
with three claims each. The driver checks the revision of each
transfer, both edits at one tick, the absence of new resolutions
and the final release to zero bytes.

Source preflight uses Content's original checker. A boundary control
uses the real CONTENT_BYTES constant and synthetic directory sizes.
It checks active and pending reuse at the ceiling and one distinct
byte beyond it without allocating a scene of that size. The original
Rust scene ceiling cases belong to Content's own suite.

Two tests passed on three native arms and Wasm. All 128 Rust
observations matched both targets. Both negative controls failed.
Lean approved 962 of 1,699 sites on each target. Six initial
survivors led to exact capacity, mismatched source slot, schema,
kind and invalid generation controls. The rerun rejected all 40.

## Per-read summaries

The observer uses the Source declaration from the original shared
fold tests. Two shared functions are invoked from each of three
global scopes. Six different world sizes include an empty query and
an ordered sequence whose base-ten value depends on traversal order.
Rust counts calls to both functions. The K driver checks both results,
the borrowed tag, call counts and the current scope's dependency.
Separate controls discard an unfinished call, publish a nested call
during another visit, refuse a borrowed call from another binding and
exercise both arithmetic limits. The tag is valid only for the lifetime
of its owner's read.

Two tests passed on three native arms and Wasm, with all 90
observations matching Rust. Both negative controls failed as
required. Lean approved 104 of 133 sites on each target. After
adding the u32::MAX initial value, the sweep rejected 39 of 40
faults. The remaining flag only affects Before dependencies.
The recorder always receives a Column dependency in this body.

## Saved rows with nested fields

The observer extracts Fighter, Pack and their components from the
original data tests. Their registered column kinds provide the wire
shapes. The K driver declares them with the Fighter's Str and Seq
capacities. Rust runs Staging::stage on 176 independent ordinals,
commits the batch, checks presence and re-encodes each installed
component. Cases include all truncations, one changed byte at every
offset, suffixes, and values beyond both capacities. There were 51
successful rows and 125 refusals. Each result contributes the five
error fields, encoded length and byte fold.

The K driver copies the decoded numeric, container and text events
into staging storage and overwrites the input scratch before the
second pass. Reading each range back exercises both the initialized
prefix and the single owned text store. A failed parse or short
heap leaves the preceding ranges readable.

Two K controls and 1,232 Rust observations agreed on native and
Wasm. Skipping and replacing the operation both failed. Lean
approved 699 of 1,589 sites per target. Bounding the test arena
kept a seeded loop from consuming unbounded storage. The final
sweep rejected 39 of 40 faults. The remaining range comparison is
equivalent because a nonempty range starting at the end cannot fit.

## Declared types and the look key expansion

The observer reuses the 64 keys and the Body and Style declarations
from the Core look row tests. It adds a table and a parameter probe
that panics if export tries to evaluate it. The driver receives shape
encodings, type paths and key bytes. It compares role, record id, path
length and path hash for each expanded tool after the implicit Args
and Input pair. It also compares the complete length and byte hash
of the duplicate listing and non-record errors. The record check
takes precedence over an earlier duplicate.

Two K controls and 273 Rust observations agreed on native and
Wasm. Both skip and replacement checks failed as intended. Lean
approved 843 of 1,832 sites on each target. After adding a wire
shape without a declaration and a corrupt tool count the sweep
rejected all 40 faults.

## Registration metadata around identity checks

The observer saves the staging test game with four identities spanning
zero and u64::MAX in both words. It compares all saved and candidate
pairs under a plain registration, two continuations and a duplicate
source. The K driver builds and retains each declaration in order,
uses the Saves prefix reader and round-trips the two identity words
through History. The candidates share the same schema with no deltas.
The observer also checks the loaded save identity or the refusal's
saved identity. General description and report differences remain
with Saves.

One K control and 457 Rust observations matched on native and
Wasm. Lean approved 268 of 388 sites per target. The two bypasses
failed. The retention checks include empty and exact limits, a
short directory, and a preflight near u32::MAX using lengths only.
The final sweep rejected 39 of 40 faults. The remaining lookup
comparison at the directory end rejects every nonempty range
under either spelling.

## Track retargets across a tick word boundary

The Rust driver takes all five curves from track_phase.rs and calls
TrackValue::is_finite, Track::retarget and Track::at_fraction. It
splices tracks before, at and inside their interval and at the end,
crossing tick 2^32. It records both ends, retained curve, start and
duration and a full precision sample. The 107 cases include negative
zero, nested byte arrays, empty arrays and two poses with a negative
quaternion dot product. Each of the last pose's ten fields receives
a nonfinite target in turn. Two caught panics check the priority of
zero duration, including when a target is NaN.

All 2,409 Rust observations and three controls matched on native
and Wasm. Lean approved 159 of 246 sites per target. The two
bypasses failed. A phase overflow and a rounding check at tick 256
distinguished the remaining two faults. The second sweep rejected
all 40.

## Keeping anchor identities without addresses

The observer extracts View::with_anchor, ViewTick::anchor and the
private AnchorRevision comparison from view.rs. It retains all 20
optional revisions while appending to three views of the same id,
dropping and reconstructing views and querying duplicate, empty,
multibyte and absent names. All prior revisions are compared after
each turn. The K session counter is independent of table storage.
The comparison covers identity, not merely equality of geometry.

Two K controls and 750 Rust observations agreed on native and
Wasm. Lean approved 277 of 471 sites per target. The two bypasses
failed, as did all 36 available faults. The controls include a
short name loan, invalid text, table exhaustion, a future revision
and the last possible token.

## A stable name with a different declaration

The observer reuses Hud from tests/publications.rs. It registers
seven declarations under three names, exports all seven wire
shapes, and reads all declarations before publication and at
ticks zero and one. Switch changes from four f32 to four u32
with equal bytes. The wrong-length and wrong-element requests
for position fail. The repeated declaration still reads the value.
The directory retains each declaration independently of the name
number. Runtime equality uses the complete Data graph.

Two K controls and 65 Rust observations matched on native and
Wasm. Lean approved 866 of 1,875 sites per target. The two
bypasses failed. The sweep rejected 39 of 40 faults. A six-word
header without descriptors cannot accept a binding under either
comparison. The survivor ledger details both outcomes.

## Typed blocks behind the Pages root

The driver uses PagedMap<i32, u32> from the resource test. Rust
operates on two retained maps and independently tracks physical
slot order for the comparisons. Across 24 turns it inserts 1,028
keys, replaces values, clones, removes within and across leaf
boundaries and recycles dropped roots. Each turn reports the old
value and each map's live count and fold of stored pairs. The
K driver uses the actual Pages path copy and release operations.

The backing arena reserves space for every physical page, including
branches, to make its leaf addresses independent of reallocation
and avoid a second shared reference count. This trades spare space
for constant-time binding and constant-time root clone. Only live
prefixes are copied. The 64-row control checks the bit patterns
of float fields and detached slots holding opaque handles.

All 120 Rust observations and three K controls matched on native
and Wasm. Lean approved 164 of 414 sites per target. The two
bypasses failed. The final sweep rejected 38 of 40 faults. One
comparison cannot distinguish any representable pool. The other
edit adds self-copies with no observable effect on bindings or
published counters. It can affect timing.

## A second tree for retained ticket keys

The observer compiles the original private Index with the real
Store work counters. Two i32 directories receive 237 operations
including split, replacement, update_slot, pop_first, removal,
retention and independent reuse of the same ticket in two forks.
Each operation compares the prior result and both roots' live
counts and first keys. Additional controls inspect the free links
and failed reservations directly. The binding tree reserves
64 rows per physical page even for narrow scalar keys. A custom
key's word still requires a retained game value.

Four tests and 1,422 Rust observations matched on the three
native builds and Wasm. Lean approved 270 of 775 checks on each
target. The sweep rejected 39 of 40 faults. The remaining defensive
branch checks a binding refusal excluded by the reservation and
valid path contract. See shared/mutation-survivors.tsv.

## Operand order is observable

The observer wraps the original Labelled order and runs the
private Rust Index. It records a count and an ordered fold of
both operands for every comparison, plus the old slot, retained
label and final slot. It performs 143 operations including splits,
tail shortcuts, equal insertions with new labels, redirects,
removals and lookup misses. K retains key rows separately from
the path. The probe swaps the operands for a tail comparison and
normalizes the returned order exactly once.

Two K tests and 715 Rust observations matched on all three
native arms and Wasm. Lean approved 238 of 731 checks on each
target. The two original survivors now fail on an empty key arena
and an empty first search. All 40 faults were rejected. Forcing
the reversal at line 58 took 182 seconds across both stages, so
I also rebuilt that mutant alone and confirmed a wrong Wasm
answer in under three seconds.

## Typed scope pages and empty-page retirement

The table starts with Store's two index operations, checked by
oracle/providers.py. The directories, active and inactive lists,
typed scope pages and free lists live in K. The probe compiles
Store's sparse.rs with the private Core Scope and Dependencies
declarations. It tests high indices up to u32::MAX minus one,
the separate global, reactivation after a swap removal, page
order, retirement across directory boundaries and populations
of 8,192 and 65,536. With seven eighths retired and the budget
set to the live page count, the larger case drops from 23,074,336
to 3,674,976 native reference bytes. These counts model the Rust
allocations including the three lists, using the observed native
type sizes. The client supplies list spans and capacities. It
does not run the Shrinking game's reverse reader bank or measure
allocator overhead in K. A separate control moves 2,048 K slots
to 1,024 in fresh arenas while keeping the original readable.

All four K tests passed on three native arms and Wasm. Both
targets matched 549 observations. Lean approved 114 of 223 sites
per target. The last sweep rejected 38 of 40 faults. The two
remaining mutations assign an integer to its current value. The
earlier runs led to controls for failed page reservations, absent
siblings, inconsistent page lists and occupied repack targets.

## Authoring node equality and export

The private node interning method runs unchanged on actual public
Rust Description values. Two equal record declarations return one
node. Hint bounds of opposite signed zero also share an index.
Two NaNs yield distinct nodes. The comparison covers all eight
variants, every tool role and column sort, raw default bytes,
units, an unbounded string, a maximum sequence bound, facts with
non-ASCII text and two separate declare calls. The K builder
uses Content's original node comparator and encoder. Scratch
can be reused between intern calls. The fixture compares indices,
intermediate digests and each of the 1,075 final bytes.

The first test driver failed Lean cutpoint checking. Moving
the interning and copy loops to helpers certified both builds.
Three K tests and 1,095 observations matched on native and Wasm,
with 322 of 496 sites approved on each. All 40 faults were refused
after adding exact size, short bank and record form checks.

## Save section loans

The Data Writer creates six sections with empty, one-byte and
multi-loan bodies. The Data Reader observes 15 truncation points
from each of three stream origins. K compares all 928 bytes,
then the refusal code, absolute error offset, completed section
count, accepted reader position and body fold in 45 cases. The
tests cross u32::MAX and finish at u64::MAX using translated
origins. They inspect a maximum length prefix and the first four
body bytes without allocating a four GiB body. This cursor does
not change the size limit of a single Data field.

Three K tests passed on native and Wasm. Both targets matched
1,153 observations. Lean approved 43 of 96 sites on each. The
fixed-vector sweep rejected 37 of 40 faults. The three remaining
changes assign the existing length at equality.

## Positioning in a committed reader bank

The sorted bank uses the upper middle of each remaining range
and continues left on equality, like the ordered_subtree and
lower_slots operations in game/data. Rust constructs a real
OrderedMap with merge_sorted. An Ord wrapper counts each
positioning comparison. The input supplies 104 readers in
unsorted scope order. The 66 queries compare probes, charged
work, yield count and an ordered fold of scope indices. Cases
include keys between stored entries, both halves of a Look,
a tick crossing 2^32, the maximum tick and an expired loan
control. Sparse AVL rotations may yield different comparison
counts for the same ordered set.

Three K tests and 264 Rust observations matched on native and
Wasm. Lean approved 37 of 132 checks per target. The first
sweep missed a comparison at the global scope boundary. With
that case included all 40 seeded faults were rejected.

## Capturing a proof in separate loans

The two-page observer uses the private Rust look buffer, original
storage comparison and Store Indexed clone. It adds owned vectors
for the Frames four-word dependency and two-word turn projections.
It clears the original vectors and rows before reading the proof.
Twelve trials vary the boundary on either side of a physical hole,
including stale tokens in that hole. K tracks separate record
offsets and refuses early publication. A failing previous-token
retain rolls back the current claim. A cancellation drains only
the accepted pages. Each input and output loan still has to fit
its own ABI.

Three K tests passed on native and Wasm. The two targets
matched 312 Rust observations and Lean approved 113 of 219
sites on each. With checks on every independent subtotal,
an incorrect rank and short page loans, the second run refused
39 faults. At the exclusive end both comparator choices yield
zero and copy no words.

## Bundle and query marker specialization

A real Rust Sim spawns 64 entities with zero through eight
components. A three-term query reads Power, adds it and an
optional Gain to Count and leaves other entities alone. A
six-term query reads four required and two optional components.
K uses Store columns and its own fetch stack. The observer
records row indices, both masks, ordered results and two final
columns. The client supplies the same live entity indices.
The marker check reads the bounds and tuple expansions in the
pinned registry. Separate controls exercise engine writes,
repeated columns, stale versions, short loans and aliasing.
This interface does not allocate entities, mark the World or
run a game's payload destructor.

Four K tests passed on native and Wasm. Both targets matched
215 observations and Lean approved 109 of 229 sites per target.
The first run missed invalid writer and backing conditions.
After adding short banks and a 512-row page, 39 of 40 faults
were rejected. The remaining Store write refusal is excluded
by the preflight. The numeric writer field works around LSR1003
on a Boolean in a record slice.

## Scratch values behind loan tickets

The observer uses World::with_scratch and the actual clear bodies
from scratch.rs and scratch_boundaries.rs. Twelve edits cover
repeated use, a nested different type, refusal of the same type,
clear failures and caught callback panics. The live epoch stays
invalid until successful return. A vector grows by shifting later
ranges and updating their slot offsets. Other active loans use
tickets. The nested control reads back the shifted vector.
The byte wrapper uses one K word per byte, so matching element
capacities do not imply matching allocator bytes.

Four tests passed on three native arms and Wasm. Both targets
matched 144 Rust observations and rejected the two bypasses.
Lean approved 96 of 233 sites on each target. The last sweep
refused 40 of 40 faults. The earlier ones missed stale loan writes,
failed reserves and the doubling limit. The limit test calls the
growth calculation directly without requesting the allocation.

## Typed look-row reads

The Rust driver builds the Core wire records and calls the public
LookPart decoder, digest and reader for each case. It supplies
an owned Paint value and Core's counted u32 wrapper. The payload
changes include every byte inversion and truncation, a trailing
byte, invalid UTF-8, signed zero, infinity and alternate NaN bits.
The checksum is recomputed for each case. A malformed payload
reaches the typed reader. The counted decoder records even a
failed attempt. K re-encodes the owned events and compares them
before publishing. A short canonical buffer and a depleted text
heap leave the earlier committed value intact.

Two tests passed on three native arms and Wasm. They matched 70
Rust observations, refused both bypasses and approved 681 of 1,568
sites on each target. The first sweep left five survivors. The
second refused all 39 after bounding row insertion, checking the
writer sentinel separately and relying on the encoder's existing
reader check. Arbitrary custom decoder effects still need the game
binding.

## Recoverable outbox readers

The caller in Delivery defines Custom with a shape that panics and
no usable encoder. Its decoder reads a variable tag, opens a section,
ignores the result of reading a bool and expects an i32 and a clean
end of section. Two more reads own bytes and text. The K reader
preserves the position after each individual Data operation. The
outer finish is part of the public value call. The typed constructor
copies bytes only after both finishes, undoing partial allocation.

The comparison uses both Message::value and Cue::value on all 76
inputs, including prefixes, byte edits, invalid UTF-8 and section
lengths. It checks each error at its relative offset, both scalars,
both lengths and both byte hashes. The native and Wasm tests also
exercise recovery, exact end offsets and short storage. The existing
Rust games still supply their own custom bodies and constructors.

Three tests passed on three native arms and Wasm. They matched
1,368 Rust observations and rejected the two bypasses. Lean approved
214 of 294 sites per target. The last sweep refused 39 of 40 after
adding an empty span at the exact end. The preceding length check
makes the remaining take failure unreachable.

## Executing the proof with owned scratch values

The Rust driver links a debug Core for prove_scratch, extracts both
games from tests/scratch.rs and runs 48 calls on eight simulations.
The K bodies use the scratchslot owners. The loaded reference resets
the derived row. The open reference keeps it. The caller retains
both its live scratch values and the derived row. Both histories
use the saved Total. The digest calculation comes from the earlier
World proof and includes the default Transform for Delay. This is
a closed representation of each game's state. It does not exercise
the general save loader. The separate World adapter checks those
actions and all 111 hash words in its original trace.

Three tests passed on three native arms and Wasm, matching 384
Rust observations and refusing both bypasses. Lean approved 196
of 342 sites per target. The last sweep refused 38 of 40 after
including exhausted tickets, a full word bank, an oversized
directory and preallocated storage. The remaining two equivalent
edits concern a second read in the same epoch and a live scalar
loan. See the survivor ledger.

## Importing Game Derive

Game Derive's publication from 34212197ac supplies the fixed
descriptors and checked constructor. Its shapes and values match
Core byte for byte. Its records file is a prefix of the current
Game Data file. Core keeps the newer declarations. The root
projection renames the private helpers in gdr_fields and gdr_codec
to preserve sibling visibility. No imported K implementation was
edited. The provider check compares all four modules to the owner.

The owner's Rust collector reproduced 33 wire descriptors from
the pinned Core. Both the single-contact and two-contact paths
ran. All 34 descriptor tests and four construction tests passed
on three native arms and Wasm. Lean approved 1,060 of 2,222 sites
for the descriptor client and 1,055 of 2,225 for construction on
each target. These tests run unchanged with the owning crate's
fixtures in the combined check.

## Moving an adoption candidate

The Rust driver uses Saves' three candidate games and the public
inspect, registration, reported load and adoption calls. Six cases
include a migrated identity, changed rate, invalid header and a
seven-tick candidate. The same-identity case has a zero-change
record even for the unit argument. Dropping this row before the
decision would lose the report on a migration. Nine focused cases
use the original report_has_changes body, separate counter changes
and a synthetic description difference. The K transfer keeps
both history and report in the slot until the move. A visited
count alone cannot force a restore. The fixture supplies the
detached candidate's tick and the outcome of each host action.
The actual load and inspection bodies remain separate.

Two tests passed on three native arms and Wasm. They matched 270
Rust observations, refused both bypasses and approved 138 of 208
sites on each target. The last sweep refused 39 of 40 faults after
adding exact report capacity and an invalid transfer stage. The
remaining edit changes the unused success flag on the description
action.

## Saved rows across a detached batch

The World and Store operations now share one journal for both
fixed and owned component shapes. The Rust driver uses Fighter and
Pack from the original Data tests. It submits both columns in
descending ordinal order. Each Pack first fails with a truncated
payload, succeeds on retry, then rejects a duplicate with empty
bytes. Unknown column rejection precedes an invalid ordinal.
The middle batch is cancelled. Only the two committed batches
contribute readback bytes. The K check also inspects installation
order, stale versions, closed transactions, generation mismatch,
exact lengths and offsets, and cancellation of the row and
event prefixes. Address selection and entity publication remain
with the World and Store. The test uses an initially empty page
per component and supplies the corresponding addresses directly.

Two tests passed on three native arms and Wasm. Both targets
matched 411 Rust observations and Lean approved 753 of 1,756 sites
per target. Skip and replacement failed the comparison. The first
sweep missed a transaction check and both empty journal cases.
With a conflicting column and owner, an empty commit and an empty
cancellation, the new fixed vectors refused all 40 mutations.

## Staging reserved entities

The shared World staging client starts from the same Fighter and
Pack shapes as the detached row client. It makes 63 empty
entities, despawns 45 and then 2, and reads the next seven
handles from the real Rust staging. Both freed indices return
in increasing order with generation one. The next fresh index
is 63. Its successor crosses a Store page boundary. K sees
the same attempts as Rust, plus the same initial world operations.
The two page runs in K are in reverse column order. The returned
breaks must match the committed handles and every one must be
alive. Cancelling the middle batch leaves the live length,
break count and typed row bank intact.

Additional K tests use zero and over-capacity reservations,
simultaneous attempts, invalid physical bindings and a changed
journal or transaction. A refused commit must leave the live
world and all page versions unchanged. Restoring the original
binding and trying the same batch again must succeed. This
uses preallocated page runs, an exclusive loan and declared
Data layouts. The ordinary Rust adapter still has to support
arbitrary component behavior and shared page copy-on-write.

Three tests passed on three native arms and Wasm with 479 Rust
observations matched on both targets. Lean approved 847 of 1,982
sites per target. Both bypasses failed comparison. The first
sweep missed a past-handle guard and a cancellation refusal.
After adding an inconsistent page directory and a shifted
journal prefix, the fixed vectors refused 39 mutations. The
remaining edit leaves an equivalent unsigned bounds check.

## Detached writes to live resource slots

The Rust driver registers Table, Blob and Seen as ordinary resources.
It retains a checkpoint and opens it for direct comparison. The
first edit obtains a mutable guard and only reads. Subsequent
edits replace two floats, two blob elements and one byte. The
first pass writes the same values. Every third pass restores
the checkpoint. For each of 49 states, the oracle reports the
encoded size, both encoding folds, Rc identity as observed by
pointer equality through the typed references, and a raw element
per resource. A noncanonical NaN exercises the difference between
a stored value and its wire encoding.

K starts from the three Rust encodings and the assignment operands.
Its only claim on the old value besides the live row is the retained
capture. The comparison reads that capture directly. Rust opens the
checkpoint to inspect it. The K checks also inspect exact claim
counts, first-write stamps, invalidated caches and returned pool
space. One shared byte is kept through forced allocation exhaustion.
After failure the old value is still visible, the same writer
cannot claim it, and a new writer can detach after capacity returns.

Three tests passed on three native arms and Wasm. The full
comparison matched 735 observations and rejected the skip and
replacement controls. Lean approved 250 of 390 sites per target.
The first sweep exposed missing initial-state and end-index
checks in the driver. After adding them, 39 mutations were
refused. The remaining edit tests two invariants already ensured
by the pool contract and each successful payload write.

## Resource registration across four compiled lists

The driver compiles the original resource declarations in data.rs,
content_initialisers.rs, content.rs and edges.rs. It checks each
ResourceEntry against the typed LIST, INDEX and ID before exporting
the registration. The K table validates list order, slot and
schema identity, rejects incomplete lists and permits lookup only
after sealing. The original Blob declarations have identical element
width but distinct field forms and distinct IDs. The new Ledger
binding has a named u32 vector and its original throwing destructor.
The K comparison includes the declared shape bytes, field names and
tags, About children, units and defaults, short and full names,
typed list position and disposal classification. None of these five
declares a default or a field unit. A future declaration that does
so needs its own registered metadata and operation.

All three tests passed on native O3, ASan/UBSan, Pilot and
Wasm. The two builds each have 613 of 1,402 sites approved
by Lean and 789 residual. Both targets matched 225 observations.
The first sweep exposed missing checks for an unknown body with
Ledger's ID, a short registered prefix and an inconsistent shape
ID. New tests reject these cases. The second sweep rejected
all 40 faults without a timeout. The native controls caught
both a skipped call and a replaced result.

## Integration game registration by concrete type

The suite driver builds tests/games/mod.rs with its original
crate name and package namespace. It instantiates twelve Game
implementations and Drift itself. The type and associated Args
names supply independent identifiers through Game Data FNV-1a.
It records the registration's tick rate, the ordered list IDs,
column, look, resource and cue counts and the operation keys
for setup, tick, presentation and view. A separate K test checks
Narrow's 64 rows and the 512 row default from registry.rs. This
width is private in the Rust registration. Equal list contents
allow different arguments, capabilities and callbacks. The K
catalog uses a closed set of type names and leaves each callback
implementation to the matching game.

Two tests passed on native O3, ASan/UBSan, Pilot and Wasm.
The compiled comparisons matched 429 results on native and
Wasm with 282 of 438 sites approved by Lean on each and 156
residual. Both native controls were rejected. The first sweep
found a missing test for a truncated list extent and a redundant
assignment in Ship dispatch. After adding that boundary and
making the branches exclusive, the second sweep rejected 39 of
40 faults with no timeouts. The sole survivor replaces the final
version guard with true. The enclosing interval and prior branches
already constrain the remaining version to nine.

## Physics World image and propagation

The game uses the original Door capability to call the real
engine::resource_digest. It creates a three-entity chain and
updates a component column, ordinary resource and root transform.
The five rounds include a nonuniform scale with a rotated child,
a refused candidate and a reparented leaf. The K implementation
uses the same pose and affine math as Core. The oracle compares
the index and generation, parent, component, ten admitted pose
words and the resource value and digest on every round. A separate
test covers a child stored before its parent, an absent local
transform, slot reuse, cycle refusal and uncommitted writes.
The imported pose sibling is checked against its source projection.

All three native test modes and Wasm passed three tests. Both
targets matched 205 Rust observations and Lean approved 467 of
583 obligations per target. The two bypasses failed as intended.
The first two sweeps rejected 28 then 39 faults. Added explicit
bounds checks for a shorter arena, ticket validation, refusal
and reuse tests. The final sweep rejected all 40 faults.

## Publication values and refusals

The Rust Hud fixture switches a declaration between F32x4 and
U32x4 with the same bytes. The harness keeps four projections
over two presentations, drops the simulation and observes the
retained values. Further cases exercise a late u64::MAX and a
sequence that exceeds the limit of 256 by one. K claims share
the root, hold the refusal detail for its lifetime and release
the proof copies in reverse order.

Three tests passed on the three native arms and Wasm. Each
target matched 108 Rust observations. Lean approved 948 of
2,003 obligations. Both bypasses failed as intended. A check
against a foreign game improved the sweep from 38 to 39 of
40 rejections. The remaining last-claim equivalence is in
shared/mutation-survivors.tsv.

## Typed save steps and default writers

The harness invokes Rust Migration::rewrite on 80 cases. They
include the V1 to V3 Speed route through V2, filtered narrowing
and the two flag input. The Plant, Action Cast and Inner shapes
supply real default writers. K checks input and result sizes
and reports overflow before any destination write.

Two tests passed on all three native arms and Wasm, matching
575 Rust observations on each target. Lean approved 275 of 444
obligations. Both bypasses failed as intended. Unknown operation
numbers, exact u32::MAX narrowing and an exact-size default
destination increased the sweep from 37 to 40 rejections out of 40.

The 09:41 merge at 5f299217b5 also split Game Data's shape
migration into its own sibling. Core vendors it with the updated
shape, field, value and sort sources and each supplied test.
The provider comparison passes. Nine downstream sweep receipts
need fresh runs against these inputs.

## Revision windows for spatial repairs

A live Rust World runs ten rounds over eight slots through the
fixture's EngineKey. The harness observes marks.marked, changed
and entity for a weight and a target column. It includes a removal
from a live entity, despawns, generation reuse and attempts which
keep the older revision. The K directory consumes the marks and
component presence, resolves superseded targets and iterates in
index order. The expected edits use the engine's changed iterator
and the actual marked set. Direct controls cover stale cursors,
reopening over a new store and retained repair input.

Two tests passed on all three native arms and Wasm. Each target
matched 240 Rust observations and Lean approved 23 of 39 sites.
The skip and replace controls failed as intended. The first
sweep rejected 36 of 40 faults. Additional invalid carry, stale
ticket and retry checks raised this to 39 of 40. Assigning the
current extent to itself at equality has no effect.

## Physics workspace retention

The reference game registers ordinary, rolling and both mesh
window variants through exact-game-physics-3d. Each runs before
initialization and three times after it. The comparison observes
the actual spatial list, column and resource counts, capability
name, step status and capability identity across all four calls.
K checks the retained arena handles for the identity observation.
The direct tests add foreign and stale tickets, duplicate take
and return, refusal after take, retirement and serial exhaustion.

Two tests passed on all three native arms and Wasm. Each target
matched 96 Rust observations. Lean approved 23 of 36 sites.
Both bypass controls and all 40 seeded faults were rejected.
