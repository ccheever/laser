# Collection port study

## Prefix baseline

Model fixtures supply collection IDs, supplemented with boundaries and 48 seeded
draws. All 59 distinct outputs match on three native arms and Wasm. Changing
the family tag fails. The store subset uses the original manifests, tests and
versions. The root workspace failed offline with `can't checkout from
https://github.com/expo/ibex3: you are in the offline mode`. Cargo fetch in
the subset supplied missing hashlink 0.12.3 and nix 0.31.4 once.

[Raw pairs](oracle/baseline.txt) measure a million prefixes per arm with
matching checksum. K took 3.53–3.87 ms versus 3.03–3.31 ms for Rust. Both
use six stack bytes for output. Combined peak RSS was 2,048,000 bytes.
This includes the generated K boundary and does not isolate allocator costs.
A path error in the first bench build (`couldn't read .../native/col.rs`)
was fixed before measuring. No integrated timing or parity claim.

The examples illustrate reservation before mutation, ticket lifetimes and
dual indexes. No original example was modified. Vendor contains unchanged
API K sources and base snapshot 002 text and SHA implementations.

## Keys and checkpoint

The scratch overlay links generated bindings from a separate crate to retain
the collection crate's unsafe-code prohibition. It replaces checkpoint.rs,
including retry receipt, promotion, rank, durable state validation and hash.
It forwards family, source, order prefix and layout keys. Rust still supplies
Row::write from collection-api, collects wire bytes in one Vec and projects
the declaration to tag arrays. This can raise peak storage from one row to
one page. Base 002 SHA-256 hashes rows. The unchanged collection-api digest
feed handles declaration parts without another concatenation. No SHA runs
in the adapter. The portable tests include one vendor self-test.

The first integrated run passed 313 collection and 16 dependent tests, with
18 and 1 ignored upstream. Differential coverage is smaller. The 275 vectors
use the pinned private module, fixture IDs, reload page sequences, corruption,
rank and ID boundaries. All 14 mutants failed. The initial generated loop
had an extra angle bracket (`K line 808: missing expression`), now fixed.
Other engine bodies still run in Rust. No test file has full K coverage yet.

## Interval ownership

ColSpans uses the native owner ABI, a byte arena and sorted index arena.
It searches by prefix and upper cut. Touching intervals coalesce, but
touching alone does not count as intersection. On failed growth it rolls
back the unpublished byte suffix. The generated session frees both arenas
on discard. The original creates and removes ordered map entries. Here
superseded endpoint bytes live until batch drop, and insertion can move
the suffix. These costs are unmeasured. 128 seeded operations over the
marks fixture cuts match, including the embedded zero. Three endpoint
mutations fail. Native integration passed both suites. Wasm arena emission
failed with `use of undeclared identifier 'LaserArena'`. The standalone
portable runner deliberately excludes this owner. No 32-bit owner claim.

## Window and metadata

The window trimmer uses a shrinking right edge to find the largest
contiguous visible suggestion. It reports row overflow before byte
overflow, then spends optional overscan in the velocity direction.
The adapter copies two usize arrays to u64. Private pure reference
functions are compiled verbatim from the pin in a scratch example.
The corpus now includes 16 trim cases, malformed page and origin heads,
catalog tags, generation numbers and cover states. 683 vectors passed,
including the span sequence. 25 mutations failed. Checks include no
complete host transaction translated to K yet.

## Page spaces

The store adapter asks K to classify ranges before visiting them and
feeds each retired key length to the K slice budget. K decides stop,
oversize, cursor put, job delete and fallback prefix length. Empty and
nonempty jobs in space zero and a named space cover 140 cases, including
delete-only fallback, exact budgets and 1,001 offered keys. The log is
the reload fixture store. K does not yet own the shown-space cell,
visitor's logical key projection or batch construction. Rust still
selects the two ranges. A failed assertion locating the LEAD constant
in the private oracle generator was corrected to match its visibility.

## Pending writes

The native ColWrites owner holds copied keys and values in a byte log,
a sorted directory, remaining visit credit and two different byte counts.
Replaced writes remain charged to submission except when collapsing a
mark. Successful rekey transfers that debt. Rejection after an attempted
write preserves the charge through discard. The Rust adapter maps the
directory back to StoreBatch and maps codes to refusal variants. A
96-step differential trace compares all entries, order, amounts, credit
and results, including deletes, duplicates, bounded visits and oversize.
Each of six mutations failed. The experiment retains superseded payloads
until drop and copies current entries at finalization. Rust allocator
instrumentation cannot see K's C arena allocation.

An eager owner failed container_cost. Exact assertions were
`largest allocation for a 1048576-byte component ... left: 2240 right: 0`
and `left: [(1, 2240), (4, 2268)] right: [(0, 0), (4, 2268)]`.
The adapter now creates an unmetered session only on first storage use.
Both tests passed unchanged. A scratch driver temporarily shadowed the
adapter package (`'adapter' is not a package`), fixed by renaming it.

### Reclaim log

The cursor oracle extracts private Rust definitions verbatim into a scratch
example. Job framing, lengths, search states, optional fields and generation
checks now replay through K. Rust owns the ordered job map and materializes
cursor values for the caller. The initial extraction failed with E0364 for
split_version visibility. The scratch re-export now has crate visibility.
1,717 vectors, 40 rejected mutants and the same 313 + 16 integrated passes.

### Engine and reclaim

2,300 vectors include the stock Engine with FaultStore and scripts for
the private reclaim branch. The latter use the original commit logic and
record calls to a deterministic store double. K asks for commits and
drains, consumes Busy, Full and definitive failures and returns publication
flags. Rust builds the requested batch. Pressure fallback, durability,
step rollover and version checks are integrated. The script verifies
request order and publication but does not compare all failed payloads.
49 mutations refused, 313 + 16 passing in the integrated suites. Stock
file-host collection and collection_probe passed 322 + 14, with 44 ignored.

### Window, page and origin decisions

2,748 vectors. 59 mutations failed as expected. To keep the mutation
run practical, each seed now has a private copy of the changed function
and every caller up to its named test. Groups of up to eight independent
mutants share the unchanged definitions. All named tests must fail.
The oracle extracts the original private predicates with local input
carriers. The first Rust probe failed E0382 by moving a cut in a loop.
Borrowing the cut as the original reader does fixed the probe.
Rust still owns leases, row sets, page staging and store calls. Origin
edit admission uses encoded full heads, including operation identity.

### Window receipts

K owns matching, descending deletion, insertion points, moves with
retained old bodies and final updates. The adapter materializes edits
from row handles. It copies the bounded views through Wire. This costs
extra allocation and the matcher is quadratic up to the 256-row cap.
The original diff runs on synthetic held rows built from the message
fixture. 35 pairs compare the full edit order and row references.
2,783 vectors, 63 mutations, 313 + 16 integrated passes. The first
combined build confused two helpers named col_change and reported
an output mode error on a job decoder call. Renamed the edit writer.

