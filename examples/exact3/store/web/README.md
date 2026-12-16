# exact-store-web in Laser K

This experimental port targets Exact3 fa6a2bcc. The [plan](PLAN.md) assigns
ownership, release and publication. Each group's `coverage.csv` (A to K, see [GROUPS.tsv](GROUPS.tsv)) records actual
implementation and evidence, using the brief's line counts (including the
trailing empty line). A name in this **interface design** is a target until
its file has evidence. Rust still owns the file host, live run registry, parts of reads and
maintenance, and the platform checksum instructions.

Run `./check.sh` after sourcing the lane environment. In a separate
audit checkout source the shared port environment instead. The runner
then creates a scratch workspace under the temporary directory. Scratch contains
the joined module, generated bindings, native archive and temporary test
tree. After the ordinary suites, the runner collects all cases marked
ignored by both packages and requires a separate run of exactly that set.
The profiling feature adds a second ordinary run. The two repository
pins, Rust version and counts come from the environment and test logs.
`./check.sh bench` measures CRC-32 of the same 1 MiB SplitMix64
buffer, seed 0x5eed, alternating optimized Rust and K calls. Compare paired
elapsed times after warmup and report both ranges, a Rust repeat for
noise and memory separately. No production parity claim.

The two K dependencies in vendor are unchanged copies from the Laser
checkout at 75f76676. Only their implementation files enter the join.
All store text uses UTF-8 byte loans. Keys, paths and payloads are binary.
u128 identities use low and high u64. Scalar projections and index ranges
replace references. Error status, cause and detail survive separately.
Default is a zeroed descriptor unless a constructor is listed. Equality,
copy, debug and ordering derive from the fields. Monitoring and mutation
selectors are explicit session inputs where the Rust feature enables them.

## Public interface

The tables include feature, test and wasm-only exports. Names in braces
expand positionally. The native module reexports the group items and
parts reexports the plan and cutter items. Rust trait methods take an
explicit receiver in K. StoreRead uses the same getter and range entries.

| Rust root | K | State owner |
|---|---|---|
| Host, Files, files, claim_writer, busy, allowance | SwRequest, host token, sw_host_{files,claim_writer,busy,allowance} | Directory issues, host lends handles under exclusion |
| Pace, FULL, added, shared, maintained, held, owes | SwPace, SW_FULL, same fields | Store reports cumulative work |
| Options, default, slice_bytes, freeze_bytes, freeze_entries, freeze_extent, level_bytes, level_ratio, level_deletes, level_deletes_share, backpressure_bytes, replay_bytes, replay_entries, index_cache_bytes, list_runs | SwOptions, sw_options, same fields | Directory validates, handle copies |
| Leases, OpenLease, Drop, WorkerGrant, LeasePolicy, Guard, exclusive, claim, record | SwLease arena, SwOpenLease, sw_release, worker flag, sw_lease_{exclusive,claim,record} | Directory grants and revokes |
| WebDirectory, new, with_options, with_file_grant, with_granted_options, with_commit_slice_limit | directory owner, sw_directory_{new,with_options,with_file_grant,with_granted_options,with_commit_slice_limit} | Directory |
| read_manifests, destroy_checked, open_checked, open_read, open_next_read, open_next_read_when | sw_{read_manifests,destroy_checked,open_checked,open_read,open_next_read,open_next_read_when} | Directory retains admission state between begin and finish |
| StoreDirectory Handle, open, open_next, open_next_when, close, destroy | store ticket, sw_{open,open_next,open_next_when,close,destroy} | Directory changes published epoch only on acceptance |
| OpenFailure, refusal, during_repair, From | SwOpenFailure, status/detail/recorded/reason, during_repair, sw_open_failure | Open operation |
| Manifests, first_log, epoch | SwManifests, sw_first_log, sw_epoch | Directory owns snapshot through open |
| Requests, WebStore, FileRequests needed, finished | SwRequests, store owner, sw_needed, sw_finished | Store holds lists between calls |
| WebStore backpressure_count, written, claim, log_occupancy, maintain_flushing_log | sw_{backpressure_count,written,claim,log_occupancy,maintain_flushing_log} | Store |
| Store opened_durable, get, get_many, range, commit, maintain, space | sa_opened_durable, sw_{get,get_many,range,commit,maintain,space} | Store publishes, reader borrows through callback |

