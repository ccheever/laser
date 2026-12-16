# Inventory experiments

Use Cargo input recognition as the baseline. Each of six alternating pairs
times one million filename classifications with identical borrowed UTF-8
inputs and a checked match count. Measure elapsed nanoseconds including
the generated binding. Neither classifier allocates or needs heap scratch.
The path generator compares under, input and validation with Rust before
timing. Retain the raw pairs. This measures a predicate, not a gate run.
Initial run in oracle/bench.csv took 53–118 ms for K and 23–50 ms for Rust. K validates UTF-8. Rust receives a str. Two longer-prefix traps were corrected with a guard. All 87 vectors then passed in each arm.

The 16-word base reader supplies decoded offsets. K stores keys once
and resolves every dependency against the sorted keys. A query borrows
an immutable graph and starts with fresh seen bits. This costs linear
space and potentially quadratic comparisons. Publication waits for a
complete projection. The pinned Rust character table generator supplies
the Unicode debug-escape ranges. First comparison covered 31 lock vectors.

K now issues Git, stat, read, Cargo and canonicalization requests and
compares before and after images. One- and eight-lock fixtures each
ran at one and two attempts per lock. Injected completions exercise
an unexpected rewrite, spawn error, stderr replacement, quote escaping,
Git failure, read failure, stale completion and cancellation. The current
append-only slab keeps old lock images until job release. Peak memory
can exceed Rust's one-image-at-a-time algorithm. Rust still constructs
the serde_json result object from K fields.

Snapshot 007 supplies SHA-256. K frames each digest part and implements
absent-input fingerprinting and path component order. The build fixture
includes an ignored build.rs and an ordering inversion between a/b
and a.z. Work owns the tree index, while Rust supplies growable memory
and calls the process module. The selection helper exercises wrapping
arithmetic in a serialized loan. It cannot provide concurrent AtomicU64.

## Git and cache boundaries

The Git inventory harness uses the crate's Repo and immutable objects.
The blob parser preserves the original acceptance of a non-newline
trailer and extra header tokens. A length outside the batch is refused
without overflowing. Rust still owns the map, lazy cells, batch process,
symlink canonicalization and directory walk. The cache projection tests
use the original serde_json visitor's error text. They check the copied
message, cursor-based position and distinction from no file. They cannot
establish an independent schema decoder. A write trace exercises a first
failure preserved through a second close error and successful rename
racing cancellation.

## Mutation record

The sampled kmutate runs in oracle/kmutate.tsv are historical discovery
runs, not reused verification counts. Use kmutate FILE.lsrk --root .
--run 'bash check.sh fault' with LO_TYPES set to the absolute frozen
types path for the disposable copy. The first paths run used 40 samples.
Lock and project used 6 each. Other modules used 8 with LO_FAULT set to
the module stem. The check replays individual changed functions on the
path from a specific test to that function in one test program. It
requires each named mutant to fail and every original test to pass.
The trailing slash equivalence is in mutation-survivors.tsv. The Unicode
constant is compared with the pinned Rust generator rather than mutated
as executable logic.

The million-input lock generator produced 500,803 accepted projections.
Each trial compares the exact Option<String> with the original lock.rs
via a separate Cargo example. It exercises package arrays, names, versions,
dependency ambiguity, escapes, malformed truncations and trailing comments.
It does not cover every TOML representation serde accepts. An initial
status guard mutant returned the same 4 that the malformed fixture expected.
Changing the malformed tag to 5 distinguished a missing check.

## Integrated experiment

K now owns the build directory stack, sorted input list, path and length
framing, hash and Cargo directives. The check compares the emitted bytes
against the stock build script on the actual crate. Build input and
lockfile jobs keep a contiguous message until release. This uses u32
addressing for aggregate storage and cannot represent every input
Rust can stream. A non-UTF-8 build name produces a refusal where Rust
would hash a lossy spelling. A link target is compared as bytes during
snapshot cleanup, so component-equivalent spellings can cause a rewrite.

