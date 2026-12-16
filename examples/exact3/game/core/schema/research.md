# Registration experiments

The stock description fixture uses a capability maker that panics if
called. The Rust oracle includes that file and uses its tick rate.
Ten additional admissions compare policy boundaries through Sim::new.
A page size of 2^32 + 64 must be rejected before narrowing. An invalid
rate takes precedence. Lean and three execution arms agreed, and four
seeded changes failed replay. This first experiment covered admission policy.

An initial rustc invocation guessed debug/deps and failed with E0463.
Cargo here can use a separate build directory. The harness now reads
artifact directories from Cargo messages and sets both build directories.

## Resolution

The table uses eight u32 columns per descriptor in caller-lent storage
because the portable target lacks arenas. It holds declaration slots,
ordered views, resource bases and the first keeper. Each maker request
resumes with another name and a fresh candidate. This repeats validation
but preserves constructor side effects and early rejection. No slice or
address escapes. Duplicate names compare UTF-8 bytes after validation.
Admission through Sim::new caught an early fixture mistake where a reused
id masked both read failures. The adjusted id now reaches each branch.

The first integrated attempt reached 185/186 unit cases, then failed in
paged::registration_tests::seeded_missing_paged_validation_is_refused
with `assertion failed: std::panic::catch_unwind(check::<1, true>).is_err()`.
The registration's validator is replaceable. The adapter now dispatches
that hook after content checks. Standalone K additionally checks ordinary
paged declarations while pages is pending. The scratch adapter leaves
the pages provider responsible for the behavior of its callback.

## Layouts, rows and engine

The K layout checker iterates over concatenated wire shapes and indexes
named subtrees in preorder. It compares all bytes after matching the
effective id. A shared map or entry takes its identity from the bytes,
except under the original debug fault. Splitting the comparison loop
from indexing cleared a Lean cutpoint failure. The projected GDReader
is copied verbatim from the vendored data types file because the base
join already declares GDSip. The shape and codec files are unchanged
from game/data. The save-header parser still limits depth to 64.

The row reader replaces the singleton store with scratch bytes plus
an iterative walk of the declaration nodes. K checks exact consumption, handles fixed and growing
sequences separately, validates strings, and normalizes NaNs on output.
The store header adds 12 to diagnostic offsets. A truncated row case
initially failed the oracle encoder with “table row count exceeds
remaining input bytes”. The K reader and the encoder now both cover that
separate store refusal. The initial model omitted the store's physical allocation budget.
The audit section below covers its replacement. Typed custom Data
implementations remain Rust.

The engine owns key admission, present/live filtering and derived cache
effects in K. The provider still supplies fallback marks, entity resolution,
payloads and guards. Testing an unbound key requires separate presence
and list words. A stale list-id sentinel would lose one valid u64.

The first integration after the hook fix passed 186 unit tests but
content::ten_thousand_seeded_header_mutations_load_the_same_world_or_refuse
reported “header mutation 26 allocated 129 times, past the fixed bound
of 128”. The transport now reserves descriptors up front.

The first benchmark in oracle/bench-first.csv compares Sim::registered_name
against K plus binding and name projection on the same 128,000 lookups
per sample. Each side compares every name before timing and uses zero
lookup heap allocations by construction. K borrows 960 bytes of descriptor
words retained outside the measurement. The timing excludes schema
construction and the Rust metadata behind both paths. K lost all nine
pairs on this shared host. No performance parity claim.

## Delivery integration and tool fixtures

After merging a4758abd, delivery supplies the same GDReader, codec and
shape implementations. Removed this group's copies. The native import
trial cannot replace this join because the group passes records and
uses nested GcDescription on both targets. The replay alone joins
game/data wire, slots, fixed and view plus the matching GDSeq projection.
It compares the three Gauge evolutions, first-difference names and
values, and metadata for both resource sizes in all three modes with
and without field notes. That first pass left the authoring digest in Rust. The new digest replay below closes this gap for the two declarations.

Transport reservation fixed the 128-allocation failure. The following
run passed all 21 content tests. The suite reported 558 passed, one
failed and 17 ignored because “Bun 1.3.14 is older than the pinned Bun
1.4.5”. The already installed pinned Bun passed every_test_file_is_registered
in isolation. The runner now selects it from the workspace packageManager.

## Runtime checks and remaining gaps

The first complete pass through the adapter reached 887 core and 16
Drift tests with 19 ignored by core. No test filter or changed assertion
was needed. The later formatter replaces the Display match arms for
eight error forms and retains the content provider for InitialContent.
It borrows the base decimal, hex and UTF-8 helpers. All names and reasons
are validated. The error destination stays unpublished on a short write.
Wire vectors include a non-ASCII declaration name, id 15 padded to 16
hex digits, u64::MAX and decimal capability indices.

The additional native Camp check collects 700 Pack rows and 350 Fighter
rows in each of seven states. It compares prefixes around 64 and 512,
including the entire column, through the Rust reader and the generated
native binding. The overlapping 119 runs visit 33,033 rows and compare
1,581,318 bytes. This samples real owned strings, growing vectors and
shared table payloads across setup, step, save/load, restore, open and
resimulation. The simulator still supplies the states. No K checkpoint,
allocator, pointer identity, capture charge or rollback claim follows.

The differential harness generates K inputs from the Rust wire values.
It uses a fixed 0x5a17 seed for damaged Fighter bytes. Stored zero-width
values and untyped repetition have different policies. Both zero-width
shape vectors skip in constant work and refuse render and difference.
The declaration vectors inspect field notes, modes, fallback names,
capacities and paths. Paged differences in a live history and the upstream ignored
warning still need their owners.
The description vector compares argument and event shape handles via
truncated hashes, a weak comparison. The unmodified integrated case
also compares the actual typed shapes in Rust. The derive name case
passes the Plant and Gesture encodings through K. Rustc still checks
the lexical names beside the macro expansion.

The mutation driver clones only the affected call paths, renames
each clone and checks the named witness. In a probe, changing one
depth update gave `mutants_36.lsrk: 1/12 passed`. Restoring a saved
depth on entering the variant masked the change. Replacing the variant
tag with zero also gave 1/12 because Named already had that tag.
The retained seeds change Named to one and Tuple to zero. A compile
failure, trap, missing test or disagreement between arms fails this gate.

## Costs and dependencies

The Update 4 [samples](oracle/bench-update4.csv) have median times of
1,819,152 ns for Rust and 5,907,039 ns for K per 128,000 lookups.
The median paired K/Rust ratio was 3.25. This is a shared-host measurement. Each checksum was 688,000.
The 960 bytes are 30 descriptors of four u64 words. This is a working
storage baseline, excluding the host vectors, names, binary size and
schema construction. Each lookup scans linearly. Insertion ordering
and duplicate detection in admission can take quadratic work, and
each maker answer repeats resolution. The reference-counted root
governs a single set of borrowed tables. The adapter still owns Rust
allocation and the live schema's lifetime.

No new external Rust dependency is used. The production library
consumes the lead's data text and digest files and delivery's reader,
codec and shape files. Test-only wire, fixed, slots, escape and view
now come directly from game/data with the GDSeq type and base helpers.
The parent links, shape index, capacity side table, descriptor ordering,
registration pool and generation checks are local K work. No Rust
source generator is required by the production build. Native record
imports in dc92ac9b still exclude booleans, nested record fields and
record-valued calls. The full join uses the lead's frozen types once.

## Earlier verification

The standalone library has 494 Lean-approved sites and 369 residual
sites on each target. The combined core build joined 31 sources and
reported 879 approved and 663 residual per target. The Rust fixture
harvest passed 18 tests with one upstream ignore. All 142 Rust vectors
and seven private probes passed on optimized native, ASan/UBSan, Pilot
and Wasm. Core passed 887 tests with 19 upstream ignores. Drift passed
16 with none ignored. The overlay leaves the original SHARED_IDS
constant unused because the K layout comparison computes the same ids.

The first repository check passed but npm's automatic update notifier
made an unintended GET for npm's version metadata. No installation was
performed. Use npm_config_offline=true and npm_config_update_notifier=false
for the repository check in this environment.