### Ticket history and dependency refresh

The live grant list, retirement journal, capture limit, global nonce,
binary-searched stamp index, cancellation and publication are K.
The private history test exercises the K index using test-only snapshots.
Five Rust traces include maximum stamp retention, cancellation order,
overlap, grant mismatch, clear, protection boundaries and the 65th ticket.
The replay uses a fixed identical token for the common ticket payload
and sends nonce and grant separately. Integrated tests use actual Wire.
Retirements are scanned per live ticket and pruning may visit all stamps.
The original tree can prune a short prefix more cheaply. Debug visits
count logical probes, not key comparisons or scans during compaction.

The combined Wasm harness initially failed with
`wasm32 Lean certify gate failed (1037/1787 sites Lean-certified)`.
Verification named col_case_ticket and its caller. A separate one-command
function passed without a weaker check. 2,788 vectors, 73 rejected mutations,
313 + 16 integrated passes. All collection-api sources were refreshed from
the coordinator merge and base moved to 003 text, digest and radix.
The joined builds now check for duplicate declarations and absent helper
definitions. Native record imports cannot replace joins containing arena
functions or the single-file portable build.

### Space requests and file-host probes

Retired-space scans now start with a K request for a job. K validates
the returned job and cursor, requests a bounded range, packs accepted
delete keys, charges the batch and streams key offsets to the host.
The host lends buffers and constructs store operations for these commands.
Temporary visibility, restoration and logical names also run in K.
The original space test now exercises the integrated path.

The profile-reads collection suite in exact-store-file-host runs against
the same engine as exact-collection-host. The probe uses K versions,
body masks, edit IDs, cursor tokens, counters and worker boundaries.
For large bodies, vectors compare both ends and the size. The integrated
probe tests exercise whole bodies. Rust still drives benchmarks and
backend I/O and formats output. The first grouped probe mutation matched
a string in both K and its replay. The selector now excludes test helpers.
A manual replay without SDKROOT repeated the documented TAPI linker error.
The scripted SDK selection and a repeat on that SDK passed.

### Checkpoint and primary records

Wire, records, types and the two apart codec definitions come directly
from the refreshed collection-api sources. The build joins only the
needed contiguous apart section. Typed values arrive in tag and payload
words plus raw blobs. K builds the collection-api heap, serializes
records and rows, and reads complete primary values including summaries.
The adapter projects borrowed handles back to Rust only after success.
The same row encoder now supplies checkpoint hashes. The differential
covers malformed records, null slots, text, signed zeros, non-finite
numbers, summary positions and trailing data. All 3,060 vectors passed.
The first combined test reported `wasm32 Lean certify gate failed
(1823/3240 sites Lean-certified)` in col_case_start. Extracting output
comparison into its own function fixed verification.

The first integrated build failed paged_retention with
`prior inline bodies were retained: peak 3150934, retained 2240`.
The adapter held three copies while materializing a row. Releasing
the owned store reply before translating the verified heap restored
the two-body maximum. The unmodified positive and seeded tests passed.

### Keys, visits and checked records

The original typed-key adapter eagerly encoded an entire loan. The first
container_cost run showed `left: 1054632 right: 0` for a 1 MiB key
and `left: [(9, 2914), (13, 5182)] right: [(0, 0), (13, 3382)]`
for compound removal. K now takes one borrowed component at a time,
uses bounded staging, and rewinds each temporary allocation. Only the
final key is copied out. Both allocation tests passed unchanged.
The replay includes marked and unmarked escaped width boundaries, mixed
orders, decoded cuts, raw primary suffixes and range failures. It checks
the stored identity collection and projected position. The identity key
is intentionally not compared separately because the oracle does not.

The expanded replay failed with `wasm32 Lean certify gate failed
(2249/4396 sites Lean-certified)`. Verifying the module joined to the
replay helpers without generated vector literals isolated col_case_keys.
I split the streaming comparison from the two batch projections.

### Opening a layout

K builds the entire catalog from borrowed descriptor words. It selects
a batched read for marked layouts and issues one read per collection
otherwise. Each store completion advances the access state in the K
heap. A failure suppresses later requests. The original collection-api
layout code handles marked changes and probes. The local driver uses
the same checks for unmarked adoption and adds the batch charge.
The adapter submits exactly the requested keys and reconstructs the
final typed batch after admission. A scripted StoreRead records every
request and response while the pinned layout module executes. The
60 traces include short reads, ownership changes, paged records, malformed
layouts, busy reads, failed visits, occupied families and successful
adoption. The order of the descriptor fixture matches batch key order.
Extra vectors with a different permutation would improve coverage.
The compiler rejected a replay variable named `fail` with
`expected binding name`. Renaming it to refusal resolved this.

### Job index

On the merge to e1c90be60 I checked the new compiler notes. No collection
entry appeared in the silent findings list. The declaration-only import
feature still excludes the heap records passed between these functions.
Snapshot 004 digest failed when joined with `mixed indentation. Use
one tab or two spaces per level throughout the file`. The build normalizes
indentation only on the generated compilation unit. Vendor files are
unchanged. The reference uses Rust 1.100.1.

The flat K job index stores collection and generation in order, followed
by offset, size and pressure. It reclaims bytes on replacement and removal.
This makes removal linear. The private abort tests use Rust indexing by
reference. The first build failed with `E0608 cannot index into a value
of type Jobs`. The test-only view materializes keys on demand.
An initial pressure mutation survived. Both staging and publication
flipped the same flag, cancelling each other. The replay checks the
staged flag as well as the oldest published job. Job lookup projects
from immutable key ranges. A mutable borrowed slice was rejected with
LSR1013, so the nearest-cut scan retains offsets.

### Origin admission and ordered reads

K compares the complete app and collection names, checks catalog and
layout records, requests a family occupancy probe on creation, and keeps
the latest blocking refusal and its borrowed or copied name fields.
The fixture replay includes six admissions, 44 recovery states and six
interrupted opens. It compares the next head and retry after each stop.
A second replay projects ordered records through both link modes and
checks a missing and a corrupted locator. The K journal dictates the
gather order, the remaining count and the return order. The adapter
invokes product links supplied by callers. The private harness initially
failed with E0382 (moved collection) and E0507 (moving a static schema).
It now borrows the fixture fields for each fresh descriptor.

The integrated catalog tests exercised these paths. The differential
traces are a subset of the full origin suite and do not justify marking
all the individual Rust test files replayed. The current fault counts
cover our explicit seeds. The expanded mutation audit is pending.

### Origin edit staging