| Rust native | K | State owner |
|---|---|---|
| UNIT, COPY_LIMIT, VERSION, SELECTED, SLOTS, HEADS, SLOT_FILES, LISTED_FILES, RUN_HEADER, FRAME, HOST, NO_SEGMENT | SW_ prefix and same name | Codec constants |
| change_header, header_version, crc32, take_crc32_bytes | sw_{change_header,header_version,crc32,take_crc32_bytes} | Codec borrows bytes, observer owns count |
| Selector partition, store, selector_bytes, read_selector | SwSelector, SwId pair, sw_{selector_bytes,read_selector} | Codec |
| Slot store, generation, epoch, next, flags, logs, files, ids, frames, firsts, epochs, end, commit, root, ends, durable, synced, log_name | SwSlot, paired fields grouped in frozen/live SwLogRef and frozen_end/live_end, sw_log_name | Codec |
| slot_bytes, layout_slot_bytes, fits, read_layout, read_slot, read_root, read_head, head_layout | sw_{slot_bytes,layout_slot_bytes,fits,read_layout,read_slot,read_root,read_head,head_layout} | Codec, layout owner holds files and references |
| Slots root, layout, roots, heads, view, anchor, HeadView durable, class | SwSlots, SwHeadView durable, newest/oldest | Directory installs selected root |
| Heads Sound, Twins, FirstSlot, Above, slots_length, slots_version, validate_epoch, read_slots, read_slots_by | rule 0..3, sw_{slots_length,slots_version,validate_epoch,read_slots,read_slots_by} | Codec |
| run_header, run_file, manifest_logs, manifest_with, manifest_shown, manifest_files, validate_options | sw_{run_header,run_file,manifest_logs,manifest_with,manifest_shown,manifest_files,validate_options} | Codec |
| Ids store, file, session, log_first, log_view, segment_data | SwIds, sw_{log_first,log_view,segment_data} | Group |
| Group new, at, after_group, owes, place, covered_end, open, append, host, barrier, settled, floor, close, floor_anyway, reservation | SwGroup, sw_group_{new,at,after_group,owes,place,covered_end,open,append,host,barrier,settled,floor,close,floor_anyway,reservation} | Group |
| Segment number, frame, logical, records, group_starts, empty, epoch, first | SwSegment, sw_segment_{empty,epoch,first} | Replay |
| Replay segments, end, zero, fresh, copied_end, floor, records, replay, replay_by | SwReplay, copied + copy_start/copy_end, has_floor + floor, sw_{records,replay,replay_by} | Replay |
| Chain Sound, SessionAnywhere, NoWitness, ForeignFrames, AnyLength, CopyTwice, FromOrigin | chain rule 0..6 | Replay |

| Rust native::parts and table | K | State owner |
|---|---|---|
| Part file, offset, length, checksum, first, last, rows, deletes, stretch, leading_deletes, trailing_deletes, values, named | SwPart with binary key ranges | Listed run |
| Limits cap, floor, default, Families new, of | SwLimits, sw_limits, key ranges, sw_families_new, sw_family | Native store |
| Keys count, key, Step Move, Rewrite, Plan fixed, Planned, new, next, suspend, restore | sw_keys_{count,key}, SwStep.moved, SwPlanned.fixed, sw_plan_{new,next,suspend,restore} | Planner |
| Source Rows, Part, Out Move, Write, Cutter, Cut, new, suspend, restore, resume, kept, row, moved, finish, take | SwSource input SW_NONE for rows, SwOut.moved, SwCut, sw_cut_{new,suspend,restore,resume,kept,row,moved,finish,take} | Cutter |
| table PAGE, Ref file, offset, checksum, Sums bytes, rows, deletes, stretch, leading_deletes, trailing_deletes, values, of, add | SW_UNIT, SwRef, SwSums, sw_sums_{of,add} | Table |
| Pages read, checked, write, Decoded | sw_pages_{read,checked,write}, SwDecoded | Page provider, checked page cache |
| Table pages, moving, new, sums, lookup, parts, pages(), rewrite | provider token, moving file, sw_table_{new,sums,lookup,parts,pages,rewrite} | Table |

| Rust native::runs and list | K | State owner |
|---|---|---|
| SEAL, VALUES, PUBLICATION_CALLS, APPEND_BYTES | same with SW_ prefix | Native store constants |
| RunFile number, id, end, referenced, values, stated_end, stated | SwRunFile, sw_{stated_end,stated} | Layout |
| Layout store, tables, files, list, commit, opening | SwLayout, sw_opening | Native store |
| RunFiles layout, publish_layout, stage_runs, reserve_runs, run_extent, check_run, read_into, advise | sw_files_{layout,publish_layout,stage_runs,reserve_runs,run_extent,check_run,read_into,advise} | Native store requests, host performs |
| Config families, seed, seal, slice, call, limits, slot, blocks | SwConfig | Native store |
| Native store, new, seed, counts, value_files, part_files, staged, tables | store ticket, sw_native_{new,seed,counts,value_files,part_files,staged,tables} | Native store |
| written, log_occupancy, move_live_log, backpressure_count, flush_records, serving, run_space, over_space, maintain_flushing_log, maintenance, read_split, rewrite_work | same with sw_native_ prefix | Native store |
| FileRequests needed, finished, Store get, get_many, range, commit, maintain, space, opened_durable | sw_native_{needed,finished,get,get_many,range,commit,maintain,space}, sa_opened_durable | Native store |
| JobStep Append, Sync, Root, Job Flush, Merge, PartCleaning, ValueRelocation, Maintenance None, TailCount, Freeze, Staging, Prepare, Job, Idle | SwHolder.step 0..2, kind 1..4 and stage tag 0..6 | Holder |
| take_read_work, write_apart_at | sw_take_read_work, sw_write_apart_at | Observer |
| list PAGE, LEAF, Item File, Child, Page at, items, Tree root, count, levels, files, holds, pages | SW_UNIT, SW_LIST_LEAF, tagged SwRunFile or first + SwRef, SwListPage, SwTree, sw_tree_{files,holds,pages} | Layout |
| list Trust Sound, SumOnly, read, rebuild, reseal | rule 0..1, sw_list_{read,rebuild,reseal} | List writer |