For a tree walk K parses the Work listing and creates an ordered index.
K checks the canonical target against the root and tracked names, drives
individual snapshot paths, selects pending blobs in first-occurrence
order and emits the Git batch arguments. The prefetch scratch table uses
linear probing and compares fingerprints on collisions. The host still
keeps the input map, lazy cells and directory recursion, translates
filesystem metadata, owns the temporary directory and runs processes
with their deadlines. The harness explicitly links the generated ABI.
The process visitor and K inventory operations have yet to run together
in the main graph.

The test overlay now calls the K cache job for reads and writes and
uses K to format diagnostics for invalid paths, TOML schema errors,
IO failures and corrupt JSON. A typed write begins serialization after
opening a temporary and retains the original error through cleanup.
Rust still supplies consumer-specific visitors. A status projection
also supplies the path and message spans requested by process. The
line and column values use byte offsets. The lock graph does not mimic
the Rust unwrap panic when name and version make an all-whitespace key.
Do not infer arbitrary serde equivalence from the generated comparisons.
No inventory path uses the piece table directly. The shared process
interface is still supplied by the Rust process owner in the overlay.

The Rust work-law real-repository comparison is normally ignored. For
each executable the driver temporarily replaces its build workspace
with a freshly indexed pinned checkout and restores it afterwards.
This exercises the test's legacy read-and-hash loop, including the
adapted digest. It does not measure the new Git inventory walk. Both
runs visited 16,067 files and hashed 222,746,995 bytes. Cargo once
reused a stock binary compiled with an earlier CARGO_MANIFEST_DIR.
Touching the disposable copy of lib.rs before the stock build made the
compiled root match the indexed workspace. The Rust test files and
the reference tree stay unchanged.

## Cost and evidence limits

The benchmark input slice is ten static strings. Both timed paths
have zero heap bytes of per-call scratch by construction. The generator
allocates strings outside the timed interval. No peak RSS or end-to-end
inventory speedup is claimed. K was slower in all six pairs. The
prefetch planner uses two index arrays plus object-list bytes. The
graph adapter can reserve sixteen event words per input byte.

The historical sample comprises 148 injected changes across successive
revisions, with 32 initial survivors. This records discovery, including
repeat samples of lockfiles. It is separate from the named regression
mutations in evidence.json. One equivalent trailing-slash mutation is
documented. The rest informed targeted checks. The bypass experiment
disables one generated entry at a time in the added contract. It does
not prove each unmodified Rust case calls each entry. Nor do the three
replay builds cover every integrated case. For that reason the three
Rust test files have the conservative rung 1 even though their cases
run in the native overlay. The selection helper defines atomic methods
and contains no test cases of its own.

The lead's ledger still duplicates ten rows and the common graph needs
digest staging. Reproducing the joined base_Decimal conflict without
inventory isolates a second integration issue. See NOTES.md. Cargo
metadata found no dependent of exact-loop in the pinned workspace.

## Before the follow-up

On compiler 3214567e the 179 Rust vectors and 31 additional tests
passed under native O3, sanitizers and Pilot. The Wasm driver compared
133 vectors. Native and Wasm each recorded 1,453 Lean approvals and
1,238 residual checks. Both million-input comparisons agreed. All 73
named mutations were rejected. The stock and adapted runs each passed
six lock tests, seven work-law tests, three CLI tests and the build-key
test. The contract failed on each of 17 disabled bindings. The original
and adapted build scripts emitted identical directives on the pin.

## Update 7 follow-up, tree

Before editing, reran the group from 337b31ed2a on 3214567e. It reproduced
210 tests per arm and 73 named refusals. The new input index uses pages
of eight imported LoSpan rows and binary search. The Rust client keeps
the borrowable payloads at K-provided ranks. K now issues open, next,
postorder prune and close, including reverse-order unwinding after an
error or cancellation. The old recursive Rust walk is gone. The outer
Rust API still returns a borrowed slice tied to an Input and uses a
OnceLock to keep it alive across later reads.

