# SQLite-like page-store results

Date: 2026-10-21. Requested by ccheever; implemented and run by Codex.
Proposal: [LLP 0001.009](../../llp/0001.009-sqlite-and-embedded-databases.rfc.md).

The bounded native experiment passed after one measured corrective revision.
It supports explicit page reservations, logical cursors, fallible ownership,
and a distinct uncertain-commit state as useful library contracts. It does
**not** establish Laser compiler safety, a reason to prefer scoped aggregates
over callbacks, or readiness for a SQLite replacement.

## What ran

The [plan](PLAN.md) fixed the correctness requirements and a 1.25× latency budget
before comparison. The [native implementation](native/README.md) is C++17 with
a separately compiled C11 caller: 512-byte pages, three cache slots, a bounded
two-level B+tree, retained logical cursors, and a complete before-image rollback
journal. The initial database has 96 rows and eight pages. One transaction
adds 64 rows and updates 16; the cache actually evicts pages and the tree splits.
The reserved recovery buffer holds up to the whole bounded database, although
cache misses always read the file, never that snapshot.

The [independent oracle](oracle/README.md) decodes every page without using the
native decoder and compares rows with Python's SQLite transaction fixture.
It reconstructs crash images from the actual native I/O trace and invokes the
same native recovery implementation on those bytes. Final fully retained model
images must equal the real files, and trace structure is checked separately.
This is trace replay plus native recovery, not a Laser storage-capability backend.

Runs used Hetzner `expo-build-1000` / `expose-builder-pixel`, Linux/ext4,
Clang 18.1.3, and Python 3.12.3. The final run began at 07:30:13 UTC and finished
at 07:30:25 UTC. The shared 96-CPU host's one-minute load was 23.39 before and
22.12 after. [Metadata](raw/hetzner-2/metadata.json) records commands, PIDs,
toolchain, source hashes, executable hashes, and unchanged sources during the run.
Both the [failed run](raw/hetzner-1/campaign/observations.json) and
[final run](raw/hetzner-2/campaign/observations.json) are retained with source archives.

## Correctness and negative controls

| Probe | Final observation |
|---|---|
| Baseline and trace/model consistency | Three logical baselines and three trace/byte consistency checks passed |
| Transaction power images | 182 distinct images from 2,244 declared schedules across all 49 trace prefixes passed |
| Interrupted recovery | 22 distinct images from 197 schedules across all 31 recovery prefixes passed; recovery starts from changed database bytes and a valid old journal |
| Allocation and I/O errors | 246 once/persistent injections passed: two allocation boundaries per init/transaction/recovery, and 40/47/30 I/O boundaries respectively |
| Errors combined with crash images | 486 terminal lost/all/reverse images passed; 26 after-effect sync errors were observed |
| Uncertain journal clear | Another 182 images each after once and persistent clear-sync errors passed, covering every prefix of those error/cleanup traces |
| Real process death | 24 transaction/recovery boundaries passed after SIGSTOP, SIGKILL of the recorded PID, and reopen |
| Malformed bytes | 32 fixtures passed in optimized execution and again under ASan/UBSan |
| Access and lifecycle | 16 native self-checks passed, repeated under sanitizers; includes split, eviction, stale slot, cursor, partial reservation unwind, capacity, and maximum integers |
| C host | Reentry refusal, close retaining its owner, uncertain commit, rollback refusal, close, and reopen passed under ASan/UBSan |

The fault denominator is reached invocation boundaries in these finite fixtures,
not every possible path through a database. The two allocation sites reserve
the store/cache and recovery backing; this is not a general growing-heap OOM
experiment. Sixty-four failed bootstrap cases recreated their isolated test
files before retrying initialization. Atomic database creation and same-file
repair of incomplete initialization are explicitly unclaimed; those original
bytes are retained in `bootstrap-states.jsonl.gz`.

All **five** defect controls were detected. Missing journal publication sync
produced 121 rejected images; missing database sync produced 121; restoring an
old snapshot after uncertain journal clearing produced 19. Removing alias or
stale-slot validation failed the native checks. These counts are counterexamples
within each mutant's corpus, not independent production failures. Exact inputs
and first durability witnesses are retained under the final campaign directory.
The campaign launched 2,440 native children; command/PID/exit records and all
schedule-to-image mappings are compressed JSONL alongside the observations.

## Matched native cost

Each timed run starts from the same bytes, opens, executes one durable transaction,
performs 19,200 permuted lookups, scans, and closes. Five repetitions per style
rotate order. All styles share the algorithm, dynamic reservation checks,
validation, and durability; their difference is the lending wrapper. The direct
control is the same native library with explicit acquire/release, not a separately
optimized SQLite or Laser implementation.