| Rust observe and observe::write | K | State owner |
|---|---|---|
| Reading nanos, spans, runs, merged_runs, start, finish | SwReading, sw_observe_{start,finish} | Session observer |
| write Cause Log, Rows, Freeze, Job, Read, Write, Checksum, Sync, Slice, InlineSlice | cause 0..9 | Write observer |
| Work bytes, calls, nanos, max_nanos, Job file, reason, driver, inputs, frozen, output, published_by, work | SwWork, SwWriteJob with presence bit and ranges | Write observer |
| Reading work, jobs, drivers, start, finish, driver | SwWriteReading, sw_write_{start,finish,driver} | Write observer |

## Development projections

Seeds are oracle-only mutation identifiers in declaration order from zero.
Counts occupy the observer's u64 array in field order, preserving signed
bits, array lengths and boolean tags. The following field lists give the
indices by prefix sum of the preceding widths.

### native::parts::Seed

`None`, `FirstKeyOnly`, `TouchMoves`, `NextAtBoundary`, `RewriteAll`, `ScanGaps`,
`NoGapCut`, `FloorOnlyWritten`, `LoneCrossesGap`, `WholeTable`, `ScanLeaves`,
`PartStretchOnly`, `SplitRawBytes`

### native::runs::Seed

`None`, `RewriteAll`, `NoGapCut`, `CopyMove`, `SlotBeforeSync`, `AppendBelowEnd`,
`FreshFile`, `OpenReadsLeaves`, `UncheckedBlocks`, `NextAtBoundary`,
`PublishAtEnd`, `CollectComponent`, `Unnarrowed`, `DropDeletes`, `FirstKeyOnly`,
`NoFloor`, `NoCleaning`, `DensestFirst`, `PartsOnly`, `SumOnly`, `StageOne`,
`OpenChecksAll`, `LengthAtOpen`, `UnmeasuredFiles`, `WholeCount`,
`JobsBeforeCount`, `SlotOnly`, `WholeList`, `FirstUseRelists`, `ListInPlace`,
`UnheldTable`, `ScalarGather`, `RowLocalCandidates`, `RetainedRetiredTable`,
`PortableReads`, `EagerRangeTable`, `NeverApart`, `ApartAt4096`,
`RetainedRetiredBlocks`, `UnboundedBlocks`, `ReadsBeforeAdvising`,
`ValuesReadAlone`, `FixedWindows`, `FooterAndRootApart`, `NoGaps`,
`GapsUncharged`, `RetriesRefused`, `TrustsShort`, `AdvisesLoneValue`,
`UnboundedKeys`, `WindowOrder`, `ShortAtOnce`, `KeepsRefusedBlocks`,
`UncheckedValues`, `ChangesReadValue`, `RootBeforeValues`,
`RelocationBeforeValues`, `PublishedTails`, `PartBytesOnly`, `DropsAsMet`,
`KindFromHeader`, `FlatValueTrigger`, `FlatRestAllowance`, `FullestValuesFirst`,
`SharedStalled`, `NoOwedMerge`, `Unconfirmed`, `SetOnlyR`, `SkipsOnePart`,
`RelocatedMoved`, `RelocatedDropped`, `RelocatedDuplicated`, `WholeCall`,
`RelocationInOneCall`, `RelocationReadsTwice`, `TwoHolders`, `KeptAfterFull`,
`PublishBeforeWhole`, `UnsyncedTails`, `SpareKeptAtDiscard`, `BuiltWhole`,
`ReReads`, `CutAtCall`

### native::runs::Counts

`written: [u64; 6]`, `parts: [u64; 2]`, `reads: [u64; 6]`, `table_visits: u64`,
`table_peak: usize`, `table_retired: usize`, `advised: [u64; 2]`, `block_peak:
usize`, `block_retired: usize`, `block_changes: [u64; 2]`, `delete_probes: u64`,
`jobs: [u64; 4]`, `largest: u64`, `by_kind: [u64; 4]`, `slices: u64`, `held: [u64;
2]`, `narrowed: u64`, `merging: bool`, `slack: i64`, `short: u64`, `created: u64`,
`overrun: u64`, `made: [u64; 4]`, `stagings: u64`, `first_uses: u64`, `cleaned:
u64`, `cleanings: u64`, `emptied: u64`, `left_publications: u64`, `streams: [u64;
4]`, `dead: [u64; 5]`, `files: [u64; 2]`, `beside: u64`, `list: [u64; 4]`,
`run_files: [u64; 2]`, `values: [u64; 7]`, `summary_bytes: u64`,
`relocation_parts: [u64; 2]`, `plan: i64`, `admitted: i64`, `forced: [u64; 2]`,
`steps: [u64; 3]`, `holding: u64`, `holders: u64`, `discarded: u64`, `holds: u64`,
`spans: [u64; 4]`, `begun: [u64; 4]`, `built: [u64; 3]`, `memory: u64`, `builds:
u64`, `building: bool`, `returned: u64`


## Joined boundary

The adapter in oracle/adapter/overlay.py substitutes Rust bodies in a
scratch copy only. Its replacement list is the executable inventory.
The slot array has 25 u64 words in SwSlot declaration order with each
nested record flattened. The layout array carries IDs, commit, table
count, list reference and count, file count, six triples and five words
per inline file. For a hydrated list the writer also receives the sorted
overflow numbers. A seven-word result gives the root and anchor indices,
the optional durable, newest and oldest head indices, the current head
generation and a valid-slot mask. A 182-word result also contains each
valid descriptor. Only status zero publishes a selection.