The earlier mutation run refused 120 of 120 substitutions. Every named
test returned false in all three engines. No failed build counted.

## Rerun on 378c10b8 and rustc 1.100.1

The shared production join now uses base/data.join once. Both standalone
targets passed release and Lean verification, 552 approved and 390
residual out of 942 each. The join has 249 names and the replay 487.
No duplicate declaration, unknown call, f32 literal arithmetic or
Slice[i64] was found in the group. The largest primitive local arrays
in either joined file total 16,384 bytes in base's gc_lz_compress.
This is a per-function check, not an upper bound on the call stack.
The Camp replay checks a variable eq_at needle against a bounded
96-byte destination. Its changed tick and row selection tests detect
false equality. The independent Wasm runs used the full replay entries.
Imported scalar-only record declarations still cannot carry the
nested records and record-valued calls in this group.

Registration now computes append and hook slots, saved ordinals,
settings and list kind ranges in K. Open factories still need a game
specialization. For marks the adapter drives a twelve-word K activity
state and supplies effective mark streams. K counts removed rows, takes
the first eight live identities, orders resources after columns and
emits the pending page range on a transition or drain. Comparing a u32
request to the stored u64 initially gave LSR0105. The tag is now widened
at the state boundary. The adapter passes the real type and capability
names to K to produce the complete refusal text. Mutable typed guards,
page borrows, subtree traversal and resource caches remain with Rust.

The new authoring replay compares twelve complete encodings and digests
using the content group's encoder and hash. These span the two string
limits, three resource modes and both intact and dropped metadata.
The nested cases exercise the changed field paths on canonical values.
The retained and paged world comparisons still run in Rust. Forcing
the ignored test in the unmodified suite reproduced the failure at
declarations.rs:348. Actual file was core/src/warn.rs and the expected
file was core/tests/declarations.rs. A two-read probe with the resource
observation from Reads returned false on all arms when asked to
distinguish the two source locations.

The Camp trace has nine transitions including load, restore, checkpoint
open and replay on both branches. A mutable query binding fixed E0596
in the observer. Each transition checks all 700 Pack values plus the
Table through the native ABI. The three-arm and Wasm trace checks the
clock, lifetime relation, confirmation, resource and four boundary
rows per transition. The fixed eight-tick log suffices for these cases.
The Rust fixture compares full world hashes. This gives no general K
save-format, allocator or hash-cache guarantee.

The alternate data entry first passed five of six unmodified data
tests. Asking for Vec<()>::shape() hit the debug assertion that growing
items must encode at least one byte. As in the original oracle, pass
the uncapped Seq shape with a zero-width item so the K reader can
decide the count error. All six tests then passed with six accepted and
eight refused structural reads. The derive-name test passed with two
accepted reads. The adapter still calls the type's decoder for hydration.
Those seven tests also appear in the ordinary core total.

The fresh Rust harvest ran 19 cases with one upstream ignore. The 159
Rust vectors and 19 private tests passed on optimized native, sanitizer,
Pilot and Wasm. The first run had 176. Adding the two registry witnesses
reran verification, harvest and both replay targets. The library source,
native archive and Rust answers were byte-identical between runs, so
the same integrated binaries served both. Core passed 887 cases with
19 ignored, Drift 16 with none ignored. Offline npm run check passed
22 caps tests and checked 1,538 LLP references with zero errors.

The shared ../check.sh build on integration base 57ddbe47c stopped at
tree/batch.lsrk:114:4 (joined.lsrk:11624) with LSR0105, expected u64
and found GcPoseCount. The lead has documented the two consuming
sites in Tree. The earlier smaller joined result above is historical.

## Earlier mutation audit on 378c10b8

The main gate rejected 134 substitutions, including both new registry
witnesses, and the Camp gate rejected six. Each named witness returned
false on all three native arms. This gate rejects compilation failures,
traps, missing tests and disagreement.

The original independent kmutate sample had 40 changes
per file. Builder, diagnostics, engine and registry refused all 40.
Layouts refused 37, rows 39. There were no timeouts. The command tests
the transitive callers of each file in the mutated copy. Its refusal
count is the tool's command-exit metric. The four equivalent cases
are explained in [mutation-survivors.tsv](mutation-survivors.tsv).
Three reject a truncated layout at an earlier bound. One skips a
redundant length error check before another rejects the same reader.

The first sample found missed list limits, hook counts, term lengths,
truncated and nested layouts, workspace limits, a missing capacity
and duplicate ordering and descriptor errors. New private tests cover
these cases. The later registry sample exposed two more survivors.
An ascending triple with one id now tests the tie on the first name.
A malformed descriptor and zero rate together test policy precedence.
Both exact changes also returned false on the three-arm gate.

## Audit rerun on 2f0700f0

The [response](AUDIT-RESPONSE.md) maps the seven findings to the new
checks. The first version of the counterexample probe (95877b2fd)
ran against the original reader. Its four differences were reproducible.

| Input | Rust | Original K |
|---|---|---|
| 65 pairs of empty bounded strings | Invalid budget at 12 | 520 bytes accepted |
| 16,448 arrays of 1,024 bytes | Invalid budget at 12 | 16,842,752 bytes accepted |
| Deep64 record | 65 bytes | reason 7 at 80 |
| Opt65 | 66 bytes | reason 7 at 64 |

### Allocation and traversal

Registration synthesizes a dense run with one header. With p nonempty
pages the generation table costs 336p bytes, including slots and masks.
The generation input itself covers the ratio. An empty alive page is
cheaper. For the column, the cap before the 16 MiB ceiling is 64 times
the sum of remaining input bytes, eight run bytes and four bytes for
each of the first 64(p−1)+1 backed indices. The charge per page is
16 slot bytes plus the aligned payload offset plus the physical size
of 64 rows. A single page receives ratio grace. The absolute ceiling
still applies. Never derive these charges from the wire length.
The implementation checks operands against the ceiling before doing
64-bit arithmetic. The reference hosts use 64-bit slots and the Wasm
tests reproduce that reference.

Type nodes now store parent links and pending counts. The same eight
u64 words are sufficient at any representable depth. The capacity side
table uses one u32 per node. The traversal needs the input-sized output
scratch and no separate per-call stack array. Each edge walked upward
leads to a parent with a smaller node index. A mutation that broke
the termination condition exposed a loop. The walk is now bounded by
the number of nodes. Two more changes that let decoding continue past
a bad tag survived the first rerun. The new two-row tests require the
first error at byte 12 and zero published bytes. The last row sample
had only the unreachable fallback left.

### Checks that found defects during the repair

* Loading the current Data view first reported unknown GD_ESCAPE,
  base_scalar, base_format_width and base_shortest. The replay now
  imports escape and the required definitions from the published base
  snapshot (006 on this run). There is no private Data directory.
* A successful default core run ended in “No K return for
  gc_engine_derived_capability_invalidate”. The additional public probe
  now exercises checkpoint cost, restore and load through the overlay.
* A run started before the two-row test was added stopped in mutate.py
  on the missing test_gc_schema_stop_bad_row. Regenerating the replay
  and running all 144 main substitutions together passed.
* Concurrent Rust test progress could interrupt a caller name in a
  combined log. The runner now reads progress and K return markers
  from separate streams. An early control tried game/drift and failed
  with FileNotFoundError. The dependent lives in game/fixtures/drift.
  Its schema resolution bypass was then detected on the same binary.
* Forcing the ignored warning test still failed at declarations.rs:348.
  It returned core/src/warn.rs instead of core/tests/declarations.rs.
  The recorder still lacks this authored location.

The six fuzz counters are native comparisons with reproducible inputs.
Successful row bytes use the canonical NaN class, with signed zero and
every other bit preserved. The seeded substitutions are independent
of the 240 kmutate samples. The latter rejected 236 changes with zero
timeouts. The [four remaining cases](mutation-survivors.tsv) include
three equivalent layout truncations and one unreachable return.
Both combined builds now pass on f871cbfb9, with 6,255 of 11,350
sites approved by Lean and 5,095 residual for each target.