A K heap records the changes, unique keys and locators. Two gathers
read only the requested primaries and positions, in order. Invalid
changes remain pending until earlier errors have been checked. K applies
successive edits to the staged version of each row. A batch is published
only after conflict, width and storage charge checks. The adapter lends
the backing store and converts ordered requests to Store calls. A
32-trace replay checks every observed read and the entire batch of
puts and deletes, matching entries independently of map iteration order.
There are 24 more range traces, and 16 combinations of generation,
stamp, and key equality. The harvest initially failed with E0425 and
E0308 because the original module's PrimaryRecord and the library's
PrimaryRecord are distinct types. The harness now uses the defining
module at each boundary.

The check reads both pins from the coordinator's pin commands in the
lane and captures rustc --version. For an independent checkout set
RUST_TREE to the Exact3 Git checkout, CARGO_TARGET_DIR to a dedicated
scratch target, and select the pinned toolchain and Laser tools. Without
the coordinator environment the check reads the repository commits
from the tool and Rust checkouts.

### Page admission and mutation audit

Flat source inspection stops on the first error, naming the owning
collection or the source when there is none. Page admission uses the
vendored catalog, schema, binding and digest operations. K chooses
the optional unsigned rank field and projects apart fields. The
resume driver checks declaration, source and layout before testing
the state key and saved page. It asks for family 8 and, only on an
empty checkpoint, an occupancy probe. Open and resume have different
error mappings. The replay checks read order, bounds, short responses,
host failures and partial writes across the reload fixture's three
orders. In the harness an apart order projection unexpectedly returned
`ApartField(1064280814, 2)` before WrongShape. The vector now records
that outcome. Reordering two replacements in the scratch adapter fixed
E0432 and E0425 for PagedCollection.

The first kmutate sample selected two seeded faults per implementation
file (27 files). Of 54, 39 were rejected and 15 survived. We added
a 256-row diff, exact-length trim inputs and ABI misuse checks for
empty buffers, bad booleans, overflows, short keys, invalid digests,
malformed descriptors, truncated records and stopped scans. The affected
12 files then refused 24 of 24 on rerun. The served page file grew
between runs so its random picks changed. The original invalid-digest
mutation is also an explicit seed. This sample does not exhaust all
possible mutations. The standalone audit uses a transitive call graph
to run relevant vector tests in each temporary copy. types.lsrk only
declares records. No implementation is generated from Rust at build time.

The first full page run stopped before integration with
`AssertionError: if failure!=0: return ca_store_refusal(code: failure-1)`.
The new page functions also used the job scan's failure pattern.
The mutation selector now includes the scan's specific length check.
The mutator still changes the same refusal. The preflight checks all
selectors before launching any portable mutant groups.

### Page writer

The K cursor requests the initial mark, chooses ranked or unranked
point applications and stops after the supplied rows. The supplied
primary set uses open addressing in a loan with a separate byte area.
The rank operation preserves a prior unsigned rank or consumes a checked
offset. Plan and commit decisions use the checkpoint transition and
check token presence before handling a retry. A failed commit leaves
debt unchanged. The two-word reclaim protocol selects a batch or a
delete-only fallback from the last submission result.

The differential adds 108 scripted reclaim outcomes, 96 stage and
commit cases, 12 rank boundaries, a set trace and 128 session cases.
The read mock exposes three visible slots. The scripts compile the
pinned decision bodies with typed host completions. Full payloads,
reopen, power loss and retention are also checked by unchanged
integration tests. The protocol cursor has a separate private K test.
The replay first used a zero-length FixedArray, then take(0), which
failed with LSR0102 and LSR0105. take_mut(0) supplies an empty loan.

### Points and replacement batches

The first point projection copied all components before checking lengths.
The memory test road_port_bounds_oversize_put_prefix_allocations reported
`allocated bytes [local, sourced], short [15321, 15605], long [527075, 529343]`
and `oversize prefix added at least 4096 bytes`. K now checks the tag and
length before asking for bytes. Adding a heap loan for the local schema
still broke compound_remove_refuses_before_allocating_key_components
with `left [(6, 2192), (4, 2268)] right [(0, 0), (4, 2268)]`. The
oversize remove test also reported a largest allocation of 1632 instead
of 0 for a 1048576-byte component. Using 256 stack words for the schema
and 1088 for scratch restored allocation parity on those tests. Larger
descriptors use a spill buffer.

The gather table uses open addressing. K returns stable slots for the
borrowed API rows and requests a read only on a miss. The 40 traces
from point.rs compare key and value bytes, counts and ordered effects
including inline and apart moves, hidden rows, repeats and replacements.
The isolated coverage callback supplies scripted generations. Other
cases exercise descriptor binding, payload charges, local and source
edits. The pages oracle includes 32 protection traces, 192 binding
cases and 72 offers. It records the order of coverage and history
lookups. The isolated calls do not exercise a physical store failure.
Integration runs the original tests with the new point and page bodies.
An additional automated audit of point, point_apply, pages and
served_page refused all eight sampled faults.

The refreshed store-api combines five files in store.lsrk. The build
uses that source and retains the native backing and batch tests in
vendor. The collection-api refresh supplies the apart and equality
operations used in the write plan. Base snapshot 004 supplies the
digest, radix and text modules. No libm or TOML code is required.

### Coverage, reclamation and change notices

Coverage uses one ordered slot table for staged points and separate
tables for the stored scan and effective edits. A retired key can be
live again. A staged point wins equality with a corrupt stored point.
The first predecessor tests let a change from inclusive to exclusive
at the upper limit survive. Adding 64 cases at u64::MAX killed it.
The initial Wasm check reported `shapes.function 543 failed Lean
cutpoint check` in col_case_loaded. Separating construction of the
stored and staged test tables from iteration fixed the gate.
The oracle compiles the original query, staging and load bodies and
uses a memory store. Its isolated stage traces project the resulting
versions, points, runs and hidden ranges. The real tests exercise the
write charge and the error paths across whole batches.

The slice planner stores a primary cursor, an overflow snapshot and a
packed delete log. K derives each scan and limit. It regroups an order
entry, record and field before advancing the position. The adapter
lends the buffers, projects returned cursors and turns log entries into
batch operations. The 28 traces compare every range bound, direction,
limit, callback continuation, visited count, cursor encoding, overflow
count and deletion with the original planner. Inputs include a malformed
cut, future cover, occupied order value, bad locator, right-boundary
retirement, empty segment and partial progress under pressure.
The first build reported LSR1003 for the family loan. Separate short
borrows permit the same temporary buffer to serve two range families.

