# Registration experiments

The stock description fixture uses a capability maker that panics if
called. The Rust oracle includes that file and uses its tick rate.
Ten additional admissions compare policy boundaries through Sim::new.
A page size of 2^32 + 64 must be rejected before narrowing. An invalid
rate takes precedence. Lean and three execution arms agreed, and four
seeded changes failed replay. This checks only admission policy so far.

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

The first benchmark in oracle/bench.csv compares Sim::registered_name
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