The exported checkout finished the full check with KPORT and the lane
root unset. Its runner, K and oracle inputs matched this checkout.
The fresh [evidence](evidence.json) passed a separate comparison with
the five artifact hashes, Lean results, generated inputs and Cargo logs.
The two standalone targets each approved 586 of 995 sites. All 183
main tests and one Camp replay passed on the three native arms and
on Wasm. All six million generated comparisons agreed. Core passed
887 with 19 ignored and Drift passed 16. The call checks detected
early returns in all 18 distinct bindings. This includes the public
probe for hooks beyond the default suites. The two typed test binaries
recorded eight accepts and eight refusals on K and zero K calls when
routed to the Rust answer. The separate Opt65 probe recorded one
successful K call.

## Registered codecs and evidence on 9d7587d8

The independent review of d3a131274 exposed the difference between
a wire layout and an executable reader. The previous registration
adapter decoded the layout and published its bytes. It skipped the
typed callbacks that the interface and coverage notes assigned to
Rust. Before changing it I ran the new limits program against the
old integrated library with the original Rust body selected and then
with the adapter selected. The six mismatches were as follows.

| Input | Stock Rust | Previous adapter |
|---|---|---|
| PagedMap keys 2, 1 | Invalid at 24 | published 20 bytes |
| PagedMap keys 5, 5 | Invalid at 24 | published 20 bytes |
| Limit 1001 | Invalid at 12 | published 1001 |
| Limit 7 | published 6 | published 7 |
| Limits 7, 1001 | Invalid at 16 | published both |
| Limits 1001, 7 with trailing 6 | Invalid at 12 | trailing bytes at 20 |

The last case rules out validating the whole byte stream structurally
before passing it to a typed reader. Such validation can reorder the
public errors. A scratch store now decodes the original bytes with
the registered callback. The callback also sees the original NaN bits.
The generated prefix participates in allocator and column decoding.
The store owns canonical re-encoding. Only a complete read appends its
payload to the destination. The initial test byte still precedes every
successful result and is the entire destination for each error.

The K planner reads a u64 byte count, so it avoids passing the
registered payload as a u32-length ABI slice. It saturates availability
at the maximum u32. Both the count and the number of input bytes that
could change the allocation decision fit within that bound. The
private tests use a length of 2^32 without allocating those bytes.
The separate structural data entry still uses the u32 slice ABI.
I did not allocate a 4 GiB payload in the integration test.

The expanded registration generator includes derived reads from
resources and missing dependencies. The exact LRD descriptors and
the switch from resource to look are independently exercised in the
private replay. The seeded comparison of actual registered runs used
the same generated input in both binaries. Of one million cases,
593,787 succeeded and 406,213 were refused. Each output log had
92,121,489 bytes and the same SHA-256 digest. The runner compares
the individual records so the first difference names the input.

### Result controls

A direct observation of each post-call result is stronger than a
return marker. The scratch binding changes a result after the native
status check. The observation executable prints the value a Rust
caller actually received. Both library builds have the same private
observation functions. The first bare rustc build omitted debug
assertions and reported E0599 for Marks::activity, which is available
only in debug builds. The oracle now enables the same configuration
as the integrated dev profile.

The first page control failed with “Unused K answer for
gc_engine_marks_changed_pages”. The first marked index opens a
pending page so its ordinary code was already zero. Injecting an
early page ending at seven changed the observed ranges from one
range 0..1 to 0..7 followed by 0..1. The control checks the actual
iterator output. It does not accept a missing line or a crash.

For read_rows the unaltered candidate and throwaway-writer control
returned the same four bytes. Altering the K answer produced Invalid
at 37 only in the candidate. The check rejects an unchanged answer
even with a successful return marker. In the alternate data entry
a separate post-call fault reached the Opt65 caller as End at 37.

### Compiler review

The production and replay joins contain 259 and 527 distinct names.
Both standalone targets have 593 approved sites of 1,002 and 409
residual. The residual counts grouped by function, site kind and
reason are unchanged from 2f0700f0. No residual belongs to the new
planner. The largest primitive local arrays total 16,384 bytes in
gc_lz_compress. The one variable eq_at needle in the Camp helper
remains bounded by 96 bytes. The new 12-byte prefix check uses a
literal. No private base files are listed for this directory.

The separate kmutate run tried 40 changes per implementation file
with each file's transitive replay. The first row sample had four
survivors including two changes that continued past failed string
and enum decodes. Both are now refused on two-row inputs. The
final [sample](oracle/kmutate.tsv) refused all 40 in each of registry,
diagnostics, builder and engine, 37 in layouts and 38 in rows.
None timed out. The five equivalent changes are explained in
[the ledger](mutation-survivors.tsv). It also explains the prior
unreachable return and the auditor's A11 wrapping subtraction.

The combined core join also verified and built on 49a000de2 with
6,554 of 11,867 sites approved and 5,313 residual on each target.
The refreshed bench used the release profile with Cargo LTO disabled
for the external rustc link. Timing on this shared host varied between
rounds. The samples do not establish a compiler performance trend.

### Clean checkout and factory checks

The first whole run stopped at the source inventory checks in
hier::reads. The two failures were
`every_free_function_of_the_crate_that_takes_a_world_takes_a_key`
and `seeded_a_free_function_that_reads_a_world_with_no_key_is_refused`.
The actual function list ended with the two extra entries
`("schema_marks", true), ("schema_observe", false)`. The observer
now adds its helpers only for the comparison example. Its finally
block restores lib.rs byte for byte and removes the example before
Cargo builds the unmodified tests. The focused run passed nine
with one ignored. No tests or API expectations were edited.

I stopped the next run after the six generated comparisons to
include an additional caller-side probe. A counting kind factory
gave the following answers for a saved column.

| Input | Stock | First repair | With lazy store construction |
|---|---:|---:|---:|
| Zero rows and no bytes | 1 | 2 | 1 |
| Zero rows and a trailing byte | 1 | 2 | 1 |
| One row without its bytes | 2 | 2 | 2 |

The saved-column lookup asks for a kind to obtain its shape. The
first repair also created a kind for the planner on an empty run.
The adapter now creates the scratch store only when n is nonzero.
It reads payload and offset from that store before passing them to
K. The stock and integrated probes matched including all errors.

The shared build on a subsequent integration revision, 74a884c05,
failed before compilation in core/oracle/join.py at line 80.

```
ValueError: duplicate gc_twin_present in world/dense/ordinary.lsrk and world/dense/readers.lsrk
```

The two declarations are at lines 59 and 21. Neither file belongs
to schema. The issue is recorded in [the lead notes](NOTES.md).

### Final check on Update 4

I exported the committed schema runner and its core, data and base
inputs from 6f4acb50a. With the lane variables KPORT and LANE_ROOT
unset, the checkout used pin values, tools, trees and output directories
from the environment. The full check passed. [The receipt](evidence.json)
records 159 vectors, 27 private cases and a separate Camp replay on
all three native arms and Wasm. All 151 main and six Camp substitutions
were refused. All seven million generated comparisons matched.

The core tests passed 887 cases with 19 ignored. Drift passed 16.
The two public API checks passed in the full run. I compared the
integrated core tests with the original directory and found no changes.
The separate forced warning still reported core/src/warn.rs. The
alternate typed entry passed six data cases and one derive_names
case with eight accepted and eight refused calls in total. The
Rust-only control passed those same seven cases with zero K calls.

I checked all five recorded hashes against the fresh files, compared
the rerendered replay and sources, and checked the total and return
pairs against the saved logs. All 18 alterations changed the caller's
output. Both million-line saved-run logs have SHA-256
`cc70301895d49f5c9c6cf90f737e4481a4cbba5eded2d9ae0fab089bf7c87091`.
The core ledger accepted 166 unique paths. The six group rows are
unique across the port. The Python scripts parsed with 3.9 grammar
on a Linux host running 3.12. I did not run macOS.

## Capacity and store checks on 91ed8193