The view key index shares the binary search in coverage.lsrk. K assigns
stable handles for typed host slots and controls range bounds, duplicate
keys, erasure, and clear. The notice adapter lends the committed batch
and materializes selected point projections. K binds the source,
chooses the overlap action and tracks cached body charge. One field may
be apart. The body oracle uses the original Lease::record with a real
primary and prior field, at and adjacent to the 4 MiB limit. The index
trace compares 160 operations and all intervening sorted traversals
with the API ordered map. Inputs for the overlap and ticket transitions
are private K boundary checks plus the unmodified integration tests.

The portable mutant runner now compiles each independent fault with
the transitive definitions used by its chosen test, including records.
Every fault must still fail its own test and the complete unmutated
program still runs first. The initial selectors `if c==0: return 8`
and `if h[4]!=0:` failed uniqueness or indentation checks. The former
now includes the binding call, the latter its nested blocked assignment.

Two sampled view faults survived initially. One changed the header
minimum from two to three words, equivalent for a valid nonempty
table. The guard now checks for a full first slot of ten words.
The other accepted malformed order keys. An exact single-slot loan
and byte-by-byte corruption of the order header now reject both.
The two sampled mutations in each of coverage, reclaim and window_change
were all refused on the last runs.

## Windows and shared dependencies

The lease harness compiles the original methods over a scripted view
provider for 64 histories. Scans compare the actual range boundaries,
directions, limits, failures, generations and ordering for 220 histories.
Twelve patch cases exercise marked and unmarked completion with edits,
unavailable fields and held summaries. For run construction the oracle
uses the original Held, View and side selection fragments. It compares
three wire images, 128 reuse decisions (including negative zero), and
96 side targets, lengths and slot traversals. Whole cache transitions
also run in the integration suites. Isolated requests alone do not
establish the cost of a long-lived view.

The reader's first 160 scans missed a change from eight suffix bytes
to two. Added suffix widths three through eight in ten contexts each.
Two successive sampled trim audits accepted an OR changed to AND, first
on the overflow guard and then on the length check. The arithmetic guard
is now independently callable at the u32 and u64 maxima. Added short
result and overlong input checks. The last sampled runs for lease,
reader and run refused two faults each. The mutant builder initially
reported "not enough values to unpack" for a selector crossing two
function definitions. The selector now ends inside held_size.

The typed loan first failed E0502 borrowing demand.anchor mutably and
E0373 borrowing counts in a returned iterator. Ending the immutable
loan before updating the anchor and moving counts into the iterator
fixed those errors. Store API renaming initially left unknown identifiers
SA_ENTRY_HEADER_BYTES and SA_MAX_BATCH_BYTES. The caller now uses SAPI
names. Base snapshot 005 replaces 004. The C in the point key is a
binary tag. Packet length casts are bounded by the four MiB view and
256 row limits, and reclamation by the delete group limit.

The first combined window check ended with
`assert compiler()==start`, `AssertionError`. The shared pin advanced
during file-host tests. The previous evidence covers only the earlier
commit. A fresh integrated check is required at 2f0700f0.

## Engine and probe rows

The engine stores K's descriptor index alongside the caller's schema.
The adapter reuses the collection API descriptor diagnostics. It holds
typed slots while K requests the head write, prior-token check, page
staging, extra writes and publication. A temporary batch iterator
initially failed E0597. Taking its empty flag before dispatch fixes
the lifetime. Corrupt records installed before startup gave
`OpenStore(7, DamagedStore)` even after layout installation. A scripted
Store now returns the malformed get_many reply only on resume. The
first engine vectors missed a mutation negating local admission. An
unowned resident descriptor now distinguishes it. Rust E0599 on
Collection::clone was resolved with the fixture's struct update form.
The mutation selectors for visibility and live-page protection now
include their respective preceding guards.

Probe names use a byte loan because returning a static slice produced
LSR1002. A missed fallback then returned a slice in a u32 function
(LSR0105). The first adapter replacement captured the schema projector
instead of the original method, causing E0424 and E0425. The projector
has its own name now. The harness also needed the Backend declaration
(E0433). Both sampled engine and probe row faults were refused.

The new pin completed the entire check. For window, engine and probe
rows the combined run reached 5,516 vectors, 473 deliberate faults,
102 native parity cases, two native owner tests, 101 Wasm cases and
665 enabled Rust tests. These numbers exclude 63 ignored tests across
the four suites. The portable implementation had 3,097 approved and
2,930 residual sites on each target. Residual checks remain enabled.

## Probe worker, report and driver

The oracle links a scratch file-host example to the same worker and
driver as the pinned tests. It uses the original request and count_io
helpers. The published file-host K has no equivalent of these test
helpers. The two local implementations in probe_store.lsrk fold the
entries and counters. They are separate from the backend, which stays
on the host. The base 005 number slice is base_integer up to base_digits.
The fault runner originally omitted that definition and failed on the
unchanged copy. The audit now removes any prior result before each run.

The first Wasm link failed with `undefined symbol: __multi3`.
Two 32-bit halves preserve exact checked products for an arrival
deadline. Nanoseconds use a power-of-two scale on the high half.
The bound for a percentile is 100 times a u32 length. Tests now cover
u64::MAX, overflow in both halves, addition carry and empty output.
An initial as_u64(4294967296) failed LSR0105 because its operand must
fit a u32. The scale has an explicit u64 annotation instead.

## Extra release tests

The first ignored allocation_bounds failed at container_cost.rs:470.
The map needed 15,872 allocations for 128 edits against 13,696. Reserving
every schema to its exact length reduced this to 12,800, but the positive
control failed at line 495 with 12,928 and the window used 51,983
against 48,200. A short initial schema buffer, row reservation, stack
storage with heap spill for the point projection and reuse of reader
descriptors and held-row workspaces passed both unmodified tests.
Intermediate failures were 13,824 and 13,952 in the point case and
55,519 in the window case. The passing release run gave 13,696 map
allocations and 46,051 window allocations at each size. The seeded
fault was refused at 13,824 at both sizes. This is sensitive to Rust's
allocator and collection growth rules.

The ignored generated_window_hourly and generated_window_moved_anchor_regression
both failed window_schedules.rs:641, "settled window anchor", on Credit.
Stock Rust at the pin gave exactly the same answers on both seeds.
Seed 106 step 59 returned new-27 at 348.75, expected None.
Seed 135 step 47 returned new-7 at 0.25, expected 0256 at 256.
Neither test nor oracle has been adjusted. The failures prevent a green
all-ignored run. Enabled window cases pass on the previous evidence.

## Integrated gate at 2f0700f0

The complete probe gate passed 5,676 Rust vectors, 113 portable parity
cases including the vendor self-test, two native owner cases, 112 Wasm
exports and 570 deliberate faults. The extra kmutate pass rejected 56
of 56 sampled faults across 28 files. The sampling limit was two per
file. It does not measure exhaustive mutation coverage. One small
reproducer isolates the remaining __multi3 error to a guarded variable
product. An unguarded product by a billion linked successfully.

