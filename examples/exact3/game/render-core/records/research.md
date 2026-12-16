# Counted records, membership and clip ownership

The initial 693 vector rows compare record encoding, scissor rounding, clip
reuse, replacement of duplicate counts, membership, probe counts and
the independent changes in pose subscription and counted membership.
Short loans and stale clip tokens must leave prior state intact.
The first mutation run showed that returning the first row at or
after a key does not by itself rule out a full scan. A three-node
fixture now distinguishes the number of comparisons and checks that
a short arena cannot publish a later successful replacement.

## Cost at 2f0700f0

The counted workload builds the index from 1,024 descending distinct
positions and queries 2,048 successors per build, repeated 32 times.
The 21 rotating triples in paired.csv exclude three warmups. Against
the original Rust Counts, K reduced median time by 9.81% (bootstrap
95% interval 6.94% to 11.39% faster). Against sorted Rust u64 pairs
K took 498.65% longer (495.67% to 510.05%). Sorted pairs implement
the same lookup on this distinct input. To use them generally, keep
only the final value for duplicate positions. The vector oracle
tests that requirement. Keep shipping Rust until integrated results
and specialization costs are known.

K uses 49,152 bytes of node storage, an 8,192-byte packed input and
a 72-byte tree header for this batch. The Rust input itself uses
8,192 bytes in all arms. Sorted pairs take 8,192 additional bytes.
The clip table reserves 1,540 bytes plus the per-scope maps. Profile
allocation and per-query round trips in the separate integration pass.

## RFC candidate for a checked conversion

The compiler rejects f64_to_u32_sat with LSR0102. The current edge
conversion splits at 2^31 and saturates at 2^32. The proposed primitive
would make the nonnegative range explicit. Test both neighbours of
each split, NaNs and infinities before specializing the machine code.
The lane rules leave Astra 6.3, Fable and Neon open.

## Split at the order mirror

The new split compares 52 original split_spans results with K on
adjacent spans, a gap, zero length, a disabled table, an all-zero run,
the highest slot and seeded mixes. The order mirror is deliberately
reversed relative to physical rows. K checks both byte extents before
reading the slot. The pass borrows the two CPU mirrors once per split
and transports one run per call. No extra position array is needed.
The group run passed 745 vectors, 17 tests per arm and 29 refusal seeds.
The first joint manifest failed outside this group on the terminal
line convention. NOTES.md gives the exact mismatch.

The new pre-change baseline in baseline.csv uses the workload and
median-of-paired-ratios rule above. Against stock, median time rose
18.69% (bootstrap interval +1.18% to +21.02%). Against flat pairs it
rose 638.53% (+625.58% to +668.29%). These are noisy section timings.
The node, packed input and header sizes above are unchanged.

## Scope membership

Payload, pose and clip users now use the vendored game-data AVL.
An insertion asks for another six u64 words only when the free list
is empty and there is no backing space. A released node can be reused
without invalidating another scope's identity. The Rust adapter lends
the vector, translates ViewId and iterates K's wake requests. A trace
from ClipTable::ref_change checks the live count and ordered users
after each of 15 edits across two clips and four scopes, including
the world, ViewId(0) and ViewId(u32::MAX). A failed growth request is
retried against the original tree. 746 vectors and 34 seeded faults.
The integrated suite reported one missing-tool failure in
every_test_file_is_registered, so this revision limits claims to rung 2.

## Counted requests

The reference harness compiles the original span loop and push body.
Its 32 runs include 64 and 16,384 repetitions, a zero product, gaps,
adjacent cuts, duplicate positions, both filter answers and late
overflow. The last case checks the preceding committed ordinary draw.
K now publishes the actual pipeline, vertex range, indexed and deferred
flags and successor address. The filter and ordinary pass are external
calls. In the absence of a joined RcPipelineBook, the registration
lends the dense prefix length and the selected descriptor. The adapter
packs texture names as UTF-8 str bytes with u32 lengths. K compares
bytes including the length and returns the first failing ordinal.
The local check passed 778 vectors, 22 tests and 42 mutations.
The first harvest printed the expected caught panic into the vector
stream. Installing the quiet panic hook before all harness work fixed
the parser failure. The product mutation needed the whole return guard
to distinguish product calculation from planning.

## Entity chains and pose order