The review of 513a16a27 found a boundary the replay missed. I applied
N2 to the old replay before adding cases. The mutant passed 186/186
under O3, sanitizers and Pilot. The [new Rust test](oracle/values.rs)
uses the empty string, the maximum Unicode scalar, a sequence of
zero-width units and one of bytes. The eleven new vectors add
under-limit, exact and excessive lengths where possible. The original
K passed 199/199 and the same N2 substitution passed 195/199. The
four false results were rows 140, 143, 147 and 148 on each arm.

The suspected equivalent N3 substitution drops the extra call to
gd_schema_node when the node table is exactly full. That call reads
the next shape tag before checking workspace. For Option of u8 with
one slot the original returns code 8 at 1 with position 2. A missing
child returns end at 1. The mutant falls through at position 1 with
code 8 and offset 0. This distinguishes both the allocation error
and the malformed input. N6 changes a large saturation value after
which neither comparison can change. The new private test covers
lengths just below, at and above u32::MAX with a small count and a
count already refused by the generation limit.

A second possible blind spot is the Camp sample comparison. A loop
now checks all bytes up to the encoded length. Same-length negatives
flip the first and last byte separately. Mutations omit the comparison
and change one label byte without changing row length.

### Toolchain and joined builds

The explicit pins now take priority over a moving shared pin file.
The Rust-free release build passed with a deliberately stale compiler
file. The whole run checks the executable hashes again at publication.
A scratch test simulated successful lld, a failing link followed by a
successful SDK link, and two failed links. It confirmed the retry
resolves the selected linker and propagates a second failure. This
Linux run cannot validate the macOS SDK itself.

Lean approved 595 of 1,002 sites on each target, leaving 407. The
two newly approved arithmetic sites in gc_schema_run_budget compute
the page count and ratio budget. In gc_lz_emit the same arithmetic
site changed reason from LEAN_NONLINEAR_OR_WRAP to LEAN_CERT_MISSING.
No additional site became residual. The full joined core build at
513a16a27 passed on both targets with 6,727 of 12,230 sites approved,
5,503 residual and an 801,003-byte Wasm binary. This includes the
World rename from 06c95271d.

The [paired lookup samples](oracle/bench.csv) have median times of
6,760,037 ns for Rust and 8,959,509 ns for K per 128,000 lookups.
The median of the nine paired K/Rust ratios was 1.49. Every checksum
was 688,000. The lookup loops had zero heap scratch and used the
same 960 bytes of K descriptors. Shared-host variation was substantial.

### Independent checks and integrated decisions

I ran kmutate once per source file on Update 5. All six unchanged
copies passed. The [240 rows](oracle/kmutate.tsv) have the same sites
and results as the earlier default sample. Only elapsed seconds
differ. The engine, builder, registry and diagnostics runs rejected
40 each, layouts 37 and rows 38. Nothing timed out. The five
survivors match [the written equivalence arguments](mutation-survivors.tsv).
I also ran a focused batch of the nine new review substitutions.
All returned false across the three native arms, including the N3
short-workspace result. A separate batch refused all eight Camp edits.

I exercised the real public registry path with a deliberately
undercharged K plan. The table shows each return before the Rust
store runs. The last column stayed identical with both plans.

| Rows | Input bytes | Normal K | K given zero multirow payload | Final result |
|---:|---:|---|---|---|
| 64 | 512 | 12 header bytes | 12 header bytes | Ok(512) |
| 65 | 520 | budget error at 12 | 12 header bytes | budget error at 12 |
| 16,448 | 16,842,752 | budget error at 12 | 12 header bytes | budget error at 12 |
| 1 | 65 | 12 header bytes | 12 header bytes | Ok(65) |

An integrated refusal on its own cannot show which layer caught it.
The new check requires both the ordinary K results and the two
masked differences. All one million generated saved runs in the
normal path matched the stock program, including destination bytes.
Both logs had 92,121,489 bytes and digest
`cc70301895d49f5c9c6cf90f737e4481a4cbba5eded2d9ae0fab089bf7c87091`.

The live supplied_ids adapter passes all initializer tags and IDs
in declaration order. It retains the temporary descriptors for the
lifetime of the iterator and advances the cursor after each index
K returns. The test game selects Next and Source across Calculated.
The result fault changes those two IDs to an empty sequence. This
selection previously ran only in the private tests. Open game types
and actual initializer execution are still Rust responsibilities.

### Clean checkout results

The whole check ran from a source export of 018eb99c2 with KPORT
and LANE_ROOT unset. The export included the shared core, data and
base snapshot trees. I compared the runner and K sources with the
final tree, rerendered the replay, checked the five artifact hashes
and both binary hashes, and verified the test totals against the logs.
The [evidence](evidence.json) records 170 Rust vectors, 29 private
tests and a separate Camp replay. All passed on the three native
modes and Wasm. All 160 main edits and eight Camp edits failed the
mutated tests as expected. All seven million generated comparisons
agreed. The stock harvest passed 20 tests with one ignored.

The original core tests passed 887 cases with 19 ignored and Drift
passed 16. The unmodified content initializer test for eightfold
sizes called gc_registration_supplied_ids. Skips and altered returns
were detected across all 19 bindings. The alternate data and
derive_names runs passed six cases and one case respectively, with
eight accepted and eight refused calls. Their Rust-only controls
passed with zero calls. The forced warning failed at declarations.rs
line 348 with left "core/src/warn.rs" and right "core/tests/declarations.rs".
The ordinary run retains its upstream ignore. The ledger passed for
166 paths, with each of the six assigned paths counted exactly once.

## Private reader and registered resources on 3214567e

I reproduced the integration failure on 549c1a092f using the committed
vectors. Four diagnostics referred to a cursor added upstream after
Delivery took its reader snapshot. The fixture inputs now come from
62b8929371. Without the live Game Data directory the audited prelude
passed all 199 native tests after the fixture change. In the new lead
prelude base_digits already exists. My first attempt omitted base_upper
and base_shortest along with it. The compiler reported LSR0102 for
base_shortest and LSR0105 for -4. The revised extraction keeps both
decimal helpers independently of base_digits. The new prelude then
also passed 199/199.

Removing Content from the next export exposed a direct include of
its Rust description projection. The private snapshot now contains
that unchanged helper too. In scratch I appended one byte at a time
to each of the eight pinned files. All eight edits were rejected by
the checksum check before replay. The final export includes the schema
group, shared lead files, Delivery and published Base 007. It omits
both live lanes. The provider files are test inputs, excluded from
the schema implementation count.

### Resource binding and type checks

A registered resource's ordinal determines the original list and its
local entry. The slot API looks only at complete four-word descriptors
from the admitted roster. It resets the local index at both kinds of
list and uses the full declared u64 ID for kind. The adapter recovers
the static callback at those coordinates. A successful registration
has already excluded duplicate IDs. Calling this selector once per
resource can scan the roster quadratically during construction. No
new index or pool is retained by the Rust schema.

A closed byte resource can use the same arena pair as its owner. The
private tests retain a stale handle across release and slot reuse.
The single-call ABI stages a fresh value, tests its type and copies
the complete in-memory value only on success. Generation zero and a
live zero-length payload are distinguishable. This form does not
assume that Data serialization is the in-memory representation.
The generated Rust oracle uses two different AnyResource types and
the original downcast to check identity. A short limit and the exact
destination size are additional pool and transport checks. The K
reader is a specialization. The live game-defined decoder still
receives its original Reader and may return an arbitrary resource.

The first sample of 40 changes identified one missing assertion on
the return fields for an invalid list. A second change only altered
the initial local ordinal, which cannot reach a read before a list
resets it. After adding all return fields to the assertion I ran all
62 candidates in resource.lsrk. The latter was the only survivor.
The previous six production samples are unchanged from compiler
91ed8193ec878057442a32463ff2c33e4a7b57be. The new run used compiler
3214567e49a7c269f30b969994aa3e2fde1541a2. Combined, 296 of 302
changes were refused with no timeouts. Separate targeted controls
in the main check still exercise the audit witnesses.