The first tree checkpoint passed 216 tests per arm and refused 82
named mutations. The new million-case comparisons cover input index
operations, batch blobs, tree entries and dirty stat fields. The
generator extracts the parsing blocks from the pinned Rust source
and supplies the metadata and process output, with no external Git
calls for the generated cases. The controls now distinguish each step
operation and corrupt a successful return in addition to skipping the
binding. A handler that ignores K and returns a stock value would
survive this second fault and fail the control check. The historical
kmutate.tsv entries are discovery logs only. sweeps.json records the
new isolated samples with compiler and input digests. No cached
mutation count contributes to the named tests.

## Work checkpoint

The sorted listing table and each update of the twelve debug counters
now run in K. The Rust update closures select fields through AddAssign.
On checked overflow the adapter asks the Rust build to apply its own
overflow policy before retrying with wrapping arithmetic. Extracting
the original add method and comparing four debug/overflow profiles
gave 16 matches each. The whole check passed 219 tests per arm, 86
named faults and the stock and adapted suites including the indexed
repository. The eight sampled work mutations were refused after adding
the malformed lookup test.

## Lockfiles checkpoint

K now emits the keys, nesting and typed values of the JSON report and
renders the UTF-8 failure message. Rust materializes the public Value.
The million generated listings include duplicates, arbitrary first bytes,
truncated UTF-8 and changed lock images. The harness extracts the original
ordering and reporting blocks, supplying deterministic command replies.
The new guard tests kill faults that skipped completion checks or allowed
an invalid report stage.

Passed 224 tests per arm including 179 Rust vectors. Lean approved
1,592 checks with 1,329 residual on each target. Wasm replayed 133 cases.
Both stock and adapted runs passed 17 selected tests. The check rejected
94 named mutations and 26 controls each for skipped and corrupted calls.
Paths, locks, listings and the four tree comparisons ran at one million each.

## Lib checkpoint

The cache machine now chooses when to call the typed read visitor and
distinguishes a missing file, an IO failure and corrupt JSON. The new
file comparison uses the original Rust read_json and write_json bodies
and the actual overlay methods. Consumer schemas still use serde.

Passed 225 tests per arm including 179 Rust vectors. Lean approved
1,605 checks with 1,342 residual on each target. Wasm replayed 133 cases.
Both stock and adapted runs passed 17 selected tests. The check rejected
96 named mutations and 26 controls each for skipped and corrupted calls.
Paths, locks, listings and the four tree comparisons ran at one million each.
The typed cache comparison matched on 130 reads.

## Graph checkpoint

K finds the lower bound in sorted keys and stops at the end of the
dependency prefix range. Queries on whitespace-only keys now reproduce
the unwrap failure on the Rust side. Short key storage has its own guard
test after one projection fault survived. The comparison still runs
against lock.rs without edits.

Passed 228 tests per arm including 179 Rust vectors. Lean approved
1,607 checks with 1,352 residual on each target. Wasm replayed 133 cases.
Both stock and adapted runs passed 17 selected tests. The check rejected
99 named mutations and 26 controls each for skipped and corrupted calls.
Paths, locks, listings and the four tree comparisons ran at one million each.
The typed cache comparison matched on 130 reads.

## Build checkpoint

Raw directory entry bytes determine ordering and filesystem access.
K computes the lossy name size before projecting replacement characters
into the hash framing. Both build programs also ran on a temporary crate
with invalid, truncated and valid UTF-8 names. The isolated sweep exposed
missing cases for bad directory tags and insufficient growth replies.

Passed 230 tests per arm including 179 Rust vectors. Lean approved
1,607 checks with 1,357 residual on each target. Wasm replayed 133 cases.
Both stock and adapted runs passed 17 selected tests. The check rejected
103 named mutations and 26 controls each for skipped and corrupted calls.
Paths, locks, listings and the four tree comparisons ran at one million each.
The typed cache comparison matched on 130 reads. The build fixture used 7 filenames.