The world directory now lends heads and exactly typed link rows to K.
Lookup charges each visited row and compares both generation and part.
Unlink verifies reachability before splicing. A 15-operation trace
compiled from the pinned find, link and unlink methods includes the
generation collision from tests/unit/reaches.rs. RcRowState carries the
birth serial, pending view, watched, told and pose order fields. The
adapter supplies a pose rule result only on K request. K chooses whether
to rekey, refuse the reserved sort value or skip. K now distinguishes
Bound and Break removals from counted removal and requests spatial
observation on set. The new state cleared 25 local tests on 779
vectors and 54 seeded refusals. On both targets Lean approved 229
of 374 sites. The remaining 145 retain runtime checks.

## Pre-steer differential at 3214567e

The Exact3 pin is fa6a2bcc with rustc 1.100.1 on macOS arm64.
The earlier counts above are checkpoints. The final comparison contains
782 rows. It uses the original private Rust implementations extracted
in oracle/original.py, with small fixtures for pass, order and store
inputs. The six original test files also run unchanged in the combined
adapter. The packed rows exercise isolated operations, so they do not
encode every renderer transition made by those tests.

| Oracle | Rows |
|---|---:|
| World entity operations | 1 |
| Counted draw plans | 32 |
| Clip span cuts | 52 |
| Scope changes | 1 |
| Seam changes | 16 |
| Record encoding | 64 |
| Counted successor queries | 240 |
| Break searches | 96 |
| Scissor conversions | 279 |
| Clip reuse | 1 |

All 27 tests passed on optimized native, native ASan/UBSan, Pilot
and Wasm. The local Lean result stayed at 229/374 sites for 72
functions per target. The production join approved 2,273/3,059 on
each target with 786 remaining checks. Shared data and math code
comes from the lead's existing vendored closure. The join also uses
the live storage, spatial and assets implementations. No provider
changes or new local dependency copies were needed.

The 54 named K mutations all failed replay. A separate sampled
kmutate run tried 40 edits in each production file. Of 240 edits,
237 failed. Two equivalent saturation edits and one equivalent tree
offset test are explained in mutation-survivors.tsv. The first sample
had 28 survivors. New probes cover the unsigned split, empty sampled
names, duplicate and stale row links, short loans and cursor boundaries.
The sample does not establish exhaustive fault detection. The check
binds the saved sample to its test source, K source, vendored inputs,
compiler and replay script. The six unchanged files retain their frozen sweep.

## Pre-steer integration limits

The production join and adapter run inside a scratch copy. The lead's
overlay verifies equality of the test trees. The group driver compares
all debug case names and outcomes, stripping changing line numbers from
doctest names. It checks the ten ledger paths and physical line counts
independently. The root inventory stops at game/render-core/src/faults.rs
on 237 versus 238 lines. The root publication operation also writes to
other groups. This group invokes join.join and overlay.prepare directly.

The adapter still holds Rust Owner values, name and scope tokens,
overlay and instance keys, row backing, pending queues and list maps.
It invokes the pose and target rules, ordinary pass, device hooks and
spatial observer, and forwards typed results. A world move can become
stale before the queue drains. Unlike a view move it requires no live
row to enqueue. The adapter asks K for the world action without fetching
the row until drain. The lead needs to supply the producer epoch,
scope and owner resolver, typed change and callback contracts, and
the instance and pipeline providers listed in NOTES.md. These gaps
keep all four sources partial even if upstream tests are repaired.

Both debug runs passed 499 render-core cases and 236 exact-game-2d
cases. They ignored eight and two respectively. Each failed only
every_test_file_is_registered at tests/suite/registered.rs line 12.