The integrated result was 313 collection, 16 collection-host, 322
file-host collection, 14 probe and three native mark cases. The CLI
help check passed. These 668 results include repeated imports of
acceptance.rs. The declaration inventory instead counts 351 enabled
and 40 ignored test functions across 78 test and support files. The
enabled runs leave 64 ignored instances, including a dependent browser
fixture. All 78 source files were unchanged in the scratch adapter.
The two release scratch variants had identical engine sources. Their
only difference was the probe driver slice counter, outside the
extended storage workloads.

[Fresh paired samples](oracle/pinned-baseline.txt) for one million
prefixes gave median Rust 3.623 ms, K 4.177 ms, combined peak RSS
2,064,384 bytes. Ten pairs agreed on checksum 14936260241543366146.
The workstation was shared. This is a narrow boundary benchmark.

## Freestanding span and pending-write storage

Update 3 still reports `<stdin>:1322:5: error: use of undeclared
identifier 'LaserArena'` for a one-byte push on Wasm. A fixed array
of ColSpan hit LSR0102, "FixedArray requires a scalar element type
and a length". buffers.lsrk uses scalar loans. It shares the original
ColPrice, charge removal and visit routines. Unlike native arena
push and rollback, it preflights capacity after locating a merge or
replacement. The check uses the exact native owner traces. The first
two tests passed native parity but the Wasm build failed Lean at
183/467 sites. Separating the write-directory comparison from the
trace loop let the checker analyze the nested loops. Four tests now
pass, including growth refusal and retry without a lost entry. The
portable library has 171 approved and 218 residual sites per target.
All 18 explicit buffer mutations and the two sampled faults were
refused. These buffers have rung 2 evidence. The Rust adapter uses
the native owners at rung 3. The extra code requires maintaining two
storage representations until freestanding arenas are available.

## Additional release coverage

The rerun of the unmodified ignored crate tests completed with 16
passes and the two original failures, including all four container
cost checks and both reading workloads. The release comparison used
one collections pass on each of files, native and SQLite. All emitted
page-1000, window-open, window-200, hole and reclaim records. The native
mark case also passed. The file-host launch initially placed all sync
series on one worker. I split long reading series into separate filtered
invocations of the same release test binary. The original binary was
stopped with SIGTERM after its first ten successes, as it started the
already running parts_first_sync_readings. Its Cargo invocation therefore
reported `error: test failed, to rerun pass -p exact-store-file-host
--test collection`. Only individually completed cases count.

The combined gate added four native parity tests and four Wasm tests,
with no increase to the number of Rust vectors. Across builds this
gives 113 + 4 portable parity tests, two native owner tests, 112 + 4
Wasm exports and 570 + 18 refused deliberate mutations. The five
enabled Rust suites again passed 668 cases. The separate automatic
sample now covers 29 implementations, excluding only types.lsrk.
That early pass tried two mutations per file. The probe pair was
sampled again after the arithmetic changes.

## Isolated hourly seeds

The combined ignored schedule stops on the first panic. The independent
driver in oracle/schedules.py includes the original test sources in a
separate scratch Cargo test and calls each map and SQLite seed in its
own test. The ranges and count come from generated_window_hourly.
Neither the unmodified reference tests nor their adapter copies are
edited. The temporary test is removed on exit. Every seed compares
its accepted input and publication counts or its exact anchor failure,
action and step. Both sides had 190 successes and two failures across
128 map and 64 SQLite seeds. There were no differences. The result and
failure text are in [hourly.json](oracle/hourly.json). Neither failing
seed ran past the failed assertion.

## Shared refresh at aa1a78cb3

The merge supplied base snapshot 006 and a collection API update.
The vendor files match the snapshot and the sibling API K files byte
for byte. The collection API now calls base_validate after its ASCII
fast path and takes store bounds and status tags from the shared store
API. The joined build includes vendor/api/store.lsrk. Local layout,
origin and point checks use SAPI_MAX_BATCH_BYTES directly. No collection
protocol uses the newly permissive base hexadecimal parser. The two
file-host probe test helpers still have no shared replacement.

The supplemental ignored release tests and the isolated hourly seeds
were launched with the earlier collection API and base 005. Their
evidence is distinct from the enabled gate and mutation rerun at 006.

The 006 merge passed the complete enabled gate at 2f0700f0. Lean
approved 3,449 of 6,497 sites on each main target, leaving 3,048
runtime checks. The earlier counts for the owners and freestanding
buffer library are unchanged. Every differential vector and mutation
result matched the previous gate, as did all 668 enabled Rust cases.
A fresh audit rejected all 58 sampled changes. Repeating the isolated
hourly schedules at 006 yielded the same hourly.json byte for byte.
The 005 release sync_parts suite ran all 15 ignored cases, including
the 512,000-row first-sync, replacement, ageing and scattered runs.
The file-host hourly sync and both native replay-edge cases passed.

## Standalone build

A fresh scratch directory and a nonexistent RUST_TREE passed
`./check.sh build` without creating a Rust workspace. The native
products are the engine, spans and pending-write static archives.
Node instantiated both freestanding modules with zero imports.
col.wasm had 623 function exports and buffers.wasm 47. These include
compiler helpers. The ABI tests use the separate replay builds.

## Accounting before the portability audit

The initial accounting used the assignment inventory, including a final
empty field. The portability audit below switches to newline counts.
The 78 test and helper files compared byte for byte to the pin in
the oracle, integrated and release workspaces. No fixture is counted
as a separate test case. All 351 enabled declarations passed. Of 40
distinct ignored declarations 38 passed, including the three-pass
first-sync reading. The other two failed against both implementations.
The file-host comparison adds one harness-free case with three backends.
The default run leaves duplicate imports and a dependent's isolated
browser admission fixture ignored.

The 006 release reruns matched the earlier acceptance, cost, reading,
comparison and native mark results. The 21 supplemental large file-host
sync cases use the original 005 run. The independent seed replay and
default gate use 006. Coverage records the native owner integration
at rung 3 and the alternate freestanding storage at rung 2. The K
files total 5,765 lines, excluding vendors, drivers and adapter code.
The adapter is substantial. It preserves typed Rust values, references,
Store operations and callbacks and translates them to scalar and
slice commands. The crate has no claim to binary portability of Rust
handles or to a fully native K host stack.

The 5,676 vectors exercise reusable boundaries and state traces. The
full Rust scenarios, especially the filesystem workloads, are replayed
through the integrated adapter. They are not all serialized in the
portable vector file. The deterministic changes and sampled faults
cannot establish that every possible injected fault would be detected.
There is no independent rung 4 review.