For public native readers and writers, K owns validation, field ordering,
bounds, checksums and selection. Rust supplies result Vec storage,
projects the return types, retains observation and handles actual file
calls. The host supplies CPU feature bits, thread-local storage,
clock spans and platform-specific instructions. The adapter does not replace
all store logic. Native read_root uses sw_read_slot with head false
and head_layout uses sw_read_layout with head true.

The Rust harness has 11,492 lines and the benchmark has 32. The adapter
has 7,469 lines including its overlay scripts. Python and JS runners
add 587 lines. K replay helpers use 2,350 lines. These counts exclude
generated bindings, generated vectors and the mutation manifest.

For the manifest pair K drives slot order, bounded length requests,
authentication, error precedence, run decoding, selection and encoding.
Each step takes a completion token and produces a file request or a
terminal result. A zeroed loan of 64 u64 words holds eight control words
and two candidates of 28 words each. An interrupted read drops this
private loan. The file layer performs the requests and exposes the
selected Rust record. It retains any error text across the ABI.

K owns the first log page, its length and checksum checks, new-log
write and flush order, tail repair and certification failure policy.
The ten-word operation loan begins with the five Log fields. Pending
operation, token, length, extent and aligned end follow. Terminal status
10 indicates absence or an uncertified open, depending on the operation.
The frame writer consumes ordered batch entry loans and fills one output
allocation. The host drops it on failure. K places all continuations and
excludes their bytes from the running checksum.

The validating reader owns a 43-word cursor, a 28-byte field loan and
the lifetime of a read window and lazy CRC tables. K sets their sizes,
carry range, read position and count. The adapter supplies the requested
storage, moves the indicated window or makes a file call. An entry
request borrows the next row buffer, which K fills directly. A successful
finish orders the pending rows once. The K row owner sets buffer capacities, orders edits and publishes
the handle directory. On failure the
adapter releases all unpublished rows, fields, tables and window bytes.

## Row storage

The K row owner chooses buffer capacities, assigns handles and tracks
put bytes, edit count and the key-length histogram. A handle occupies
four u32 words. Gathered handles carry two more words for the prefix.
The directory has one pair per 256-handle leaf. Only the occupied
prefix of each leaf is visible to an iterator. The adapter lends the
key bytes of a requested handle, grows a buffer on demand, swaps
merge loans on request and presents the resulting slices with Rust
lifetimes. K selects the split point, merge winner and next cursor
position. An already sorted stream needs no merge scratch. A rejected
replay drops its private generation, including superseded values.

The adapter includes Rust test-only allocation defects to reproduce
the pinned workload. Its regular data storage consists of Vec loans,
the work-counter cells and copies of cursor fields. No shared pointer
crosses the ABI. A caller must return each loan to the same operation.

## Native part jobs

A plan's fixed-size state and four words per input capture its cursor
between calls. K asks for key pairs, family numbers or a lone part's
metadata. It only requests permission to keep deletes when the part
is unfixed and would otherwise move. Contiguous ranges per input
produce the result in newest-first order. The host retains the key
loans, fixed-address list and policy callback across suspension.

Each cut keeps the open and held units, ordered source ranges, counts,
the gap cursor per older run and kept families in growable loans.
K picks a same-family neighbor, delays a decision that needs more
input and computes the split on the sum of the original charges.
K copies settled sources into a FIFO of output descriptors and
releases their old slots. It sizes and compacts the FIFO and restores
the last key and kept families on resume. Suspend transfers the state
without persisting a K slice. Rust lends the backing buffers and
projects source variants for the caller. K also packs family key bytes,
checks their strict order and searches their boundaries.

K lays out table pages in a borrowed 4,096-byte buffer, packs complete
entries to a balanced target, reports when the caller must flush,
zeroes stale bytes and seals the result. The ten header words hold
level, count, seven sums and the cursor. A decoded 15-word entry
holds two key ranges, file, offset, checksum, seven sums and named
files. Counts and lengths are checked before publication. Caller
storage for decoded keys, child references and page pins stays in
Rust. K keeps a path of up to 33 levels and requests the next page,
part or pin release. K groups sorted requests, searches by bound,
checks child levels, tests moving-file reachability, partitions edits
and merges leaves before publishing a new root. Both grouped lookups and
rewrites use a K stack of 33 frames. Each holds the level, page
width, two request intervals and a local cursor. The K owner
emits the exact absolute slices for the next child and requests
the release of the current page before revisiting its parent.
Rust lends the immutable page, accumulates requested child loans
and reports key capacities. K totals those charges, packs each
page to its computed target and selects its child name. Rust
allocates the vectors of decoded children and their owned keys.
The broad header and reserved-count suites also pass their original
inputs through the group A codecs and group C recovery decisions.
Their directory and store operations still involve Rust.

## Native log groups

The group state loan has ten u64 words in order. They are store low,
store high, file, session, start, end, copy length, closed, owes and
since. Closed distinguishes no pending result, copied and uncopied.
K decides the output and copy loan sizes, writes frames including
unit crossing words, reserves physical extents, closes barriers and
settles debt. A host pair leaves a zero hole in the group copy at its
original position. A successful barrier transfers that copy. The Rust
adapter resizes storage on request and keeps one end projection for
the unmodified crate-private tests.