### Measured build and lookup cost

The Rust-free schema build and full check used the environment's
compiler 3214567e. Both native64 and wasm32 report 646 approved and
468 residual sites. A separate sibling import of payload passed all
three resource tests on the native backends and built for Wasm. The
combined core build at e8e8008207 plus this group's work approved
7,226 of 12,998 sites on both targets. The 575,509-byte Wasm library
exposed all 872 public functions.

The [nine alternating samples](oracle/bench.csv) checked the same
schema source as the full run. Each 128,000-lookup sample had checksum
688,000. Median elapsed time was 4,932,014 ns in Rust and 8,572,549 ns
in K. The median of paired K/Rust ratios was 1.61, with substantial
shared-machine variation. The descriptor loan used 960 bytes. Neither
lookup loop allocates heap scratch. The measurement excludes schema
construction, host metadata and the resource probe.

The original paged registration validator test returned through
gc_schema_resource_slot. In the observation program a changed kind
caused a binding mismatch during schema creation. Flipping the closed
reader result changed success to failure for [0, 255, 31, 1]. The
closed reader runs in the separate effect probe. The public game
test exercises the registration selector.

The named function parameter repro now passes 1/1 with a concrete
target. The unspecialized call reports LSR0105. The record field
holding a callback still fails to parse. The World loan repro still
reports LSR1002 and the projected edit form is rejected. Two distinct
read sites still produce identical observations in the K recorder
repro. Forcing declarations::warnings::outside_warning_names_the_authored_read
failed at line 348 with core/src/warn.rs instead of
core/tests/declarations.rs. The default upstream ignore is unchanged.

### Clean checkout of 0fc31172cc

The three native modes and standalone Wasm passed 202/202. These
comprised 170 committed Rust vectors and 32 private cases. All nine
seeded million-input comparisons matched. The payload comparison
accepted 264,828 inputs and refused 735,172. The ordinal selector
found 604,503 entries and returned missing for 395,497. The public
saved-run comparison matched 593,787 successes and 406,213 errors.

The scratch overlay passed 887 unmodified core tests with 19 ignored
and 16 Drift tests. The K calls produced 21 distinct caller-visible
result changes under fault injection. The bypass controls detected
all 21 skipped entries, including the separately exercised payload
specialization. The masked budget and discarded answer controls also
passed. Each assigned Rust file has exactly one coverage row.

The stock harvest passed 20 tests with one ignored. All 160 targeted
mutations and eight Camp substitutions failed their intended tests.
The separate Camp replay passed on the three native arms and Wasm.
The comparison covered 119 runs across seven snapshots, with 33,033
overlapping rows and 1,581,318 bytes. The nine transitions checked
6,300 Pack values and nine resources. The alternate data and
derive_names tests passed six and one cases respectively. The normal
path showed eight accepted and eight refused calls. Both fallback
controls recorded zero calls.

I compared the runner and fixture bytes in the export to this tree,
rerendered the library and replay, and verified all five artifact
hashes, both tool hashes, the shared module hash and the counts in
[evidence.json](evidence.json). The group ledger accepted 166 paths.
The repository gate passed 22 size checks, issue formatting and
2,288 references across 337 LLP documents. The run was Linux x86-64.
The scripts also parse as Python 3.9. This rerun did not use macOS.

## Registration, rebuilds and scalar arguments on Update 7

The lead published registration, rebuild and argument codec providers.
The runtime source revision selected by the environment is still
3214567e49a7c269f30b969994aa3e2fde1541a2. The K and Lean binaries are
recorded in the check receipt. The two new K files are in the group
join. The lead supplies the shared implementation once in aggregate
builds. Standalone builds use the same internal projection and the
lead's diagnostic extraction from the Game Data wire source. The
private wire fixture verifies the extracted functions against its
pinned copy and excludes them from its own join. Actual imports in
a separate scratch build use the lead's shape.py and wire_provider.py
to generate the provider siblings. Each direct test runs one file,
checks the test status and the number of cases, and builds for Wasm.
The Update 7 runner reports complete entries for these two modules.

### src/registry.rs

The four closed projections select Scene, Field, Ordinary and Example.
The compiler's original module path supplies the hash input including
the package prefix. The stock program observes each original
Game::registration and G::Args::shape. The other build receives the
static lists and the name. Its catalog puts the game first where
present. K binds the core-first prefix in an arena and matches the
list IDs and member counts before the host reads any column, resource
or look. It emits the argument shape through the shared encoder. The
two builds compare shapes, rates and list and member identities,
including READS. A skipped bind and a changed tick rate both change
the comparison. This is a separate four-game check. The original
Calls fields are defined in sim.rs. The registration API in
registry.rs accepts open game declarations.

The integrated simulation now routes the three core derived columns
through the closed rebuild body inside the existing change guard.
Clearing still happens before a rebuild. The Tree adapter borrows
link facts and the frames made by the original walk. K owns the
membership, pose and matrix masks and output arenas. Rust retains
the typed inputs and writes the returned entities and selected frames
to Store. Changing the first rebuild count to zero changed the number
of children inheriting the root's translation from one to zero.
READS admission still runs before the simulation starts, including
the no-reads rejection. A missing callback preserves a saved column.
An actual empty callback clears a derived column. The cache projection
does not encompass arbitrary scratch, mutation and panic effects.

A million generated catalog cases exercise either list order, wide
count corruption, unknown game tags, empty and randomly composed
qualified-name bytes, and exact or short outputs. A separate million
source passes check all six bodies against an independent Rust row
filter, including refusal without output publication. The 40 sampled
changes in closed.lsrk gave 39 refusals. The remaining duplicate-index
guard is redundant for this game family. A checked list with five
columns cannot also pass a check for zero or one. The equivalence
argument is recorded in mutation-survivors.tsv.

### tests/data.rs

The scratch game uses the registered Args type for tag selection.
Six scalar types enter the K wire reader and writer. The adapter
converts the decoded word to the requested Rust type and allocates
the erased Rc. A custom type with identical wire shape still calls
its own decoder. Camp has unit Args. Its typed row persistence, owned
and shared allocations, load, rollback and world hash still need
the live Sim and its Store. No scalar codec is used as an aggregate
evolution plan.

The alternate entry for the original tests also intercepts scalar
encode and decode. Its T bound includes 'static for TypeId selection,
as for Game::Args. This is a test adapter, not a generic replacement
for the entire game/data crate. An independent structural run keeps
the previous 14 data decode calls. The scalar entry catches all four
individual early returns and altered results at the unmodified
floating-point test. The differential uses a million inputs per tag
against an evolving Rust Reader followed by finish. Each input checks
a separate encoding with varied capacity. Diagnostics match in full,
including the code, offset, reason and complete message. The floating
comparison admits any NaN in the expected class and otherwise checks
the entire word. Canonical output bytes include both signs of zero.
The scalar mutation pass refused all 26 changes.

The original six K implementation samples remain on 91ed8193.
The 62 resource cases from 3214567e are unchanged. Only closed.lsrk
and scalar.lsrk were swept for this change. The join's dependency
finder now retains a named operation passed as a callback.

### Verification and costs

I checked clean exports of 2646e445dc and 5c47ae712f. Each export
excluded live Content and Game Data. Both checks used the pinned
wire input and the original Rust tests. I compared the core and
Drift test trees byte for byte with the pin after both runs.

| Build | Approved per target | Residual per target | Native replay | Wasm replay | Generated cases |
|---|---:|---:|---:|---:|---:|
| Registration and rebuild | 689 | 497 | 204/204 | 204/204 | 11 million |
| With scalar arguments | 726 | 498 | 206/206 | 206/206 | 17 million |

The native replays agreed on all three arms. Both exports reproduced
170 vectors from the harvest, with 20 Rust cases passing and one
ignored. Both passed 887 core cases with 19 ignored and all 16 Drift
cases. The core join with both changes built for native64 and wasm32
with 7,424 of 13,350 sites approved on each. Its Wasm exported all
885 public functions. The direct imports passed seven native tests
across three modules and each compiled for Wasm.

