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
from game/data. Their depth bound remains 64.

The row reader replaces the singleton store with scratch bytes plus
an explicit stack. K checks exact consumption, handles fixed and growing
sequences separately, validates strings, and normalizes NaNs on output.
The store header adds 12 to diagnostic offsets. A truncated row case
initially failed the oracle encoder with “table row count exceeds
remaining input bytes”. The K reader and the encoder now both cover that
separate store refusal. Typed custom Data implementations and the store
layout's physical multi-page allocation budget are outside this model.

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
and without field notes. The authoring digest itself still runs in Rust.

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
capacities and paths. Full authoring digests, paged differences in a
live history and the upstream ignored warning still need their owners.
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

The final raw [samples](oracle/bench.csv) have median times of
1,860,084 ns for Rust and 3,444,864 ns for K per 128,000 lookups.
The median paired K/Rust ratio was 1.81. Each checksum was 688,000.
The 960 bytes are 30 descriptors of four u64 words. This is a working
storage baseline, excluding the host vectors, names, binary size and
schema construction. Each lookup scans linearly. Insertion ordering
and duplicate detection in admission can take quadratic work, and
each maker answer repeats resolution. The reference-counted root
governs a single set of borrowed tables. The adapter still owns Rust
allocation and the live schema's lifetime.

No new external Rust dependency is used. The production library
consumes the lead's data text and digest files and delivery's reader,
codec and shape files. Test-only game/data files fixed, slots, types,
view and wire compare byte for byte with the integrated checkout.
The frame stack, shape index, capacity side table, descriptor ordering,
registration pool and generation checks are local K work. No Rust
source generator is required by the production build. Native record
imports in dc92ac9b still exclude booleans, nested record fields and
record-valued calls. The full join uses the lead's frozen types once.

## Verification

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

The final mutation run refused 120 of 120 substitutions. Every named
test returned false in all three engines. No failed build counted.