## Standalone audit on compiler 2f0700f0

The source inventory now uses newline counts. It covers 8,419 source
lines (2,354 complete and 6,065 partial) and 30,642 test and helper
lines. Some previous rows credited an entire module when K only chose
transitions within a Rust loop. The 15 partial rows describe what
remains in the adapter. All of these transitions have native integrated
evidence. The alternate buffer implementation is tested separately.

The caller supplies an Exact3 tree and tool locations. The gate runs in
a dedicated temporary directory and compares its freshly harvested
vectors with the committed file. A native and Wasm build can run with
both Exact3 variables absent. The older macOS linker needs an SDK whose
TAPI format it can parse. An explicit SDKROOT wins, followed by the
compatibility package receipt and finally the platform tool lookup.
The timing helper collects peak RSS from the child and normalizes units.

### What runs in K

The revised record path submits typed words and bytes at runtime. The K
frame encoder handles both a ticket and a held row. The stock harvester
exercises both Rust Wire encoders. The 15 additional vectors leave the
original 5,676 unchanged. All ABI narrowing from host lengths is checked.
Refusal tests cover small loans, count and byte limits, precedence and
arithmetic exhaustion. Driver counters return failure before a wrapped
result can be published. The adapter restores the Rust panic on violated
internal preconditions.

The debug adapter records its first call per entry and binary. The
initial file logger changed the allocation counts in container_cost.
A lock on stderr and a per-entry OnceLock avoid allocating a path and
opening a file. The gate then repeats one observed case at a time with
that entry returning an error. Each repeat must fail and report the
injected skip. A separate stock and adapter test checks confirmation
of a recovered origin. Cold ABI tests exercise exports absent from
the ordinary suites. These probes do not change the pinned tests.

### Generated comparisons

The release generators use deterministic streams of valid, malformed
and boundary inputs. They compile the reference private functions or
their decision bodies inside the stock workspace and call the joined
K module through its generated ABI. Arbitrary cuts can decode to NaNs
and infinities, including values which cannot be written back by Wire.
The comparison reads the decoded fields directly, compares NaNs by
class and preserves signed zero. A fixed 128-byte replay buffer also
proved too short for some generated page headers. Those comparisons
check the parsed fields directly.

### Fault coverage

The first small review tried six changes per implementation. One
surviving copy in coverage.lsrk wrote a slot before zeroing it and
was equivalent. The default sample tries 40 per file. The three
groups run independently, with one job per group. Each invocation
of kmutate makes a new local copy for the original test and each
fault. The joined test uses the copy's own K, Rust vectors and test
predicates. For the portable engine, the unchanged run includes
every test that uses the file. When the declaration fingerprint
changes, a test is kept if its call graph reaches that declaration.
The two native owners also have a Rust entry test linked to their
generated session APIs. Their K traces cover failures of header,
key, value and row allocation using explicit byte budgets.

In the first pass a fault in the coverage mark sequence could
repeat step 15 forever. The trace now checks for repeated phases
and stalled iteration. One of the fixed probe mutations had a
stale selector after guarding the u64 successor. The archive gate
stopped with `AssertionError: return batch+1==next`. The selector
now changes the same addition following the guard. The gate insists
on exactly one site per fixed change and a failed test for each one.

[The automatic sample](oracle/sampled.tsv) lists the 40 seeded faults
per implementation in file order. The first column of results gives
the initial disposition for that file. The first runs were staggered
as tests were added. The final column includes directed replays of
the survivors with the new tests. The two coverage timeouts became
ordinary failures of test_col_mark_steps. The final 22 equivalences
are explained by location in [the register](mutation-survivors.tsv).
On the line with two false arguments in col_ticket_retired, switching
query changes the result for intersecting intervals. Switching forward
has no effect when query is false. The directed check tried both sites.

The compiler changed during the first positions baseline. The pin
assertion stopped that run before any faults were seeded. The final
sample uses the new compiler for point_apply and positions. Earlier
files were sampled with 2f0700f0. A separate ticket run on the new
pin stalled when a modified loop read the unoccupied tail of a test
buffer. I stopped those two test executables, passed the exact live
book extent to the fixture, and repeated the whole ticket sample.
That repeat completed with 38 rejected, two equivalent and no timeouts.
The interrupted repeat contributes no results.

## Update 4

The compiler pin moved to 9d7587d8 during the audit. The dedicated
Wasm modules now compile and run the span and pending-write traces
with call-local arenas. Each exposes three replay tests. The first
write module failed Lean's loop cutpoint check. Extracting the
per-entry comparison into col_check_entries kept every comparison
while separating the nested loops. The standalone build uses the
committed traces. The ordinary check also regenerates the vectors
from Rust before those replays. The multi-call native sessions
remain host-owned. Wasm can retain the explicit buffers across calls.

The native and Wasm engine checks each have 3,516 approved sites
and 3,062 residuals. Comparing the JSON by function and site kind
against 2f0700f0 shows new arithmetic and bounds checks at sapi_resize
and a new arithmetic check at ca_push. Seven sites left the residual
set across col_job_remove, sapi_entry, ca_catalog, col_stage_apply
and the two ticket helpers. Both vendor files remain unchanged. The
same store code is used by the pending-write and buffer builds,
where one fewer site is approved. The residual sites keep their
runtime checks. The implementation totals 5,844 K lines including
types, excluding vendor and oracle code.

[The updated prefix sample](oracle/prefix-9d7587d8.txt) uses the same
ten alternating pairs. Median time for one million prefixes was
3.312 ms for Rust and 4.031 ms for K. Peak child RSS was 2,064,384
bytes. The two arms produced the same checksum in every pair. This
shared-host result covers only prefix formation and the call boundary.

The initial sample records 970 refusals, 188 survivors and two timeouts.
On 9d7587d8 the ticket run covered all 40 sites, including its 13
initial survivors. I separately replayed the remaining 177 survivors
and timeouts against the new tests. When the sampled token occurred
more than once in a source line, the directed replay tried each
matching position. These rechecks agreed with all final dispositions.
The other initial refusals are credited to the initial sample.
Running `./check.sh audit` repeats the entire sample on the installed
compiler and writes a fresh table in the scratch directory.

The checked guarded multiplication reproducer still fails at link
time on 9d7587d8 with `undefined symbol: __multi3`. The split product
in col_probe_wait remains covered by arithmetic and limit tests.
A fixed local array of five numeric ColSpan records passed to a
Slice[ColSpan] reader built and ran on Wasm with 3 of 3 sites approved.

## Enabled archive result

I ran the default gate from a git archive of ccad7951a on macOS
arm64. SHA-256 hashes of all 37,234 extracted files were unchanged.
The installed compiler was 9d7587d8 and rustc was 1.100.1. The
standalone gate also passed there without either Rust tree variable.
The same implementation and test sources are in this checkout.