The packet reader accepts a byte loan and a position. It verifies
identity and length before requesting a data loan. It checks padding,
host fields, engine framing, checksum and logical length before
publishing offsets and the usable data range. The chain reader probes 16 candidate
units. A successful probe retains offsets into the immutable log.
The next read can consume a copy without an extra sum. Cache entries
distinguish the group place and primary unit. K chooses session
continuity, logical gaps, copy disagreements, floor witnesses,
freshness, frozen-end errors and the first floor. It publishes only
after finishing all checks. A row is four words giving physical data
position, logical offset or the segment marker, byte count and the
group start flag. K restores the original logical page or record,
including inner continuation bytes. The adapter supplies the loan
sizes requested by sw_chain_size, drops them on error and projects
validated descriptors into the caller's Segments and Replay. K keeps
a separate cursor over the public record lists for Replay::records().

## Run index

The open cursor has ten words. Its phase, offset and count request
the next loan. Its other seven words describe the index, root level
and sum, longest key, last commit, deletes and rows. Only successful
completion publishes them. The file layer supplies the observed
length and each requested window. Opening reads the header, footer
and root. A non-root check also gets its parent separator and upper
fence. The host can select job tables for computing these checksums.

K encodes page entries, chooses splits, and forms each upper level
from descriptors with offsets relative to the previous level's base.
The builder has eight words, documented in D/build.lsrk. The Rust
adapter provides the buffers, mirrors the start of the index for a
private Rust test and transfers the root loan to the run. K checks
row size, writes the row, marks its filter and produces the first
key and descriptor at block completion. The builder uses
a contiguous u32-indexed loan per level. A level must fit in that
loan. The largest tree fixtures here do not explore that limit.

The page cache uses a K array sorted by offset. Each triple holds
an offset, a byte charge and a reference bit. K requests releases in
clock order, preserving the hand across insertions and reporting any
growth needed. The Rust adapter holds one immutable page pin per
row. K asks for seeks, probes and reads for a sorted point batch,
including the shorter prefix for an oversized single-key block.
K chooses the path prefix, downward and lateral steps and successor
fence. The adapter holds page loans and performs file reads. Native pointer hits
validate the key width, filter, references and fences. K finds each
answer and bounds a loaded interval in either direction. Rust keeps
the platform-specific representation of a tagged entry. K decodes
the tag, plans reads against credit and decides whether to retain
the buffered block. It orders cache probe, read, verification and
publication. A failed page never reaches the cache. The first call
that cannot afford the payload may retain its position in the index.

K checks row order and size, first and last fences, deletion counts,
block checksums and the filter computed from decoded keys. A matching
delete holds its request against older runs. The block size selects
the answer path. Up to 4,096 bytes the caller copies a borrowed
value. Above that bound K compacts a single large value into the old
block buffer. Rust lends safe slices, dispatches the visitor, copies
duplicate answers and transfers ownership of the final allocation.

## File space and job selection

The quota has five words and a file map. Refreshes build private
candidates so a failed length request leaves published accounting
intact. K decides when to refresh, which files to count and how to
change the reserved, written and reclaimable figures. The host
supplies exact lengths, available space, the native layout predicate
and the buffers requested by the map. A compressed binary trie
orders 32-bit file numbers, supports replacement and removal and
reuses triples from a free list. An independent inventory walk
deduplicates named and present files before summing their sizes.
A four-word reservation records the log charge, live put charge,
maximum put key and strict bit.

K uses six numbers per run to decide which adjacent deletions,
levels and backpressure conditions warrant a job. It projects
a half-open interval for each chosen job and apportions cache
space after checksums. Rust still drives the maintenance ticks,
runs the jobs and publishes the new manifest. The test recorder
compiles the unmodified private modules with observation functions
appended in scratch. It can therefore inspect the original quota
and the exact jobs chosen before execution.

## Batch reads and scans

K visits the live and frozen generations in order. A deletion is
a hit. It drives a heap sort over borrowed key and position pairs,
then compacts the remaining requests in place after each run.
The caller lends the answer array and copies the selected value.
For a bounded scan K validates both keys, even for a zero limit.
The two memtables and up to seven runs lend one entry apiece.
K tracks the newest winner and masks for equal keys and deletes.
The visitor sees at most one value. A stop releases the loans
without advancing. K charges each run for adjacent deletions
only after delivery, including work done by a reentrant visitor.
The adapter supplies callbacks, cursor lifetimes and result storage.

The extra scheduled run covers open, replay, run, ahead, law,
room, upgrade, cycle, full, key limits, run limits, tree and
level work, policy cuts, space reservations, conformance,
maintenance instruments, crash exploration, churn, empty-store
recovery, merge debt and queued work. It clears EXACT_STORE_WRITE_FIXTURE so the
fixture writer produces the images without updating the oracle.

## Leases and commits

The registry holds an unnamed state and a sorted set of named states.
Each has four words for count, exclusive bit, generation and epoch.
K probes paths by their platform comparison, retains the greatest
published pair and erases an unrecorded named entry after its final
release. Rust supplies Path comparisons, weak handles and backing
storage. Worker grants remain a separate host policy.

The commit cursor distinguishes a writer refusal from a retryable
quota refusal. It requests a fresh reservation check after every
forced slice and charges backpressure only once after success.
The encoded record and a seven-word candidate stay private through
the write and any required barrier. K computes the aligned end,
strict prefix, checksum and saturating share of the replay budget.
Rust holds the actual file, error text and row loans. The adapter
still invokes the row edits and the maintenance code on request.

## Native job selection, staging and reads