## Selection checkpoint

K issues one load per field or one initial load followed by as many
compare-exchanges as needed. Failed exchanges return the newly observed
word for K to retry. The six platform cells remain in the adapter. Each
field was updated a million times against the original helper. Three
threads also added to one shared counter. The snapshot after joining
matched. A rejected 23-word state loan left every word unchanged.

Passed 235 tests per arm including 179 Rust vectors. Lean approved
1,646 checks with 1,370 residual on each target. Wasm replayed 133 cases.
Both stock and adapted runs passed 17 selected tests. The check rejected
108 named mutations and 27 controls each for skipped and corrupted calls.
Paths, locks, listings and the four tree comparisons ran at one million each.
The typed cache comparison matched on 130 reads. The build fixture used 7 filenames.

## Verification after the seven checkpoints

The second negative control changes the return after a real K call.
The test-only stock module then substitutes the original implementation
of every public case using that entry. Stock runs must still give the
original answers with the same fault enabled. A missed or ignored call
in the adapted implementation fails this distinction. Substitution is
by the Rust API case, so one inventory case keeps its Work, Inputs and
snapshot together. The test trace in evidence.json identifies the exact
cases reached by each label. The extra tracked predicate is an inline
test of the Rust prefix condition. It has no separate Rust public API.
The build script substitution uses the compiled original program.

The stock copy changes visibility of the private lib helpers and resolves
the Work type relative to the stock tree. It only exists in a disposable
test overlay. An early version of the control re-entered the adapted
capture method through gate::tree_id. For the just-committed fixture we
now obtain the same Git tree directly on the stock branch.

The first 148 kmutate samples are the historical discovery series.
The following 80 are eight isolated trials per new or edited K module
on 3214567e. The source, replay, selection scripts and dependencies at
sampling time are fingerprinted in oracle/sweeps.json. These measurements
do not provide a cached pass after a script or dependency changes.
The named regression tests always execute on the current joined source.
During iteration, the listing guard, invalid report stage, inactive
step, bad projection offsets, malformed directory, short grow reply and
selection state errors all needed additional tests. Each final sample
rejected all eight faults. The exact counts for each full check are
in its commit's evidence.json.

All six source or build rows still marked partial have a specific owner
or capacity limit. The current build hash aggregates all paths and input
frames, the TOML reader uses a contiguous event array and the lock job
retains a single byte store. These are size limits even on native hosts.
The public Input byte slice still borrows from Rust storage. Callers
supply Work updates and the generic JSON schema code. The only promoted
row is the 32-line test helper. The platform atomics are the host seam
and the original Rust implementation is still the differential oracle.

## Audit follow-up

Fixed controls and the first clean rerun are recorded in e36d5a432d.
The new tree comparison exercises the same Rust Path::strip_prefix used
by the public helper. On the first 10,000 generated inputs there were
4,011 successes and 5,989 errors, all matching. Linux canonicalize
produces a normalized absolute path. Only the original root needs a
component scan. Non-UTF-8 bytes in the skipped prefix are legal, so
validation runs on the suffix. The direct helper sizes output before
the caller publishes a path or a diagnostic.

The selection sample verified by the reviewer at 31a620780c remains
unchanged. Its older harness hashes are preserved in oracle/sweeps.json.
The live mutation program still runs every named selection fault. The
new samples are appended to oracle/kmutate.tsv. No timeout or earlier
sample is credited toward the named mutation total.

After the link change, the full group check passed 241 tests per
arm including 179 Rust vectors. Native and Wasm each recorded 1,661
Lean approvals and 1,382 residual checks. Wasm replayed 133 cases.
All 118 named mutations failed. The 28 required labels each failed both
negative controls. The generated link comparison matched Rust on
394,737 successful results and 605,263 errors. The partial tree
row still includes Rust-owned Input values, stable byte loans, dirty
and link maps and some diagnostics.