The default check passed 5,691 fixed vectors and 20,000,000 generated
comparisons. Three-arm parity covered 144 engine tests, five buffer
tests and six owner tests. Wasm ran 143 engine exports, five buffer
exports and six arena exports. The extra native engine case is a
vendor self-test. All 588 deterministic changes failed their checks.

The adapter passed 313 collection, 16 collection-host, 322 file-host
collection, 14 probe and three native mark cases. These are 668 enabled
instances and the same 64 ignored instances as before. CLI help,
stock and adapter origin confirmation and four supplementary ABI
tests passed. All 324 early returns were observed and rejected, with
294 witnesses from the existing suites and 30 supplementary witnesses.
See [the generated evidence](evidence.json) for the exact cases.
The extended schedules above are historical results on the earlier
compiler. Linux execution was unavailable on this host.

## Completion pass on 9d7587d8

This pass replaces the fifteen partial dispositions above. The inventory
uses one row per pinned file. K owns the cursors, checked storage and
decisions. The integration still uses Rust for the Exact3 type system,
Store and caller callbacks, VFS and database handles, and OS effects.
The adapters are substantial. There are 6,653 lines of Rust fragments
and 691 lines in the adapter generator. The implementation has 6,349
lines of local K including declarations, plus 5,542 vendored lines.
The generated scratch crate keeps public types and signatures and
delivers host results to the K operations listed in README.md.

### State and allocation

For a point lookup the slot table contains indices into a loan of
checked record heaps. Rebuilding an old row while retaining its backing
bytes kept two copies live. In an intermediate build the four-row
retention case measured a peak of 4,202,127 bytes. The bound for four
one-MiB rows is 2,105,344 bytes. row_load now requests a borrow or
transfer of a checked heap. On transfer the backing storage is released
before staging the next write. The unmodified ranked-page retention
test passed with this lifetime. Capacity and malformed input tests
also exercise the private cursor paths that cannot be reached with a
valid Store reply.

Partition flags live in K words. K binds each grant to its source,
handles lost replies, orders origin transactions and drives the
post-ranking phase of served pages. In the window reader, a stored
position is an index into an outstanding loan. K drives the walks on
either side of the anchor and the field patch list. The probe uses
acknowledged operations for startup, measurement, pacing, first sync,
reopening and output. A failed output operation ends the report.

### Verification notes

The first joined replay rejected a duplicate test_col_page_inputs.
The new replacement-cursor test now has a distinct name. The focused
fault runner used a dictionary of declarations and could lose one
predicate with that collision. It now checks the complete set of
names before choosing the changed function's callers. The first
output-limit test also hit LSR0002 on the reserved name out and
LSR1003 on a loan still used as a cursor. A separate cursor and a
buffer named rendered fixed both diagnostics.

The standalone build passed without a Rust tree. For each of native64
and wasm32, Lean approved 3,657 engine sites with 3,088 residual checks.
The buffer build had 170 approvals and 219 residuals on each target.
Native spans had 34 and 18, and writes had 129 and 98. Node ran all
six local arena tests. The guarded product in repro/product.lsrk still
fails with an unresolved __multi3 on wasm32. The K arrival calculation
checks the high and low parts and needs no host multiplication.

### Paired prefix timing

Ten alternating pairs of one million collection prefixes per arm gave
the same checksum 14936260241543366146 in every sample. Combined peak
child RSS was 2,064,384 bytes. Medians were 3.254 ms for Rust and 4.551
ms for K. These shared-machine measurements include substantial outliers.

| Pair | Rust ns | K ns |
| --- | ---: | ---: |
| 0 | 11025292 | 3525334 |
| 1 | 2970542 | 3312917 |
| 2 | 5619125 | 3524167 |
| 3 | 2969958 | 3295541 |
| 4 | 3449083 | 14608166 |
| 5 | 13858375 | 5741792 |
| 6 | 19783916 | 5677792 |
| 7 | 2970000 | 4996542 |
| 8 | 2970166 | 4106042 |
| 9 | 3058416 | 7885084 |

### Automatic faults on the completed files

All 29 implementation files ran through kmutate with the compiler at
9d7587d8. The thirtieth local file, types.lsrk, only declares layouts.
Each of the 29 files was byte-identical to the implementation in the
final joined replay. Each sample used 40 changes, one at a time, with a
pristine baseline and oracle/faults.py in the temporary copy.

Of 1,160 changes, the first runs rejected 1,087 with no timeouts. The
audit exited with unresolved faults on several batches. New predicates
covered malformed catalogs, bounds on borrowed buffers, worker counters,
range endpoints, ordering, pressure, and invalid completion traces.
Replaying the changed lines against those predicates rejected 55 more.
I repeated these replays after fixing the duplicate page test name.
The remaining 18 equivalences are in mutation-survivors.tsv. Both
outcomes are recorded in oracle/sampled.tsv. When a token occurred more
than once on a sampled line I tried each matching position. In the trim
test the comparison of total sizes is observable. The two component
comparisons on the same line can only repeat an assignment on a tie.

The Wasm replay initially failed Lean certification at 6,519 of 11,497
sites in the input loop of col_case_primary. Moving that loop into
col_primary_words kept every record assertion and added an explicit
capacity check. The full replay then certified 6,540 of 11,499 sites.
The remaining checks run at execution time.

### Allocation regression in the release supplement

The ignored container_cost suite caught a regression the enabled gate
missed. For the 1,000-row map with 128 point edits, the first release
run reported `refused 14080 allocations against a bound of 13696`.
The descriptor projection was built twice. Sharing the descriptor
between the prior lookup and replacement removed three allocations per
edit. The point count is back at the limit. The seeded extra allocation
still raises it to 13,824 and the test rejects it at both sizes.

That fix exposed the next failure, `refused 98449 allocations against
a bound of 48200` for the map window workload. Lending stack buffers
for short value pairs reduced it to 88,513. The frame and row codecs
were still taking fresh loans for every position and row in both
views. Reusing one growable projection, heap and output buffer across
the diff reduced it to 46,114. The K encoders, validation and size
checks still run for every record. The buffers are released when the
diff returns. Neither the reference tests nor the bounds were edited.

| Store | Retained rows | 128 point edits | Window | Point limit | Window limit |
| --- | ---: | ---: | ---: | ---: | ---: |
| Map | 1,000 | 13,696 | 46,114 | 13,696 | 48,200 |
| Map | 8,000 | 13,696 | 46,114 | 13,696 | 48,200 |
| SQLite | 1,000 | 14,450 | 46,245 | 15,124 | 48,300 |
| SQLite | 8,000 | 14,448 | 46,245 | 15,124 | 48,300 |