Forcing the ignored outside warning in the integrated core binary
failed again at core/tests/declarations.rs:348 with status 101.
The actual file was core/src/warn.rs. The test expects the caller
in core/tests/declarations.rs. This keeps the declarations row open.

The nine samples in [oracle/bench.csv](oracle/bench.csv) measure
128,000 Drift lookups per sample after construction. Their medians
were 16.970 ms in Rust and 18.386 ms in K, with a median paired
ratio of 1.082. The shared machine had high timing variance. Each
checksum was 688,000. The K table borrowed 960 bytes and both
lookup loops used zero heap scratch. This timing covers lookup
only. It gives no estimate for registration or a full rebuild.

The registry export checked both skipped calls and altered answers
for 22 bindings. Adding scalar decode and encode brought the count
to 24 including the separate closed payload probe. The simulation
controls changed decoded 17 to 16 and the encoded bytes [37, 0, 0, 0]
to an empty sequence. The catalog bind has its own control pair.
The lookup baseline and these targeted probes do not establish
a general implementation of arbitrary game callbacks.

Both checks refused 160 targeted substitutions and eight Camp
substitutions. Camp passed on the three native arms and Wasm with
6,300 Pack comparisons and nine resources. The native trace matched
1,581,318 bytes over 119 runs and seven snapshots. After reviewing
the new survivor at closed.lsrk line 36, I repeated the sample and
reproduced all 40 substitutions and outcomes. The two new samples
contain 65 refusals and one equivalent change, with no timeouts.

I regenerated the joined sources and replay, checked the five
artifact hashes, both tool hashes and the shared imports, and
reconciled [evidence.json](evidence.json) with the test logs.
The group ledger accepted all 166 paths. The offline repository
gate passed 22 size tests, issue formatting and 2,305 references
in 337 LLP documents. These results are from Linux x86-64.

## Audit follow-up on 03cc742837

The [audit response](AUDIT-RESPONSE.md) records the new P8 witness.
Skipping the first initializer originally passed 57 of 57 relevant
tests. On the full updated replay it passed 208 of 209. The only
failure was the new inclusive starting-index case. P3 and N6 each
passed 209/209 in separate three-arm runs. The payload read rejects
a stale root before writing regardless of the initial redundant
check. The generation table limits the count before the saturation
value could change the decision.

The original engine sample missed an independent malformed UTF-8
input for the two names of a denial. Replacing the disjunction
with a conjunction survived. A valid name paired with an invalid
capability and the converse now both fail the altered guard. The
test also checks a valid exact buffer and a short one. The registry
and engine samples refused 40/40 each. Only these two implementations
gained K witnesses. The [sample ledger](mutation-inputs.tsv) pairs
each of the retained results with the matching archived evidence
and the entire Exact3 source tree, including vendored sources.

### Cold resource digests

A resource is a single byte string for the purpose of the hash.
Reapplying gd_hash_bytes to each window produced a length prefix
for every piece. The split test caught that error. The final code
enters the full length with gd_word just once, then uses gd_hash_raw
for each window. Six u64 state words hold the unfinalized digest
and partial word. The scratch adapter passes at most 64 KiB on
each call, including an empty final input if needed. The count,
digest computation and pending bytes are all in K. The cache and
the typed encoder belong to Resources. A cache hit reuses the cell
and a paged callback still provides its own digest.

The stream test splits a 17-byte string at every position with
an empty intermediate update. A 2^32 prefix is checked separately
without allocating a four GiB value. A million Rust comparisons
include lengths 65,535 through 65,537. The integrated engine
probe reads a cold Source and then reads the same cache entry.
Changing the returned hash must change both observations.

### New comparisons and controls

The extra decoder population covers bool, u8, i16, u32, u64, f32,
f64, an optional two-byte array, a list of optional u16s and a
tagged enum. Every type receives thirteen fixed inputs and 140,000
generated ones. The comparison uses the full DecodeError on refusal
and re-encodes accepted values canonically. The scalar argument
comparison separately compares NaNs by class. A further two million
cases check saved ordinals and supplied initializer selection,
including derived columns, repeated identifiers and an exhausted
start index.

For each instrumented entry the harness first records stock Rust's
answer and requires the integrated answer to match. It then changes
the first K result and requires a particular caller-visible difference.
The second build includes the original Rust bodies. In each process
exactly one fallback is enabled. Its K result is still altered and
observed, but the original result reaches the caller. The difference
must vanish. The negative build is removed before compiling the
unmodified test suites. The custom saved-row differential continues
to exercise arbitrary registered decoders through a scratch Store.

### Cost and portability

The Rust-free schema build approved 743 sites with 498 residual
on each architecture. This gained 17 approvals, and the same 17
appeared in the aggregate build with 7,441 of 13,367 approved on
each target. The aggregate Wasm exported all 886 public functions.
The compiler was 3214567e. The [nine pairs](oracle/bench.csv) for
128,000 Drift lookups had median times of 1.856 ms in Rust and
6.426 ms in K, with a median paired ratio of 3.45. Every checksum
was 688,000. The lookup loop used no heap scratch. The K table
borrowed 960 descriptor bytes. The sample variance on the shared
host precludes a reliable comparison between successive runs.

I compared the eight pinned private inputs with all 36 files in
Base 007. None matched. The three Base files from the core join
matched the newest snapshot by content. In an isolated negative
test I gave the same snapshot a new number, then changed each
of these eleven source files one at a time. The new label alone
passed and every changed file was rejected.

The ignored declaration warning still fails when selected explicitly.
I ran the same case in a fresh locked build of the untouched Rust
workspace and in the integrated suite. Both exited 101. From the
panic location through the expected path the assertions match byte
for byte. The caller at core/tests/declarations.rs:348:9 observes
core/src/warn.rs where it expects core/tests/declarations.rs.
The named callback control passed, while the stored callback,
World loan and missing caller location reproducers still fail.

The completed Linux check from a clean source export of 586287aa16
passed 209/209 on the three native arms and Wasm, 887 core cases
with 19 ignored and 16 Drift cases. The alternate data entry passed
six data cases and one derive_names case. All 25 instrumented entries
detected missing calls, altered answers and stock fallbacks. The
21,400,130 inputs include the 130 fixed checks. Each of six million
scalar inputs has a paired encoding comparison. All 168 targeted
changes and eight Camp substitutions were refused. Camp passed on
both targets and compared 6,300 Pack values and nine resources.

I verified the two tool hashes, five artifact hashes and direct
imports, rebuilt the replay text and cross-checked the logs with
the receipt. The ledger accepted 166 paths. The repository checks
passed 22 size tests, issue formatting and 2,305 document references
across 337 LLP documents.

## Shared types on aa4e82d684

The six body IDs suffice to test construction, saved sections and
boundaries together. The original counter test supplies two factories
of one Rust type. Reversing them changes the first lookup. Sorting
the arena in place would make this depend on save order. Instead the
K session stores slot numbers in a six-entry name index. The load
uses a second arena since a trailing-byte error occurs after the
callback can have changed its slot. The original callback comparison
includes the exact failing slot, position, error offset and published
bytes after the refusal.

The live run planner consumes the installed Kind. A separate path feeds
registered shapes to Game Data with a planned bit for each variant and
capacity for each capped node. The fixed legacy vectors retain their
original capacity-only transport. A wire declaration needs a header
of 12 words and eight words per wire byte, even when the decoded tree
is much smaller. Depth 65 is accepted through the existing structural
K reader. The detached journal retains the offset and length of each
canonical row through installation. Its insertion scans earlier rows,
so large batches may be quadratic. Its live alternate entry installs
one span at a time. Arbitrary registered decoders still need typed
dispatch and retain their original ordering in the Store entry.

The engine adapter lends primary and fallback stamps separately.
The restore floor overrides stamp probes. A fallback whose marks are
old can still keep a removed row effectively present. K reports work
for the logical probes. Rust copies the available stamps into arrays
even for a sparse word, so the counters alone cannot predict runtime.
The typed World write guard and references returned by Pages require
the original backing and lifetime. The separate byte read takes a
K hold, resolves initialized rows and releases it before returning.