K weighs part and detached value bytes. It compares deletion
density and reclaimable bytes with the level thresholds and
returns two separate optional intervals for merge and flush.
A suspended merge keeps its input interval. For a pinned oldest
run K estimates remaining bytes by dividing before multiplying,
keeping the exact fraction with two u32 counts. The host supplies
the native holder, relocation and cleaning figures.

The four streams use two slots each. A staging plan requests a
single host operation and installs the returned identities only
on success. Space refusal sets the unstaged flag. Other errors
leave the slots intact. K chooses the stream and removes a spare
when the writer first uses it. K returns the descriptor, including
its identity, initial extent, reference count and file kind. The
host installs it in the live file registry. K charges creations by
stream and records each staging and first use once.

K decides whether a read must wait for a fresh call or can proceed
in chunks. It requests a suffix read for the opening footer and
directs reads to the resident bytes, suffix, block map or file.
The decoded-page cache lends addresses and timestamps to K, which
chooses an insertion point and the least recently used victim,
including the 256-slot and 1 MiB bounds. The adapter holds the
page references. K checks a range's separate key, value and
detached-value limits before delivery.

## Block map

Each slot owns one file and offset, two links for age and a link
for hash collisions. K allocates slots from a free list, doubles
the bucket array on exhaustion and rebuilds chains without moving
any pin. The host lends the backing arrays and holds one raw or
checked loan per occupied slot. A hit moves a slot to the newest
end only after the descriptor check. Retirement uses a half-open
offset range. When a new block would exceed the charged bound K
first asks for optional pointer layouts to be discarded and only
then chooses a victim. The admission charge still uses the Rust
format's conservative node accounting. The host supplies ABI
sizes. K computes the two roots, per-entry share, checked layout
charge, byte total, touch counter and peak. The allocation tests
run on both small and full cache limits.

## Opening and destruction

K requests length probes for an empty directory, checks for both
manifest slots and selects the requested or next epoch. It validates
the frozen prefix and chooses between first publication, a new log,
a writer claim or retaining the recovered head. K also sequences
destruction after lease admission. Rust supplies the file and row
storage, drives replay and executes the requested host operations.

## Detached values and part walks

Each detached pointer requires a listed value file, a nonzero
length within the batch bound and bytes after the header within
the published file. K sorts valid requests by file, offset and
original position using the batch heap. It assigns extents and
counts loans, subtracting every intervening gap from the same
window allowance. Invalid requests keep an empty place for
individual resolution. Rust executes the reads, retains buffers,
checks the requested values and applies reference changes.

K selects the next listed part and tests the far boundary before
admission. A cached image skips the opening charge. K chooses
between waiting for credit, a resident read and a file window.
The adapter opens images and runs the block cursor. K updates
the output shape as the encoder consumes each row, including
leading, trailing and longest deletion runs. Rust owns the live
writer and the remaining maintenance loop.

## Observation and overflow pages

For exclusive read spans K charges the old category at every
switch. Returning to a parent leaves its span count intact.
K counts runs and accumulates bytes, calls, elapsed time and
maximum latency for each write charge. A nested job suspends
its parent even when the new file is absent. Rust keeps thread
local storage, host clocks, borrowed labels and callbacks.
With observation enabled K selects the checksum path for a log
span. The actual CPU-specific instructions still run in Rust.

K encodes and decodes each 4 KiB list page, checks both sums,
store identity, kind, padding, count and key order, and chooses
the packing width and when a pool needs a neighbour. K converts
the stated end and value flag. Its read cursor descends one level
at a time, verifies every separator and checks global leaf order.
The rebuild cursor can keep an unchanged page, write the pending
pool or absorb the last kept page at the tail. K selects the
sealed files to move out of the slot while preserving open files.
K compares every entry field and counts the bytes of all live
list pages per file in a hash table. The holder keeps its own
snapshot across a suspended publication. Rust holds the tree
vectors and executes the requested writes.

## Cleaning and slice boundaries

K selects the sparsest eligible file with an exact rational
comparison. Continued fractions avoid overflowing u64 products.
A sealed file has priority over an open file and the oldest file
wins a tie. The physical length includes any tail past the last
publication. K tests the total dead bytes as well as their ratio
to the live bytes. K loads all inputs before requesting the
output stream, stops at the byte limit, reuses copies by source
address, asks for page reachability and requests table rewrites.
The starting waste survives each slice until the victim retires.
Rust holds part loans, follows page references and applies the
requested copies and table edits.

K checks a merge's input interval against the suspended one and
searches the frozen keys and each input for the restart position.
The last part that starts at or before the boundary may still
straddle it. K computes the remaining shape with the same counters
as a fresh part. K requests each outstanding tail and keeps
a reader across an incomplete call. It indexes the slice output
and the oldest input by file and offset. K decides which keys
to remove, which readers to release, which parts to insert and
whether a merge remains suspended. Rust supplies row and table
loans, holds the pending writer and applies the splice.

Seven test files supply fixtures or register modules and contain
no independent test functions. Their evidence names consumers in
the original suites. The offline drain instrument runs one
64,000-row case with a 3,000-edit spell and ten deletes per commit.

## Held writes, relocation and component merging

K decides which consecutive values can share a buffer, when to
reserve the entire slice, how many bytes a call takes and when
the front write leaves the queue. It tracks outstanding, resident
and cumulative bytes and locates held readback spans. Rust holds
the buffers and drives the append and publication loop.