### Negative control for notices

The first complete suite run after the change to the notice walk
reported `363 K early returns detected. Unobserved: col_notice_actions`.
The controller now calls col_notice_actions inside K. The integrated
tests use col_notice_walk and cannot intercept its internal call by
skipping a Rust binding. The boundary_changes test now calls that
binding directly for affected, covered, unaffected and uncommitted
inputs. It passed normally and failed when that one binding was skipped.
I stopped the already running archive without this addition and made
a fresh archive with the direct witness. All negative controls still
require a skip marker and a failing process.

### Release supplement on the final adapter

The release acceptance binary passed ten of its twelve ignored cases.
The four container_cost and two reading cases all passed. Both failing
schedules also failed on a fresh run of the unchanged reference.
The assertion, left and right values and seed, step and action lines
matched exactly. The [new release log](oracle/release-check.json)
preserves the cargo commands and results. The tests in the scratch
adapter match the reference byte for byte. The joined K module matches
the clean archive. The ignored file-host series, isolated hourly sweep
and browser fixture are outside this repeat.

## Final clean check

The default check passed on macOS arm64 in a git archive of 944125f9f
using compiler 9d7587d8, rustc 1.100.1 and Exact3 fa6a2bcc. All 38,094
file hashes matched afterward. Every vendored base file matched 006.
The runner reproduced 5,691 vectors and 20,000,000 seeded comparisons.
The optimized native, sanitizer and Pilot runs agreed on 174 main tests,
five buffer tests and six owner tests. Wasm passed 173 main exports,
five buffer exports and six local arena tests. All 625 main and owner
faults and 18 buffer faults were rejected.

All 668 enabled Rust instances passed. The breakdown was 313 collection,
16 collection-host, 322 file-host collection, 14 probe and three native
marks. The suites ignored 64 instances. CLI help, four extra boundary
tests and the reference and adapter confirmations passed. Injecting an
early return at each exported binding failed all 364 selected witnesses.
There were 333 witnesses from existing suites and 31 supplementary ones.
No exported binding went unobserved. See [evidence.json](evidence.json)
for the exact commands, pins, comparison counts by input group and ABI witnesses.

## Independent audit follow-up on 9d7587d8

The review confirmed the ownership inventory and found a gap between
using the ABI and using its answer. Calling Cover::decode after
substituting a generation of 23 for 7 now has to produce a Cover with
generation 23. Similar checks change the loaded state, operation ID
and other results. The direct ABI tests still run separately.

I tried the reviewer's two Rust-body substitutions in a scratch copy.
The paired test failed with `col_cover_read, result discarded`. Keeping
the cover adapter intact and substituting only the origin decoder gave
`col_origin_decode, result discarded`. Omitting the first call failed
with `col_cover_read, binding bypassed`. These experiments used the same
Rust method tests and the same binding edits as the ordinary check.

The original binding traces also missed calls between K functions.
An additional copy of the emitted C records these calls during the
original suites. Its trap control identified 27 pinned witnesses.
It depends on the C entry signatures emitted by this compiler and
asserts a single match for each signature. The normal adapter pass
continues to use the compiler's original library. See
[the audit response](AUDIT-RESPONSE.md) for the four paired paths,
one CLI invocation and the scope of the successful-result changes.

The second mutation sample used seed 2. The first batches returned
unresolved faults. A closed search bound stalled on an unused array
slot in buffers and in tickets. The buffer run timed out. The ticket
rerun rejected the changed bound on a two-word index, so I stopped
the two stalled native test arms from the earlier copy. A fresh run
from the archive rejected all 40 faults across those two files with
no timeouts. The [second register](oracle/sample-audit.tsv) uses the
completed ticket run. The 580 draws share some descriptions with
the earlier sample. The two samples together have 1,582 distinct
file, line, class and substitution descriptions. Multiple tokens on
one line can share a description.

One damaged job case uses a 65,536-byte prefix. The length starts
with 00 01. If a failed point read resumes at offset zero, the second
byte becomes a search tag. The test requires untouched search slots
as well as rejection. Generating a byte literal keeps the large input
out of the Wasm stack. The fixture requires no Rust source.

In a separate release comparison using the new archive, the stock
and adapted acceptance binaries both returned 101 on the two known
ignored window schedules. The failure location, both values of the
settled anchor and both Credit steps matched the prior log. The
[release supplement](oracle/release-check.json) records the repeated
command. The broader ignored file-host suite and the isolated hourly
seed sweep remain historical results.

### Concurrent trace output

The first archive passed all 668 enabled instances, then stopped with
`ValueError: too many values to unpack (expected 3)` in skip.verify.
The real_file_acceptance child process and the interrupted writer
shared stderr. One trace line had two K_CALL prefixes and the next
had none. The Rust stderr lock only coordinated writers in one process.

The debug binding now formats each record into a 512-byte stack buffer
and submits it in a single write within the POSIX pipe atomicity bound.
The parser remains strict. A separate test compiled the same record
function and collected 500 lines from each of four processes on one
pipe. All 2,000 lines matched the four expected records and counts.

## Clean archive on compiler update 5

The shared compiler changed after the first archive run. The clean
repetition on 2ad7b7242 started and finished at compiler 91ed8193,
Rust reference fa6a2bcc and rustc 1.100.1. All 45,420 file hashes
matched before and after on macOS arm64. The subsequent merge of
port/exact3 left the crate and base snapshot 006 unchanged. The check
uses the installed compiler and Lean checker from the environment.

Lean approved 3,665 main sites on each target with 3,080 residual
checks, an increase of eight approvals. The portable buffers had 170
approvals and 219 residual checks per target. The native span owner
had 34 approvals and 18 residual checks. The write owner had 129
approvals and 98 residual checks.

The clean run matched 5,700 vectors and 20,000,000 generated inputs.
Optimized native, ASan/UBSan and Pilot agreed on 189 main tests,
six portable buffer tests and seven owner tests. Wasm passed 188 main
exports, six buffer and seven arena cases. The additional native case
comes from the vendor self-test. The gate rejected all 620 main, 11
owner and 19 buffer mutations. The separate automatic mutation samples
above were collected on update 4.

The 668 enabled Rust instances passed, with 64 ignored instances.
The runner detected all 364 early returns, all 11 typed substitutions
and all 27 internal entry traps. The two ignored release failures
matched in a further reference and adapter rerun on update 5.
The earlier full ignored results are retained with their original pins.

The isolated Wasm product in repro/product.lsrk now links. Node checked
46 input pairs against exact BigInt multiplication with zero on overflow.
The periods were zero, one, two, three, 7,919, 2^32, 2^63 and the largest
u64. Inputs included the last fitting index and its successor where
representable. The existing implementation using 32-bit halves still
passes. It required no change.