The declaration probe pins the prior directory and restores a separate
edited page. The comparison tracks container depth and sequence index
while consuming two registered event streams. An option contributes
no path element. A change of variant names the enum itself. A change
within a variant includes its tag. Labels come from the same declared
graph. The retained entry returns only a path, with MAX for no path.
A million generated pairs gave 367849 different paths, 167210 equal
values and 464941 failures of Rust's reader. The last two classes both
map to no path. The earlier differential continues to check the
formatted values and paths independently.

The aggregate provider identity gate failed before compilation because
Core's records and three test files lag Game Data. The production shapes,
values and diagnostics files match. The group uses the published Core
siblings unchanged. Only the lead can update the aggregate copies.

The separate Gauge replay imports records and shapes directly.
The current declaration retains the default stream alongside the
wire nodes. gds_shape_evolved accepts the reordered fields and
gds_shape_evolve supplies the default false flag. Widening the level
returns Reshaped. Removing limit returns UnknownField at tag 4. All
three comparisons passed natively and in the Wasm host.

Nine alternating rounds over the 128000 Drift name lookups gave
medians of 2010828 ns in Rust and 3127575 ns in K. The median of
the paired ratios was 1.550. Both use zero lookup scratch. K retains
960 descriptor bytes. These measurements cover the existing name
lookup benchmark only.

### Verification of the shared integrations

The clean exported schema check on 511b0b1ae0 passed 220 cases on
all three native arms and Wasm, 887 Core tests with 19 ignored and
16 Drift tests. The 28 integrated and closed entries each refused
an early return, an altered result and the stock answer substituted
after a successful call. The extra declaration probes, capability
session, game binding and alternate data entry use their own controls.
The ignored warning run separately failed the existing authored-site
assertion at declarations.rs line 348. The adapter reported warn.rs.
The prior unmodified stock control had the same failure.

The Wire and paired checks were added after the clean run started.
The final retained tests add a short key buffer, an invalid child
index, an unequal stream length and an asymmetric reader failure.
Both capture tests run the asymmetric case before presenting
two malformed values. Either malformed pair alone can keep a
mutant comparing failed readers for several minutes. The
short limits case selects a valid child so an unrelated invalid
index cannot mask either of the two length guard mutations. The full replay, retained imports
and 168 substitutions were run again. The final publication step
also reran the alternate Rust entries, Camp history and its eight
mutations, the three Gauge migrations and the million generated
pairs. The original and refreshed receipts agree except for the
new comparisons and replay source digest. The production library,
Rust overlays and suite inputs were unchanged by these additions.

Both targets reported 1639 approved and 1506 residual sites. The
lead's independent joined build on the Core copies emitted native
and Wasm artifacts and checked all 906 exports. Its provider gate
remains blocked as reported above.

Only the four new production modules were sampled in this round.
For makers, declared, windows and retained respectively, kmutate
refused 35, 35, 38 and 32 of 40. The 20 surviving edits have
individual explanations in mutation-survivors.tsv. Across all
13 modules the ledger contains 501 refusals and 27 survivors out
of 528. The earlier capture sweep was interrupted while processing
the nonterminating substitution and is excluded. On 9779ea98ad
the corresponding fault was refused in eight seconds. Both
mutations of the parallel array length guard were refused too.

The new sample rows identify the archived trees used to reconstruct
their inputs. The functions selected by the transitive test filter
match the final replay byte for byte after stripping surrounding
whitespace. The full final replay included 25 tests that exercise
retained.lsrk and its helpers. The independent paired run observed
367849 different values, 167210 equal values and 464941 malformed
pairs. Equality and malformed input both have no reported path.

## Registered types and authored reads on 9103dc16d5

### Registry

The old kind adapter accepted an already calculated layout for
a single saved run. The list adapter now gives K the Rust row
stride and raw alignment, class, clone policy and drop flag.
gc_column_kinds computes the numeric directory at the requested
width and preserves list order. A changed K count reduced the
first list from five columns to zero in the caller's observation.
The host refuses a layout inconsistent with the typed operations.
Construction of a typed Kind still invokes the factory. Neither
TypeId nor the corresponding drop and copy functions are present
in a GcColumnSpec.

For Table, Blob and Seen, use the actual list position to choose
the body and retain its ID through shape declaration and decoding.
Check the entire wire before opening an empty payload root. Copy
raw bytes when the owner needs the original NaN bits and perform
a canonical encoding for persistence. The registration comparison
also checks the tool form, item kind, field name, short name and
declared name. Blob distinguishes the two type names. It is unsafe
to infer a decoder from the wire for arbitrary registered types.

The direct imports use the lead's data_module projection to name
private shape helpers because the generated codec also defines
GDReader. Both upstream sources stay unchanged. The production
prelude now supplies the current Game Data number and diagnostic
functions. The private checks continue to take the nonoverlapping
wire bodies from their pinned snapshot.

### Declarations

The recorder overlay passes row reads with slot, entity index and
generation. Explicit dependencies include both Look IDs. Each step
uses the current scope's inline owner mask, spill and explicit
triples, or the outside bank. Independent Before entries keep the
earliest threshold for each bank and only accepted observations arm
the wake hook. Up to 32 triples including the next slot fit in the
adapter's stack storage. Larger banks use a temporary vector per
step. Repeated conversion of long explicit lists can be expensive.

The original ignored test at declarations.rs line 348 reported
core/src/warn.rs. After the accepted resource read, the scratch
overlay keeps the authored location beside the first outside
observation of that key. The driver selects the site from the bank
that triggered the rerun before replacing it on successful publish.
Adding the site vector to every Dependencies value initially raised
one retained scope to 1352 bytes against a 1344-byte bound. Keeping
that vector only on the outside recorder reduced the same case to
1256 bytes at both input sizes. The original size limit is unchanged.
The warning now passes, and both skipping and changing the K result
fail the unmodified test. Location pointers and publication are host
operations. K does not own all checkpoint roots or paged comparison.

### Data

The Camp run planner now uses the layout selected by the K column
directory. Each of seven snapshots is saved packed and with optional
compression. The registered Fighter, Pack and Table shape wires come
from the actual game. The typed parser selects a namespace, checks
the header and lends either a slice of the original save or the
expanded prefix of separate storage. For sealed entries it checks
the external content digest. An outbox digest is a different field.

A surviving mode mutation exposed an error in the first draft.
The reference Parsed::read instantiates read_counted with SCAN
false. SCAN true can admit a descending pair of distinct resource
IDs. The final implementation uses the ordered path. The added
test distinguishes descending from duplicated IDs and compares
both bytes of an Option wire. Other cases include identical
column and resource IDs, mismatched digest, short output and
truncation. Two fixtures are unmodified Core Parsed input streams
from oracle/base/parsed.rs, modes 1 and 4.

For each Camp input the independent stock parser compares the
storage mode and full value bytes. The K Table reader starts
after the presence byte. It compares all floats to the world
resource and returns the end cursor. This exercise cannot install
the decoded game or reconstruct shared object identity.

### New mutation and differential checks

Only catalog, observations and sections were sampled again. The
checks refused 37 of 40, 37 of 38 and 40 of 40 respectively with
zero timeouts. The four surviving substitutions are documented
in mutation-survivors.tsv. The combined historical ledger records
615 refusals from 646 changes across 16 files. Each new sample
was checked against the functions selected from its archived tree.

The registered generator uses seed 0x5ca1ab1e1d5e1234. One million
resource inputs produced 632646 successes, 210041 ends and 157313
invalid counts. Fifty thousand scope histories with twenty steps
each included 640437 appends without a wake and 103331 accepted
wake observations. The other steps include inline and spilled
mask changes and duplicates. One million generated saves found
362290 selected sections, 40346 namespace misses and 597364
parser refusals. The first projection checked acceptance and nonpublication for
truncated and misordered saves but discarded the parser diagnostics.
The revised section result carries version, offset, reason and
detail. All 597364 generated errors matched the Rust variant,
fields and displayed text. The generator reconstructs the error
from the returned fields and rejects unknown reasons. Four extra
mutations cover the new fields. These comparisons use pinned Rust
bodies and the native library.

