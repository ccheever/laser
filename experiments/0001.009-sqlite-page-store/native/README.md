# Bounded native page-store probe

This is an experimental C++17 library with a separately compiled C11 host. It is
not Laser, SQLite, SQL, a compatible file format, or evidence of compiler-enforced
access safety. The prototype implements the bounded experiment in
[LLP 0001.009 §3](../../../llp/0001.009-sqlite-and-embedded-databases.rfc.md#3-first-experiment-and-acceptance-criteria).

Build without dependencies:

```sh
c++ -std=c++17 -O2 -DNDEBUG store.cpp page_store.cpp -o page_store
cc -std=c11 -c c_host.c -o c_host.o
c++ -std=c++17 -O2 store.cpp c_host.o -o c_host
cc -std=c11 -c rollback_regression.c -o rollback_regression.o
c++ -std=c++17 -O2 store.cpp rollback_regression.o -o rollback_regression
```

The harness belongs to the parent experiment. This directory adds no build or
repository check configuration. Compile objects/binaries into a temporary output
directory. The implementation target is the synchronous Linux POSIX subset;
local macOS smoke tests are additional evidence, not a portable durability claim.

## CLI

```sh
page_store --dir DIR --command init
page_store --dir DIR --command selftest
c_host DIR
page_store --dir DIR --command transact --trace transaction.jsonl
page_store --dir COPY_OF_INITIAL_DIR --command rollback
page_store --dir DIR --command inspect
page_store --dir DIR --command recover
```

`init` creates the directory if needed and opens both files with `O_EXCL`: it
refuses existing files instead of replacing them. A failed initialization can
leave absent, empty, or partial uninitialized files; it makes no atomic database
creation claim. Subsequent initialized transactions are the crash-test boundary.

The fixed initial fixture is keys 0–95, value `key*10+1`. `transact` inserts
96–159 with value `key*10+7` and replaces values for 0–15 with `key*10+9`.
`rollback` applies the same changes as `transact`, then explicitly rolls back;
it returns the initial 96 rows and emits no commit acknowledgement.
`inspect` and `recover` both run the production recovery path, validate the full
tree, and scan. `--seed N` is recorded but does not alter this fixed fixture.

`--style callback|scoped|direct` selects only the lending wrapper around shared
reservation, cache, validation, mutation, and split code. The scoped wrapper uses
a stack aggregate and destructor; callback invokes a synchronous function;
direct explicitly reserves and releases. The control deliberately shares dynamic
validation; it does not estimate the cost of eliminating those checks in a
statically proved implementation. `bench`/`--bench` opens a fresh copy of the
initial fixture, runs `transact`, performs 19,200 permuted lookups, scans, and
closes. `elapsed_ns` covers open through close. Observer JSON printing follows
timing; trace formatting, when enabled, is included. Compare styles with the
same trace setting, workload, compiler, and durability policy.

Every ordinary completion writes one JSON object. `ok` requires the requested
operation and first close to succeed. `error` and `cleanup_error` preserve both
outcomes. `cleanup_retry_error` describes a separate explicit retry after the
fault is disabled. `initial_resources` records ownership after the first close;
`resources` records the final outcome. A persistent error can refuse cleanup
without discarding its owner. The CLI demonstrates this, then disables its
injected fault and retries in the same process. A failed open closes descriptors without retrying recovery or modifying the
malformed journal; future reopen retains the on-disk recovery responsibility. Exit codes are 0 for
success, 1 for a reported library failure, and 2 for CLI/observer setup errors.

## Bounds and C embedding

Pages are 512 bytes, with at most 32 database pages and exactly three cache
slots. Page 0 is metadata, page 1 a root, and pages 2 onward are leaves. The root
has at most 30 children; each leaf holds at most 30 unsigned 64-bit key/value
pairs. Sequential inserts can reach the page bound before the theoretical
900-record maximum because splits leave half-full leaves. Duplicate keys update.
A full leaf splits while root, left child, and right child are simultaneously
reserved for exclusive access. Eviction writes dirty pages to the actual file
and later cache misses read them back; the snapshot never supplies cache reads.

The library makes two explicit fallible allocations at open: the store/cache
and a fixed 16,384-byte recovery reserve. There is no subsequent application heap
allocation, collection growth, fallback allocator, or callback allocation.
`malloc` metadata, libc/loader allocation, the trace `FILE`, CLI stack/output,
and the host's own allocations are outside these application counters. The core
uses bounded stack scratch, including decoded records during insertion.

`page_store.h` is usable from C11. Hosts serialize calls, retain no borrowed
pointers, do not copy live cursor ownership, and never unwind through callbacks.
No event loop, worker thread, or runtime initialization is required. Row callbacks
receive copied scalar values. Every connection operation attempted from a row
callback returns `REENTRY`; a callback's `NOT_FOUND` requests successful early
scan termination. A nonzero live pin/cursor count makes close return `BUSY` with
the same owner. Actual Linux `close` consumes a descriptor even when it reports
a delayed error; injected close errors are explicit pre-call refusals. Other
platform close-error semantics have not been established.

Retained cursors own a logical `last_key`, owner, and transaction serial. Every
next operation re-seeks the tree: inserts and splits within the same transaction
are visible, records inserted behind the last key are not revisited. Begin,
commit, and rollback invalidate prior cursor serials; a live cursor prevents
commit/rollback/close until released. Slots carry nonwrapping generations;
exhaustion refuses reuse. Cache and snapshot storage never grow or relocate.

Transaction states are 0 idle, 1 active, 2 poisoned (only rollback/close permitted), and 3
uncertain commit (close and reopen required). Expected failure returns a typed
error. In particular, after journal clearing starts, an error cannot promise an
old-state rollback: the empty journal may already be durable. The terminal state
forbids further operations and close releases without undoing the RAM snapshot.
That prevents a second crash from seeing unjournaled partial old/new bytes.
Before rollback performs any I/O, it discards all cached transaction pages and
enters state 2. Any restore or journal-clear failure keeps that state and the
original snapshot; reads, scans, writes, begin, cursor open, and commit refuse.
Only rollback or close can retry restoration. This prevents a read eviction or
commit from writing stale dirty transaction pages above a durable empty journal.

## Disk bytes and durability

All integers are explicitly little endian, without native structure layout.
Every page has FNV-1a-64 at byte 504 over bytes 0–503 (offset basis
14695981039346656037, multiplier 1099511628211, modulo 2^64). This is corruption
detection for fixtures, not adversarial authentication or a proof against hash
collisions. Reserved bytes must be zero.

- Metadata: `FPGSTORE` at 0, version u32 at 8 (=1), page count u32 at 12,
  record count u32 at 16, epoch u64 at 24.
- Root: type u16 at 0 (=2), child count u16 at 2; entries at 16, stride 16,
  containing maximum key u64, child page u32, reserved u32.
- Leaf: type u16 at 0 (=1), count u16 at 2, next-leaf u32 at 4;
  key/value u64 pairs at 16, stride 16. Keys are strictly increasing.
- Journal: 64-byte header followed by the complete old database. Header magic
  `FJNL0001` at 0, old byte length u64 at 8, old database FNV u64 at 16,
  header FNV u64 at 56 over bytes 0–55. Bytes 24–55 are zero.

One writer and truthful successful `fsync` are assumed. An initialized database
has both filenames durably created. No unlink/rename or fresh directory entry
publication is needed during a transaction. There are no interprocess locks:
concurrent writers or external file modification violate this experiment's
contract. Failed writes may change a prefix; failed sync can have completed all
effects. Reads must fill the requested length, or return `IO`. Short writes do
not retry as successful complete writes.

Begin reads the old file into the reserve, truncates the journal, writes its
body at offset 64, **syncs the body**, writes the header, then syncs the journal
again. Only then may cache eviction write database pages. This extra body barrier
prevents an independently persisted complete header from naming an incomplete
snapshot. Commit flushes dirty slots, writes metadata, truncates and syncs the
database, truncates the journal to zero, syncs the journal, and emits `ack`.
An acknowledged commit therefore requires durable new database bytes and a
durable empty journal. Unacknowledged commits may recover old or new.

Recovery treats an absent/incomplete/invalid header as unpublished, clears and
syncs it, and validates the database. A published header with invalid length,
reserved bytes, or snapshot checksum refuses with `FORMAT` and preserves it.
A valid journal restores all old bytes, truncates and syncs the database, then
clears and syncs the journal. Interrupted recovery uses this same path again.
Rollback similarly restores from the bounded reserve while the published journal
protects it. No cleanup path allocates. Actual files are mutated by the same
pager/recovery functions used in replay; the Python oracle supplies surviving
file images rather than an alternate implementation of the transaction.

## Faults, traces, and measurements

`--fault-kind alloc|io --fault-at N [--persistent]` counts boundaries of the chosen
kind from 1. Zero counts without injecting. The two allocation site names are
`store-allocate` and `recovery-reserve-allocate`. I/O sites appear on every trace
event, including successful calls: opens, fstat, reads, writes, truncate, sync,
and close. The selected fault record reports count, triggered count, and site.
Allocation failures and I/O failures return errors, never intentionally abort.
Injected writes perform half the requested bytes then report `IO`; injected
syncs call the actual `fsync` and return `IO` after its effects. Other injected
I/O failures happen before the call. Faults apply during recovery and cleanup.

`--trace PATH` emits flushed JSONL events with sequence, operation, file, site,
`ok`, `offset`, `length`, `data` (exact actual write bytes as hex), `applied`, and
error. A write's length is actual bytes, including a short failed write.
`truncate` length is the target; `applied` distinguishes a pre-call refusal.
A sync's `applied:true` means actual fsync succeeded even if `ok:false` reports
uncertainty. An open's length holds flags. `ack` follows durable commit marker
publication. Observer trace allocation and work are separate from application
allocation counts. `--crash-at N` exits immediately with 86 after flushed event N,
without cleanup. `--stop-after N` raises SIGSTOP there, allowing a supervisor to
SIGKILL the recorded child PID. These are process-death seams; power loss is
modeled independently from the emitted byte effects and sync ordering.

Metrics count operations including cleanup and recovery. `access_payload_copies`
counts access-induced page clones and is zero: all three wrappers lend cache
storage. `algorithm_record_copy_bytes` separately counts materializing decoded
key/value scratch during insertion; root entry shifts and scalar row delivery
also move bytes. `journal_copy_bytes` counts attempted old-file snapshot writes;
`recovery_copy_bytes` counts attempted restores. These labels do not claim zero
payload copying overall. Partial writes may make attempted copy counts exceed
actual `write_bytes`. Peak allocation counts exclude stack and allocator metadata. `max_rss` comes
from `getrusage(RUSAGE_SELF)`: `max_rss_unit` is `KiB` on Linux and `bytes`
on macOS, and includes process/libc/observer costs.

`selftest`/`--selftest` expects 16 passes on the initial fixture: atomic duplicate
writer rejection, pinned close ownership, released and evicted token rejection,
partial-acquisition unwind and pin accounting, cursor close ownership, callback
reentry, logical cursor reseek after split, transaction invalidation, rollback,
u64 maximum roundtrip, and bounded capacity exhaustion followed by rollback.
`--bug alias` and `--bug stale-slot` deliberately disable access guards and must
make that test fail. `--bug missing-journal-sync` and `--bug missing-db-sync`
remove the named persistence barrier in the same pager;
`--bug rollback-after-uncertain-clear` deliberately undoes after an uncertain
commit marker, preserving the second-crash counterexample. The independent
replay runs its journal-clear-sync failure trace as well. For the barrier controls, independent replay must
reject their durability behavior. These controls do not run in normal mode.

Local smoke: clean warning-enabled compilation; 16 access/transaction checks;
separately compiled C host including uncertain-commit rollback refusal, close, and reopen; all 2 allocation and 47 I/O transaction boundaries
failed once and persistently (194 runs), followed by recovery to exactly old or
new and zero final allocations/descriptors. These are preliminary host checks;
the parent report records the independent remote campaign and sanitizers.
All smoke children ran in the foreground and exited; recorded sample process
PIDs were 17617 (init), 17634 (selftest), 17635 (C host), 17972/17975 (controls).
No process-name killing or background service is used.

The first remote campaign found that a 511-byte database returned `IO` from the
metadata read before its invalid length was classified. Open now validates the
fstat length before reading metadata, so bounded/non-page-aligned file lengths
return `FORMAT`; a failed or short read of a valid-size file still returns `IO`.
The parent report preserves that failed run and the repaired rerun.

Independent review of the second remote candidate reproduced a rollback defect:
with baseline 96 rows, updates to keys 0/30/60, and an after-effect error at
rollback's journal-clear-sync, the connection stayed active and a later commit
could acknowledge values `[1,309,609]` at those keys. The repair discards cache
contents and blocks ordinary operations before restoration starts. The C host
regression now fails each of the five rollback I/O boundaries once and
persistently, verifies refusal and retained close ownership, disables the fault,
retries rollback, then closes/reopens and checks original values `[1,301,601]`.
The parent report preserves the review, reproduction, and third-candidate rerun.

`rollback_regression COPY_OF_INITIAL_DIR` is the same tiny C program to compile
against the preserved second candidate and the repaired third candidate. It
prints the injected rollback result, transaction state, attempted commit/read,
retry, and reopened keys 0/30/60. The old candidate reports state 1, successful
commit/read, and mixed values `[1,309,609]`; the repaired candidate reports
state 2, `STATE` for commit/read, successful rollback retry, and `[1,301,601]`.
Its nonzero exit on the old candidate is the intended negative-control result.
Local repaired checks: the C host passed all 10 rollback-boundary cases, the
standalone regression passed, and allocation sites 1–2 plus rollback-command
I/O sites 1–43 failed once and persistently (90 runs), always reopening the
original 96 rows with zero final resources. Probe PIDs 69205, 69213–69216,
and 69235 completed in the foreground.