K computes physical allocation, the two commit space bounds,
the rest allowance and candidates for relocation. The cost cursor
counts every rewritten part, including a part spanning multiple
slices. K searches for overlap with older runs, chooses the least
key with newest source winning ties and distinguishes a losing
pointer from other duplicates. Rust retains the input chains,
confirms the victim and issues the copies.


## Maintenance page loans

A call starts by setting the read counter baseline and clearing
the stall bit. K plans each chunk against remaining credit and
updates the meter after successful I/O. It owns a stack of pending
references and a separate hash table of pinned addresses. Rehashing
preserves the pin numbers. A stalled job retains its pending stack
and decoded page loans. Clearing the job releases both collections.
The host owns the reference-counted Rust objects behind the pins.

For a matching repeated root the reference can panic while borrowing
the pending stack. K reports an existing pin. The adapter checks the
checksum and expected level first, then reproduces the reference
panic. The recorder constructs that state through private access.

## Controls on the comparison

Each generated trial compares entry and header bytes, cuts and
damage, selectors, run identity and kind, manifest rewriting and
listing, and two split checksums. The optimized native executable
reports the seed and first differing trial. The generated inputs
supplement the ordinary three-arm and Wasm replay. This extra pass
covers the listed codecs only.

A test-only copy of the generated Rust bindings supports a negative
control. When the switch is set, every exported store function
returns a default result. The ordinary checksum test must pass
with K and fail under this switch. The compiler output remains
unchanged. This detects a total bypass, with separate mutations
for individual behaviors.

## Profiling sessions

The read clock holds nine exclusive totals, nine span counts,
two run counts and the active part. K closes the previous span
before changing parts. A nested return restores its parent
without counting a new span. The host samples the clock and
holds the per-thread state until finish.

The write recorder interns driver labels by checksum and compares
collisions byte for byte. It reuses the stable page hash for
job handles. K attributes each span to the total, driver and
current job. A scope for an unlisted job suspends charging to
its parent. Rust retains static strings, input loans and the row
callback. Only finish projects the public ordered maps.
A separate deterministic clock drives a 67-job comparison of
the original and the forwarding layer.

## Point batches and files returned by open

K validates the whole batch before allocating results. Live and
frozen hits, including tombstones, suppress queries against the
runs. K sizes the pending request loan, sorts by key and original
index and directs scan cursor loads and advances. The host keeps
the output buffers and executes the requested cursor calls.

For each unclaimed file K asks the host about its native layout
only after excluding the manifest slots, live log and manifest
entries. The pending file survives an output growth request.
The browser path skips the host check. Publication returns the
finished numbers in inventory order.

## Appending a run

K computes the next aligned position and whether a write can
stay in the current file. A fresh file accepts its first write
even if the write crosses the seal. A later write takes the
first available spare, continues past the seal with an overrun
charge, or reports full when no file exists. The caller queues
the bytes before K records the touched end and per-cause totals.
The writer charges each row for its entry, and the first row
of each block for the checksum, index entry and key as well.

K adopts the touched ends, preserves physical tails and selects
which open stream to keep. It charges reachable parts and pages
in order and stops at a missing or wrong-kind file. Value files
retain their own reference counts. K chooses the files to retire
and orders value writes before part writes before the root. Rust
applies the requests to the file map and prepares the root loans.

The multipart checksum cursor returns one request per part.
With profiling enabled the host applies available processor
instructions and returns the accumulator. Without profiling the
cursor uses K's Castagnoli table. A wide step closes its span
before counting the scalar remainder.

## Detached values

K selects the representation at flush and applies signed reference
changes only through the last published key. The first missing
file, wrong file kind or overflow stops the changes. Earlier
charges remain visible. Rust supplies storage and runs the append
and file callbacks.

The extent planner returns the permutation for scatter reads.
K assigns each extent its interval in that permutation and chooses
the response to a short or refused read. A short multiple read
retries its values separately. A short singleton fails at its
turn in the original order. In a scan the last borrower marks
the extent for release after the visitor returns. Rust keeps the
file buffers and performs the reads and releases.

## Run file checks

K validates the descriptor and file kind on every use. It asks for
the published length check on the first measured use, even if an
earlier unmeasured use verified the header. Each successful query
can raise the known logical length and allocated bytes independently.
The K cursor charges header reads before checksum verification
and publishes a checked file only on success. A refused check
retains a successful extent measurement. A retry asks for the
header again.

A maintenance call examines up to 64 file descriptors and uses
the next descriptor as its resume key. It checks files with no
references, including their headers. Files with references need
only a length query when still unmeasured. Rust lends ordered
descriptors and stores the returned lengths and verified handles.
It applies the resume key after every operation in the pass succeeds.

## Native worker

On a maintenance call K first requires a complete tail count. It
then filters returned file numbers, decides on a freeze, gives
priority to an existing holder, and checks staging. With no such
work the worker requests a flush or merge job, then checks value
relocation and cleaning. It clears a refused staging on a full job
result so the next call can try again. Rust supplies session facts,
runs the chosen job and records observer spans. K computes the
pending record count and whether the store owes work. Native point
reads use the same validation, memtable probes, request queue and
heap ordering as format 1. Rust lends the session and result buffers.

## Held native writes

K chooses each build, write, sync, root publication and release step.
A write call reserves a prefix of the queue, retaining the largest
destination end per file in first-use order. A copy charges the source
header once even when several writes read the same file. Partial reads
retain their progress. K updates the completed prefix only after the
write returns. A failed reservation can increase allocated space
without increasing the written extent.

