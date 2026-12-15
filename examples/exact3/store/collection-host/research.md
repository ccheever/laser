# Collection host study

## Evidence by unit

| Unit | Three-build checks | Rejected mutations | Lean approved | Residual |
|---|---:|---:|---:|---:|
| Build admission | 2 | 2 | 366 | 482 |
| Queue including price | 22 | 20 | 64 | 27 |
| Price in isolation | 1 | 5 | 6 | 4 |
| Source and view | 5 | 12 | 833 | 970 |
| Worker controls | 3 | 12 | 87 | 20 |

The units overlap. A residual site retains its runtime check. The
three builds are optimized native, forced ASan/UBSan and Pilot.
The 24 price inputs, 19 queue traces, 34 packet observations and
64 worker observations are committed in oracle/. Node ran the eight
source, view and worker checks as freestanding Wasm. Ten original
queue tests also passed via the native K owner. Stock Rust passed
16 cases and one separately invoked descriptor test. Both Rust seed
tests directly compile Rust edits. The K mutations are independent.
The workspace has no dependent for a rung 3 run.

## Pricing

Use one 128-entry input, alternating which optimized implementation goes
first over eight pairs of 200,000 calls. Compare both lengths and status
via a checksum. The input is already flat. Neither kernel allocates.
The adapter cost of flattening an arbitrary iterator is outside the trial.
Both use release arithmetic at 64 bits, including wrap for synthetic
lengths. The portable interface limits slice lengths to u32. The two
invalid slice shapes have K-only refusal checks.

Initial run from `./check.sh bench` on the shared machine follows.
The median of the eight totals was 6.103 ms for Rust and 4.640 ms
for K. VmHWM covers the combined benchmark process. These measurements
apply only to the pricing kernel on this input.

```
price128 rust_ns k_ns checksum
0 6104422 4769447 26046800000
1 6133796 4659111 26046800000
2 5973886 4597639 26046800000
3 6135539 4620723 26046800000
4 6122630 4756707 26046800000
5 6100896 4789486 26046800000
6 6018412 4572089 26046800000
7 6089340 4571829 26046800000
VmHWM:	    2232 kB
```

## Queue

The Rust recorder imports the test file with the queue type redirected to
a recorder delegating to the unmodified crate. It records all calls,
including debt arguments, packet sizes, request digests, reply values and
step tickets. Consecutive zero-filled requests use a count and an implied
zero suffix. The integrated adapter passes the original full byte vectors.
The six seeded streams also exercise nonzero bytes, refusals and settle.
Rust retains the opaque generic reply value at K's request. Neither a
Rust deque nor the original scheduler is used by the adapter.

The 19 traces cover 633 steps and 1,423 calls. The initial private budget
test exposed a Pilot/native difference on inline pushes. A 4 KiB input
forces exhaustion on both, testing rollback before further publication.
A rejected partial push can leave reusable space in the arena. The owner
releases high-water storage at destruction. No claim about native Wasm
owner availability, OOM parity or Rust allocator behavior follows.

## Source, page and view

The unmodified Rust packet oracle supplies the catalog, descriptor
diagnostic, reply bytes, bad requests and a correlated lease trace.
The local catalog is a counted K constant. The sibling port supplies
schema checks, packet readers, UTF-8 validation and projections. A
failed structural decode never reads a head. A semantic failure retains
the decoded identity for a repeated delivery. A probe cannot publish a
commit. Oversize pricing takes precedence over engine failure.

The refreshed exact-collection snapshot lacks engine operations. ch_source,
ch_apply, ch_view and ch_packet form the local command interface for
the absent engine. The integration harness drives the real dependency.
The adapter marshals its typed records using Rust Wire and retains
bare lookup and coverage conversion and remedy translation. The engine owns
persistence, receipt generation, movement and repair. Five unedited
native source tests and six schedule streams passed. The schedule
harness checks raw answers against the native reference and uses its
consumer for the displayed window. The quiet step checks the empty
arrival queue. This does not execute the JavaScript frame or OPFS.
The stock comparison compiles the original Wasm-gated modules with
their cfg enabled for a native memory store. That is a host test.

| Reference schedule | Steps matched per path |
|---|---:|
| generated descriptor edits | 55 |
| pages and marks | 322 |
| window and credit 260 | 333 |
| window and credit 2080 | 333 |
| ticket handover | 43 |
| view handover | 46 |
| Total | 1,132 |

## Worker and dependencies

The five vendored snapshots come from Laser 4c2a6677. Only the
collection API files in oracle/order enter the source build. The new
plain-record sibling import cannot carry the private queue state,
arena parameters or the vendor cursor calls. The units use fixed joins.
The local linked FIFO, word free list and zero-fill representation
replace VecDeque and Vec ownership. The base snapshot does not supply
this combined queue. The request storage and scheduling pattern follows
directory.lsrk and layout_graph.lsrk. Neither original was changed.

The local command interface substitutes for the missing collection
engine and web-host session. ch_open, ch_commit, ch_take_commit,
ch_service, ch_poll and ch_grant consume session outcomes. The host
must perform the actual operation and retain or release the opaque
payload named by K. The worker tests exercise the portable state in
isolation. They do not establish end-to-end ordering in a live worker.
The worker bridge still needs the file imports, raw pointer and session
lifetime, browser event delivery and a persistent Wasm queue. The native
owner is unavailable with the Wasm target.

The worker oracle instantiates both stock release Wasm binaries in
Node. File imports throw on use. It records 26 template lookups and
38 closed-session requests. The K checks compare the header, admission,
closed response and result metadata. Private state checks cover the
refresh flag, one-shot receipt, early held transfer, charge, grant
handover, preparation errors, reclaim and uncertainty. The closed
test injects the store error after admission. The native queue traces
independently check scheduling. A direct three-build packet test also
covers commit failure, deferred probes, bad repeats and trailing data.
On the integrated path the adapter uses Wire to marshal typed engine
values. K validates and frames the record replies. Lookup and coverage
still use Rust's bare Wire representation. Rust translates diagnostic
codes and external engine remedies.

## Build admission

The standalone build checks the published catalog before producing the
libraries. The gate uses the catalog's own final binding. Its separate
join in oracle/admission.order includes the vendored diagnostic renderer
without adding those tables to the Wasm worker. K returns the ordered
Cargo directives and formats the rejection. The outer tool owns I/O.
Changing the binding to 999 prevents admission. A second test compares
code 110 and the full diagnostic, including the build prefix, to the
Rust oracle. A truncated prefix fails that comparison.

## Misses and friction

The first rustc invocation reported E0514, an incompatible rlib.
Resolve the toolchain from the Rust checkout. The first three-build
queue attempt reported 19/20, with test_ch_private returning true in
Pilot and false in both native builds. A one-row probe reproduced
the inline arena budget mismatch. The direct field index store
`nodes[list.ticket].next=p` was rejected as an invalid assignment
target. A local index works. The first directive comparison kept
a slice loan live across the next write, rejected with LSR1003.
Scope each comparison inside its own block. The compiler refused
`--owner ChQueue --target=wasm32` with `--target requires standalone
check, verify, build or native test`. The lane blocker report includes
minimal examples. No compiler or dependency source was patched.
