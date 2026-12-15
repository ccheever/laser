# Collection host study

## Pricing

Use one 128-entry input, alternating which optimized implementation goes
first over eight pairs of 200,000 calls. Compare both lengths and status
via a checksum. The input is already flat. Neither kernel allocates.
The adapter cost of flattening an arbitrary iterator is outside the trial.
Both use release arithmetic at 64 bits, including wrap for synthetic
lengths. The portable interface limits slice lengths to u32. The two
invalid slice shapes have K-only refusal checks.

Initial run from `./check.sh bench` on the shared machine follows.
VmHWM covers the combined benchmark process. No replacement claim follows
from this one input or the shared-process memory reading.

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

No exact-collection K crate is present in this checkout. ch_source,
ch_apply, ch_view and ch_packet form the local command interface for
the absent engine. The integration harness drives the real dependency.
The adapter marshals its typed records using Rust Wire and retains
ordinary engine encoding and remedy translation. The engine owns
persistence, receipt generation, movement and repair. Five unedited
native source tests and six schedule streams passed. The schedule
harness checks raw answers against the native reference and uses its
consumer for the displayed window. The quiet step checks the empty
arrival queue. This does not execute the JavaScript frame or OPFS.
The stock comparison compiles the original Wasm-gated modules with
their cfg enabled for a native memory store. That is a host test.