| Style | Median | Range | Ratio to direct |
|---|---:|---:|---:|
| Direct native control | 28.509 ms | 28.420–29.407 ms | 1.000 |
| Callback | 28.581 ms | 28.124–29.255 ms | 1.003 |
| Scoped aggregate | 28.428 ms | 28.088–29.088 ms | 0.997 |

Both met the predeclared 1.25× budget. The small differences are within these
ranges; this run supplies no meaningful speed preference. Syscalls and validation
are part of the workload and can mask wrapper differences. It does not measure
the cost of proving reservations static or of enforcing Laser escape rules.

[Raw measurements](raw/hetzner-2/benchmark.json) show identical counters across
all 15 runs: two explicit allocations totaling/peaking at **18,104 bytes**, zero
retained allocations or descriptors after close, four splits, 19,214 evictions,
39,046 page lookups, and four syncs. There were zero **access-induced full-page
copies**, but 24,544 bytes of decoded-record scratch copying and 4,096 bytes of
journal snapshot copying. Cache reads, journal bytes, output scalars, and stack
scratch are not magically zero-copy.

The optimized CLI executable was 44,696 bytes and compiled/linked in 0.565 s;
the sanitizer build took 1.267 s. These are dynamic executable sizes, not a
self-contained Laser runtime. `ru_maxrss` reported 18,432 KiB per benchmark child
under the Python launcher; this process high-water observation is not an isolated
embedded-library footprint. Explicit allocation counts exclude loader/libc,
observer infrastructure, host allocations, and stack storage. The entire native
core is manually trusted C++ pointer/byte code; no Laser `unsafe` area was measured.

## Repairs and what they mean

Before measurement, source inspection found two protocol mistakes. Publishing
a journal header without first syncing its body could expose a valid header
with an incomplete body. The corrected protocol syncs the body, publishes and
syncs the header, writes and syncs database pages, then clears and syncs the
journal before acknowledgement.

More consequentially, a clear-sync error can occur after its persistence effects.
Automatically restoring the old RAM snapshot during close would then write
unjournaled undo into the database. The corrected connection enters a terminal
uncertain-commit state: rollback and further operations refuse; close releases
resources and reopen resolves the stored journal. The corresponding deliberately
broken variant reproduces this risk in 19 modeled images. A failed open closes
its acquired resources without attempting another recovery mutation.

The independent model also needed two premeasurement repairs: empty persisted
write fragments must not extend files, and yielded image dictionaries must not
alias later durable-state mutations. Model self-checks and byte consistency
checks preserve those distinctions.

The first measured campaign failed only `short-db` in both native and sanitizer
runs: a 511-byte file reached a metadata read and returned `IO`, rather than the
declared `FORMAT`. The [repair](raw/hetzner-2/repair.patch) validates file length
before reading. The oracle was unchanged, and the full second campaign passed.
No performance threshold or expected result was widened. This was one measured
repair/re-run, not a controlled comparison of agent productivity across languages.

<a id="consequences-for-the-fire-drafts"></a>

## Consequences for the Laser drafts

Keep transactions, byte formats, page caches, and durability protocols in libraries.
The evidence strengthens the need for visible reservations, accountable refusal,
and distinct active/failed/uncertain transaction outcomes. Cleanup cannot promise
rollback after a possibly durable commit marker. It also shows a callback shape
can execute this bounded split/cursor workload at matched native cost; this run
does not earn additional language syntax on performance grounds.

Carry the [Laser acceptance cases](FIRE-CASES.md) forward: reject escaping page
views, preserve reservations across callbacks/foreign entry, propagate failure
effects, and compare actual compiled behavior. The host prototype cannot show
that Laser's proposed checker can express or enforce these rules. Full SQLite
SQL/API/file compatibility, arbitrary-depth trees, page-granular journals, WAL,
multiple writers/process locks, retained foreign buffers, native threading,
and physical power-loss qualification remain untested. The persistence model
samples named tears/reorders; it is neither exhaustive nor a device contract.

## Reproduce and review

On the assigned Linux environment with Clang and Python installed:

```sh
python3 experiments/0001.009-sqlite-page-store/run.py --output /new/isolated/output
```

The runner refuses an existing output directory, records processes, builds both
variants, runs the independent campaign, and only then measures the matched
styles. It adds no CI gate. Reviews cover a frozen source/evidence packet;
their actual responses and dispositions are recorded separately under
`llp/reviews/`. Draft design status is unchanged by this experiment.