```text
run the registration check with the workspace's Bun: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Stock release failed both tests in tests/unit/reaches.rs. The first
compares a computed field sum with the size of Store. The second
hardcodes the 64-bit size. The adapter has different backing for the
mirrors, free list, chains and users, so its layout differs from stock.
No assertion was changed and no padding was added.

| Release test | Stock | Adapter |
|---|---|---|
| a_release_store_carries_no_fault_word | left 1168, right 1152 | passed |
| a_release_store_takes_1_152_bytes_where_a_pointer_is_eight | left 1168, right 1152 | left 1008, right 1152 |

The inherited rung 3 claim cannot be reproduced here. The check
keeps integration_attempt apart from the successful rungs and returns
failure. The six debug reaches cases passed. Their file remains
partial because of the release assertions.

## Counted index timing and storage

Run ./check.sh bench to repeat paired-current.csv. The rotating
three-arm run kept 21 samples after three warmups. Every digest was
8982284949902589952. Median paired K time was 15.75% above stock
(bootstrap 95% interval +14.31% to +17.76%) and 508.01% above flat
pairs (+503.53% to +527.44%). The workload, packed input and tree
storage are as in the baseline. These are section measurements
on a shared host. Byte totals describe explicit buffers and headers
only. They omit allocator overhead, Rust map capacity, queued objects,
GPU memory and whole-process peak memory. No performance or shipping
gate is claimed.

## Pre-steer per-entry controls and recorded frames

The stock and adapter debug logs had the same 746 outcomes including
ignored cases. The assigned tests supplied 48 ordinary debug passes
and three more when explicitly running the ignored counted tests.
Two further passes came from counted.rs internal tests. Each of the
41 records exports and four shared lease calls was independently
short-circuited in the generated test binding. All 45 early errors
failed a positive case after recording the requested bypass. This
shows the calls are live. These probes do not demonstrate that every
possible wrong successful return would fail a test.

To compare frame files, run the following from the original game
workspace with COUNTED_FIXTURE set to an empty scratch directory.

```sh
cargo test --offline --locked -p exact-game-render-core --test suite counted:: -- --ignored --show-output --test-threads=1
```

All three passed on stock and on the adapter. The Metal readback
exercised both counted paths. Comparing the two fixture directories
byte for byte gave the matches below. The check exports the pages.
Browser execution was outside this comparison.

| File | Bytes | Matched SHA-256 |
|---|---:|---|
| counted.frame | 9947 | f2519ba14dab27a0084879659613ee51f79f5484d73ac92644f925d97a35d0b7 |
| seeded/counted.frame | 9947 | 2427f459be90a8beb77be41459d2248ffb767097c0ff8daed9f772cb9f86e806 |
| target.frame and seeded/target.frame | 68 each | c217a6ad93f3f8dfeefb7f0bd12f93cdce045c7e8f6542679eb86f8002e5fec5 |

## Update 7 ownership pass

The pre-change rerun used 3214567e again. The original three-arm
and Wasm counts, stock failures, release sizes and integrated debug
results were reproducible. The comparison now fails on any new test
failure, recording stock problems separately. Equal failing suites
cannot earn rung 3. Each ABI entry also receives a successful wrong
reply after the real K call, independently of the early error. This
catches use of a locally computed Rust answer in place of K's result.

The instance and overlay directory is now an editable array of
RcRecordKey. World is 0, ViewId(0) is 1 and ViewId(u32::MAX) is
2^32. K compares scope, variant and both identity words, requests the
live owner bytes by slot, compares each canonical byte window and
finally compares the part. A search can request successive owners
without charging the same comparison twice. Insertion and removal
move the sorted suffix in K. Lookup is logarithmic, ordered insertion
and removal can move a linear number of rows. This is a potential
regression against the original tree on descending keys. The separate
world entity chains still serve the hot path. K also sorts world parts
for debug enumeration and computes the visit count for forgetting
one view. The adapter no longer has an OrderedMap or partition_point
in those paths. It still lends canonical Owner bytes from a live row.
The shared instance arena is available to sibling K clients within an
invocation. It is absent from the joined persistent renderer interface.

The new oracle checks a million seeded directory operations against
Exact3 OrderedMap, including generation and part collisions, names
with zero and 0xff, removals and world and view enumeration. Separate
million-case loops compare encoded records and cuts, scissor results,
and the Rust slice membership rule for counted texture reads. The
latter compares the typed Rust rule on valid str values. K-only tests
also exercise malformed transport lengths. The clip generator includes
signed zeros, NaN, both infinities and subnormals in each component
and scale. Valid rectangles retain all four raw bit patterns. The
only observable min/max outputs are unsigned pixels after conversion.
Both zero signs become zero pixels.

Negative scales exposed a real discrepancy. The original scissor
constructs its Rect eagerly inside then_some. A reversed edge can panic
at `width: x1 - x0` even for an invisible rectangle. Rust first printed
`attempt to subtract with overflow` at extracted original.rs:262.
K now reports addition and subtraction overflow independently before
the adapter translates them in the actual Rust arithmetic mode. The
oracle includes wrapping viewport sums and compares panic versus value.
It runs one million scissors with overflow checks on and debug assertions
off, then repeats with those settings reversed. No panic is accepted
where Rust produced a value.

The first directory sweep exposed a missed second byte loan. The
surviving part equality is unreachable after the hit return. A changed
binary-search stop test also looped indefinitely. The Wasm replay now
bounds each mutant Node invocation to eight seconds. The replacement
run used that bound. The bounds sweep exposed absent inactive-slot and
unequal-origin checks. Both are now tested. Naming the width and height
locals separately preserves the original origin fault seed. The initial
duplicate expression had stopped the seeded check at its uniqueness
assertion. The isolated generated debug build needed a steps cell in the
private chain fixture because the original method charges visits there.

The directory checkpoint passed 33 tests per arm, 54 named faults,
50 early returns and 50 wrong successful replies. The first reply
probe for rc_user_get used 1, which a witness could accept. Setting
the count to u32::MAX exposes the next checked increment. Local Lean
approved 254 of 424 sites, combined 2,298 of 3,109 per target. With
the directory replacing OrderedMap, both release checks now fail on
the adapter (920 against 1,008 and 1,152). This is a regression against
the previous adapter field-sum check. Both failures match stock by name.

## Batched clip publication

The order walk is now one K continuation across input spans. Each
request borrows space for 64 output rows. A full loan returns the
unconsumed cursor and carries the clipped flag forward. The adapter
only translates the committed rows and returns the original span list
when K selects the unclipped result. The K test exercises a two-row
loan and a trailing unclipped span. The latter exposed a lost flag in
the first mutation run. The final sample rejected 38 of 39 possible
edits and the remaining assignment is idempotent. The Rust oracle
compares one million plans with the original split_spans. The test
and the adapter both call rc_clip_plan. rc_clip_split is now internal
to that path. A direct adapter call to it would fail the entry audit.
The local result was 255 of 429 sites and the join 2,299 of 3,114.

## Counted request pages

A single K call now walks a span until its 32-row output loan fills,
the span ends, or counted vertex multiplication fails. The prefix
includes the last ordinary batch even when the next counted batch
refuses. RcCountRequest embeds the lead's RcCheckedBatch. The host
delivers the target filter and ordinary-pass callbacks and translates
the published prefix. The reduced comparison against the original
draw loop passed 4,096 plans. The file sweep refused 37 of 40 edits.
Three equivalent edits are recorded in mutation-survivors.tsv.
The full run compared five million generated cases plus a million
wrapping scissor cases and passed 36 tests per configuration. After
interruption during Cargo, the combined stage ran again from its
beginning. All 47 bypass and 47 reply controls failed their positive
witnesses. The production join approved 2,370 of 3,204 sites.

## Shared leases

Payloads now lends a contiguous Slice[RcPayloadLease] with parallel
scope-user backing. The K allocator still chooses runs. The shared
extent operation requests space before issue. rc_lease_issue initializes
only the new suffix, publishes the generation and constructs an
RcPayloadId using the producer and renderer from RcRecords. For
producer-wide operations scope is unused and supplied as zero. This
does not grant access to any particular view. Lease lookup uses the
same local checks as Rust after its caller resolves the owner. K
retires the generation before the runs allocator sees the free.

The generated comparison feeds the same offset to the original
allocate, named and give methods and to the K loan. It compares all
retained rows after each cycle. The initial sweep exposed unchecked
preconditions. Explicit refusal and full empty-id tests now cover
invalid extents. The surviving guard edit at index equal to capacity
is redundant. The unit runner now resolves shared providers outside
kmutate's disposable group copy. The four old unit receipts were
verified before updating only the runner-dependent digest. Their
original pins, samples and result hashes are unchanged.

The full lease run passed 38 tests per configuration and six million
generated comparisons plus one million wrapping comparisons. Local
Lean approved 274/457 sites, joined 2,383/3,217. The first combined
attempt found a duplicated string in the overlay patch. After fixing
the generator the repeated combined stage refused all 45 bypasses
and 45 replacements. The release facade measured 944 bytes versus
1,032 and 1,152. Stock still failed both layout assertions.

## Clip publication against the shared store

The producer and renderer arrive in RcRecords. One K operation now
reserves, binds and publishes the generational clip id and returns the
required user backing length. A free no longer needs a separate host
validation pass. The Rust fixture checks the newly issued handle,
rectangle bits, scissor, and the post-free generation. The unit test
reuses the first row across scopes, refuses a foreign producer and a
referenced free, fills the table and checks the 65th allocation.
The only survivor assigns the current extent to itself.

The first combined run reproduced the stock debug failure and hit
E0460 in doctests when a second staged overlay rebuilt the same Cargo
path dependency. Cargo's build lock did not cover rustdoc. The driver
now keeps an exclusive lock on the cache through probes and release.
A repeated combined stage uses its own cache. No Rust assertion or
source fixture was edited. The isolated result is 277/460 Lean sites,
39 tests per arm and six million cases plus a million wrapping cases.
The repeated integration matched stock debug results, all four frame
files and both release failure names. All 44 bypasses and 44 changed
replies were detected. The production join approved 2,386/3,220.

## Counted admission on the registered store

The K selection binds the index to a registration and carries its
RcRecords producer and renderer through the selected row loan. One
operation revalidates that loan, consumes RcPipeline, checks the
layout and vertex count, and runs the role and read policy. No Rust
branch chooses a layout result. Sample arguments refer to the
selected row's original bytes. The isolated test calls the lead's
registration and declaration functions, including their zero default
and a live published row. Production still borrows the Rust list.
The lead's registered provider has an Arena helper. For Wasm the unit
runner now uses the lead's linked_source visibility rule. The prior
receipts were rechecked against identical concatenated K and tests
before refreshing the runner hash. The samples and pins are unchanged.

The generated policy comparison executes the pinned counted.rs block
from selection through the final sample read. It recognizes actual
Rust refusals and compares the missing sample by its name. Refusal
strings on this pin omit the development code. The reduced run passed
4,096 cases. The full run passed six million plus one million wrapping
cases, 40 tests per configuration and 34/34 admission mutations.
Local Lean approved 281/464 sites and the join approved 2,389/3,223.
The staged adapter matched every stock debug outcome and rejected all
43 bypasses and 43 changed replies. The two release assertions failed
on both trees. The driver checks these sets independently.

## Committed order routes and owner changes

The original OrderHooks stored three host function pointers for two
possible observers. The scratch overlay uses the shared slot table
and registration to select the observer and validate the committed
slot before reordering. Set and remove use the same closed observer
tag. Selector 4 records a Y-only rule. Sync still performs the actual
Y comparison. The producer can supply any function over a live Pose.

Each queue page contains an RcOwnerChange paired with pose, kind,
index and presence flags. The presence flags distinguish world from
view zero and the unqualified spatial Bound notification from a
named part zero. K writes each row and checks both live counts before
drain. The host transports actual Owner loans in page order. Draining
drops unconsumed loans on unwind. No token outlives its page.

The first instrumented binding shadowed the route argument with the
probe mode. The adapter build failed with E0308. Renaming the K
argument to observer also avoids collision in the lead's own probe.
The changed file's rerun refused 30/30 sampled edits. The unchanged
notice page retained its 40/40 result. Reduced notice comparison
passed 4,096 cases, including the original break and membership logic.

## Final shared contract comparison

The final driver refused 46 early errors and 46 changed successful
replies. The 42 tests per arm and seven million checked comparisons
plus one million wrapping comparisons passed. The 543 sampled edits
include 533 refusals and ten documented equivalents. Local Lean
approved 294 of 490, joined 2,391 of 3,228. The four frames match the
stock hashes above. The final adapter measured 976 bytes against
1032 and 1152. Both release tests and the missing-Bun registration
failure remain visible in integration_attempt. The grouped test
selection and the host identity loans do not establish parity for
arbitrary producer callbacks, oversized name buffers, six-word AVL
loans or multi-gigabyte record mirrors. Keep the rows partial.

After the full comparison I removed an unused Record import from the
scratch Rust seam overlay. I checked that the regenerated overlay
differed only by that import, then reran the 51 render-core library
tests. All passed. The release overlay still warns about unused
planning_step and storage helpers. Repository checks passed, including
22 cap cases and 2,549 references with no errors.