### Verification of the registered integrations

The production and test inputs are from 766a829240, after merging
31a620780c. Both targets have 1892 approved and 1672 residual
sites. All 170 harvested and 58 private checks passed under the
three native builds and on Wasm. Ten direct imports contributed
26 native cases and all ten built on Wasm. There were 29 changed
outputs and 29 refused fallbacks in the adapter experiment.

The joined provider gate failed on shared/lerp.lsrk and the
resourcewire sweep was stale against shared/data_codec.lsrk.
The independent joined build on the published copies verified
9534 of 17280 sites on each target. Wasm exported 938 functions.
The failures and requested provider changes remain in NOTES.md.

The initial benchmark with the earlier section result measured
1846622 ns in Rust and 3416659 ns in K at the median. With the
updated section result the standard benchmark ran during parallel
builds on the shared machine. Medians were 4696680 ns and
9059339 ns, with a paired median ratio of 2.076. Sample times
varied by more than a factor of four in Rust. Neither comparison
isolates the effect of this change, which is outside the lookup
loop. The samples measure only registered name lookups.

Repeating the same optimized binary when this lane had finished
building gave medians of 4981057 ns and 7436353 ns. The paired
median K/Rust ratio was 1.311. All nine pairs in each run checked
the same checksum of 688000 over 128000 lookups. The descriptor
was 960 bytes and both lookup loops used zero scratch. These
shared-host measurements are too variable to estimate a trend.

The clean check passed 887 Core cases with 19 ignored and 16 Drift
cases. The separate authored warning passed and both faults failed.
The fixed checks rejected 180 changes and the Camp history rejected
eight. The seven Camp snapshots yielded 42 sections including
14 compact sections and 14 Table reads. The column comparison
covered 119 runs, 33033 rows and 1581318 bytes. Three Gauge
cases passed on native and Wasm.

The generated totals were 23400130 grammar and codec comparisons,
one million custom saved runs, one million session inputs, one
million retained path pairs and the three million registered cases
above. The 29400130 total excludes the paired scalar encodes.
The retained path comparison still conflates malformed input and
equality. The exact save projection covers neither migration nor
live restoration. These checks do not establish full ownership
of any of the three partial rows.

## Seven published bindings on 2eb275736a

The three affected paths account for 1781 Rust lines. I took
registry.rs first, then engine.rs, then declarations.rs. The
implementation and tests in the final run come from 89aa934e5a,
which includes the merge of 6af607bf61. The shared Math, Data and
resourcewire checks now accept the published inputs. The fixture
check validates the emitted diagnostic projection and the original
gd_describe wrapper separately. This fixes the assertion that
compared the wider source against an earlier generated subset.

### Registry

A factory key selects a body and registration within a world.
The session keeps distinct gates for the live and replacement
sets. A decode opens the replacement gate, reads into its image
and closes it with the loader's result. The set becomes visible
only when every load succeeds. This retains the original live
values across a late error. Probe logs survive a failed hook.
The emptied state of that particular body cannot demonstrate
rollback of a hook with a mutable payload.

The frozen Core Identity graph has two numeric leaves. A million
inputs went through Rust decode, the shared derive graph and the
bounded staged row reader. Both K paths agreed on 520110 values,
320120 early ends and 159770 trailing inputs, including the error
positions. Successful values were encoded again. Empty text storage
suffices for Identity. A separate heap travels with general declared
rows. An exact boundary is available for a single matching declared
row. Applying an end-of-input check to the first value of a stream
would reject valid runs, so the existing streaming path handles those.

### Engine

K seals each borrowed pair of mark windows, then returns the cursor
order and presence bits. A later call can have a different borrow.
The per-word cache therefore expires with its source. Reusing an
epoch across calls requires a Store owner that handles writes and
restores. The detached Sample projection installs bytes using the
published game bundle and reads through its query scope. Separating
bundle filling into gc_engine_fill kept the full fetch checks and
allowed the imported Wasm module to certify.

The live Resources path uses the shared plan before borrowing a
value. The callback comparison has four known registrations. For
each of 80 writes per type it tests a stale memo on a cached
request, a fresh uncached computation and a cache hit. The map uses
K Pages with both roots. Values uses a vector view, Value a scalar
and ResourceNested canonical bytes. The 960 comparisons include a
replacement key, numeric endpoints and zero digests. Both negative
controls failed. The live caller still needs to identify the body
and lend the corresponding storage, including the memo and meter.

### Declarations

Shapes has one resource. The K capture pins its entire resource
directory, replaces the live value, stages a restore and reads the
restored and displaced claims. It finishes the transfer, drops the
capture and releases the final live claim. The old and current
lengths share one checked u32 budget. Private tests check exact
capacity, overflow and short destinations. The Rust probe compares
restoration with Sim in four ordinary and paged cases. It also
checks eight path pairs and twelve metadata cases. The serialization
boundary leaves actual World and history roots with Rust.

### Mutation review

Only the five edited production files were swept. The final samples
use unchanged private checks and vectors for their respective files.
The replay, file and input digests appear in mutation-inputs.tsv.

| K file | Rejected | Tried | Equivalent on the admitted inputs |
|---|---:|---:|---:|
| makers | 35 | 40 | 5 |
| declared | 34 | 40 | 6 |
| windows | 32 | 40 | 8 |
| paged | 33 | 35 | 2 |
| captured | 37 | 40 | 3 |

No run timed out. The two paged substitutions edit different zero
arguments on the same line. Both are ignored for source zero and
share a reason in mutation-survivors.tsv. The combined historical
sample now has 678 refusals out of 721 attempts. The reasons apply
to the current callers. New callers that allow external tickets or
nested scopes would require new negative cases.

### Replays and measurement

The clean run regenerated the committed 170 vectors. With 68 private
tests all 238 passed on the three native arms and on Wasm. The twelve
direct imports passed 36 native tests and built on Wasm. Each target
reported 2848 approved sites and 2539 residual sites in production.
The compiler pair, production source and test replay were checked
against the working copy.

The release benchmark used the identical production K source. Nine
rounds each queried 128000 Drift names and returned checksum 688000.
The descriptor occupied 960 bytes and both lookup loops used zero
scratch bytes. The Rust median was 1751589 ns and the K median was
12127605 ns. The median of paired K/Rust ratios was 4.889. Rust
samples ranged from 1445951 to 28104268 ns while other builds ran.
This measures name lookup alone and the host load limits comparisons.

The integrated caller changed the first observed digest from
11977783545536979386 to 37 when the hash plan returned that
replacement. The discard control restored the original Rust digest
and the check detected the loss of the change. All 30 entries
detected both experiments. The budget probe still demonstrates that
a Store rejection can hide a permissive K budget. The separate
check compares the plan before Store runs. The custom saved reader
probe compared 1000000 runs.

The unmodified Core suite passed 887 cases with 19 ignored. All
86 Rust files under core/tests matched the reference byte for byte.
All 16 Drift tests passed. The separate ignored authored warning
passed and both skip and alteration caused the expected failure.

The fixed mutations rejected 193 of 193 substitutions. The Camp
trace rejected eight. Seven snapshots covered 28 packed and 14
compact sections, 14 Table reads and 119 column runs over 33033
rows and 1581318 bytes. Three Gauge migrations ran on native
and Wasm. Six Data tests and one derive_names test passed through
the alternate entry. The generated total was 30400130 comparisons.
It includes 23400130 grammar and codec inputs plus a million each
of custom saved runs, sessions, path pairs, resources, recorder
steps, save directory lookups and Identity inputs. It excludes
six million paired scalar encodes. The path result still uses the
same representation for equality and malformed input.

Both coverage ledgers accounted for 166 distinct Core paths, with
the expected difference of one terminal empty line per file. These
are individual group receipts. The six Schema rows retain their
prior rungs because the remaining live ownership requirements
under For the lead in NOTES.md are still open.