K orders the dirty files that precede the root and the files that
still need a flush afterward. Cancellation returns an unused spare
and clears its provisional charges. Rust lends the write buffers,
hosts the builder, file operations and session tables, and applies
the resulting layout and handle changes.

## Format 1 maintenance

K chooses whether to return retired inputs, publish a written
merge, resume a flush, or look for a new job. It asks for a fresh
allowance only when a job could start, then repeats the choice
on that figure. Probing the finished queue leaves it unchanged
until the last requested file length has arrived. K removes absent
entries by descending index and advances the probe cursor over the
remaining queue. Rust returns the released lengths to the quota.

K merges each key in one pass. Its bit mask names every input
that must advance, and the newest member supplies the value.
Older values spend input credit. A positive filter answer survives
a full block. The rewrite records the exact pending position,
output credit and distance to the next flush. Rust lends one row
per input, loads missing blocks, copies buffers and executes the
requested I/O.

For a freeze K checks number exhaustion before releasing an
overlapping merge. It orders the old log flush, new log header,
slot write and installation. For a completed rewrite it builds a
private candidate list, computes the other job's new range, and
preserves the learned delete count up to the number of deletes
left. A call that syncs an output returns before publication.
The host applies the retiring handles and charge changes only
after the new slot is durable.

### Job turns, cleaning and native chain reads

G/turn decides when to check a writer, issue a slice or publish.
It distinguishes a failed operation that stops the store from a
full flush that leaves the next call available. J/cleaning uses the
active victim's saved charge, checks table references and projects
copy handles from J/jobpins. I/fill keeps the part and cursor
separate. It retries the part if opening fails and keeps an open
cursor if a forward read runs out of credit. Rust lends file and
page handles, stores pending job objects and performs callbacks.

## Generated slot comparisons

Each of the million seeded trials also constructs one root and one
head. The trial compares both wire encodings, both layout readers,
the slot and head decoders, version handling and a seven-unit file
decision. The comparison includes the selected layout, root and
head arrays, anchor, durable slot and class endpoints. A failed
comparison prints the trial and stream state for reproduction.

## Native point and range reads

I/query walks the run list newest first for a point lookup and a
delete probe. It decides when a part must be found, opened, filtered
or pointed, when the read credit stalls the probe and when a pointer
payload is missing. For a batch it keeps the pointer window across
run boundaries, caps a window at 64 pointers or 1 MiB and restores
the original request order of a detached read. I/range opens a
native range from its bounds and limit and charges each held row.
Rust lends pages, values and the held row vectors and calls the
visitor.

## Relocation victims and copies

J/victim scores each confirmed candidate, keeps the older file on a
tie, separates the most dead marked file and chooses a normal or a
forced relocation. It charges an active or a candidate relocation
and projects the plan of a file without copying its value lengths.
J/transfer decides per row whether a pointer is copied, kept or
refused, stops once the slice's appends reach the stop, encodes the
new pointer and names both files of the reference change. Rust keeps
the file maps, the part encoder and the copy I/O.

## The walk of a job

J/walking decides every operation of a call of a job's walk: drain
the writer, test the slice's stop, test the pause, take the next row
of the open component, ask whether a delete is kept, write or drop
the pending row, take a plan step, move a part, open or close a
component, finish the cutter and return the output. It keeps the
finishing, open-component and pending-row flags across calls in the
walk's two words. It clears the pending flags when it asks the host
to take the row, so a failed write leaves no pending row on either
side. Rust holds the component, the pending row, the plan, the cutter
and the writer and performs each operation.

The vectors are the reference's own walks. `oracle/walking_record.py`
adds trace calls, and nothing else, to a copy of the unmodified
walk.rs. The file host's tests then run against that copy. Each walk
records the request it made and the reply it got, the start of each
call and a failed call. K must make the same request at every step.
The stop decision is recorded at each relation of appended bytes to
the stop.

## Which tests reach the native store

[observed] The crate's own tests and those of exact-store-web-host
never construct a native store. A traced copy of the crate recorded
no walk in all 456 of those active tests. The native store runs end
to end only in exact-store-file-host. From this version the check
also runs the unmodified file host tests, 1,007 active cases in seven
binaries, against the adapter. That run found a defect in the point
probe adapter: the delete probe's hit (request 6) fell through to
`unreachable!()`. Four file host tests failed on it. The earlier
web and web-host runs passed because they never reach that path.

## Groups

[GROUPS.tsv](GROUPS.tsv) lists the eleven groups of the plan with
their Rust files and needs. Every group is marked `lead`, because no
group lane was staffed and the lead ported each group. Each Rust file
has one row, in its own group's `coverage.csv`. The root check reads
the union of those tables.

`X/check.sh` checks group X and writes `X/evidence.json`. It selects
the vector suites whose cases reach a K function defined in `X/`. It
runs them on the three builds and on Wasm, and it runs every seeded
mutation whose target text lies in `X/`. Lean verifies only the joined
crate, so a group records the join's Lean counts. The adapter is
crate-wide, so a group's rung-3 results come from the root
evidence.json. The group check refuses to run unless that evidence
names the same compiler and the same joined K source. `./check.sh`
runs the root check and then every group. `./check.sh groups [X ...]`
reruns only the group checks.
