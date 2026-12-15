# GPU device audit response

The independent review covered 29 Rust files and identified seven issues.
[Coverage](coverage.csv) lists 11 complete implementations, 16 replayed
test files and two partial implementations. [Evidence](evidence.json)
records the comparison made by [check.sh](check.sh).

## F1. Ownership of the Rust interfaces

The lib.rs row is partial. K owns the concrete recorder, its transaction
and reply queue, and the checked ID increment. Device and dispatch to an
arbitrary implementor stay in Rust, including the call inside
Submissions::submit. The two lifecycle test rows are replayed. The adapter
runs the original tests against the K lifecycle. The pacing row remains
partial. FrameExecutor, synchronization and callback delivery stay in Rust.
The integrated standalone validator imports a Rust table. The caller still
uses Rust commit, attach, detach and reset there. The K table performs these
operations in standalone K tests, and K commits recorder transactions.

The integrated tests cover substitution at the Rust API boundary. Fault
injection still uses Rust test branches. The host calls native validation
closures, projects borrowed data and reconstructs ResourceChanges. The
recorder adapter grows storage and materializes a typed frames slice.
The [interface table](README.md) distinguishes these responsibilities.

## F2. Checkout and reference provenance

All five shell entry points use inherited tools and paths. check.sh
resolves the input and output roots before moving to its own directory.
The K build uses committed schema data and vendored source. Run
`env -u RUST_TREE ./check.sh build` to exercise this path. Full runs use
`RUST_TREE/gpu/device`, require rustc 1.100.1, verify the compiler revision
and tool hashes at exit, and write all generated files under the configured
build and cache roots. The published evidence is copied from that output.
The first 63,595 vectors regenerated with the pinned compiler had the same
SHA-256 as the pre-audit corpus before appending new probes.

## F3. Refusals, boundaries and mutations

[refusals.tsv](oracle/refusals.tsv) gives a zero-based vector ID for each
of 109 public paths. The native harness plays each complete packet through
K, checks the exact Rust outcome, and records the first observed nonzero
error register. The runner compares this index with the committed file.
Code 1 requires overflow in the 32-bit web address model. Code 31 requires
an inconsistent private draw context. test_gd_private_refusals checks both
numeric codes and full messages directly. The new Rust inputs live in
[boundary.rs](oracle/boundary.rs). Answers come from the stock debug
library, including the native validator for baked shader inputs.

[mutate.py](oracle/mutate.py) repeats the original 28 probes and the 13
audit edits individually. A compilation failure aborts that check.
The following cases guard the reviewer's examples.

| Edits | Witness |
|---|---|
| M1, M12 | Buffer usage 128 and texture usage 64 |
| M2 | Readback of zero bytes from an existing buffer |
| M3, M11 | Equal viewport depths and a single empty scissor dimension |
| M4, M8 | Completed-image release ordering and overflow in a region end |
| M5 | 32 mip levels with a dimension of 2³¹ |
| M6 | The fourth blend constant |
| M7 | test_gd_wrap signals at the largest epoch |
| M9, M10 | test_gd_table_boundaries detaches an interior surface, resets and rejects an old handle |
| M13 | Dispatch count 65,536 in each dimension |

### kmutate sweeps

`kmutate FILE --root . --run 'python3 -B oracle/trial.py'` ran on every
implementation file, including the vendored base files. `trial.py` joins
the copy's K, builds it with forced checks, runs every direct test and
compares every committed vector, session, schema, corpus file and
native example set (`oracle/check.c`). Each run seeds 40 faults.

| Sample | Files | Survivors when found | Same sample rerun on the final sources |
|---|---|---|---|
| seed 1 | 19 K files (shader.lsrk has no faults to seed) | 20 | RERUN1 |
| seed 2 | the same 19 | 30 | RERUN2 |
| seed 3 | 9 core files | 34 | RERUN3 |
| seed 4 | 11 core files | SEED4 | RERUN4 |

Every survivor now has a vector or test that refuses it, checked by
rerunning the single mutant (`trial.py` on a copy with that one edit),
or a row in [mutation-survivors.tsv](mutation-survivors.tsv) that says
why the changed program is the same program. Each sample of 40 found new
survivors in the larger files (commands, bindings, render, wire), so
unsampled faults without a witness certainly remain.

New witnesses added in this round:

- Vectors, one condition at a time (`oracle/boundary.rs`): texture extent
  and stencil fields, missing pass reads, present targets, pipeline
  layouts and shaders and group layouts, depth-only pipelines, sampler
  slots holding a buffer or texture, storage texture formats and mip
  counts, mip attachment sizes, binding ranges that end at or past the
  buffer, depth attachments, a sampler entry before a destroyed buffer,
  32-bit index alignment, native byte ranges past `u32::MAX`, valid UTF-8
  of every lead-byte class, a live frame with a bad checksum, storage
  bindings visible to the fragment stage in a compute pass, copies and
  presents naming missing textures or the wrong format, compute groups
  and layouts that are missing or destroyed, empty and reversed draw
  spans, and lifecycle attach and resize with one invalid field at a
  time.
- `oracle/committed/native-examples`: Rust's crate-private native example
  sets (851 commands, 86 replies) and the 82 browser replies, written by
  one added capture test and compared byte for byte with `gd_example`.
  Before this, K's native examples had no Rust comparison.
- `tests/squeeze.lsrk` (generated by `oracle/squeeze.py`): seven corpus
  frames validated at every loan size from the committed mark up. Each
  attempt either refuses with 112 (1010 while decoding) and leaves the
  cursor and every committed table word unchanged, or gives the full-loan
  answer. A submit squeeze checks that an exhausted submission queues
  nothing. These refuse the dropped-allocation-check mutants.
- Direct tests: surface attach without storage, a six-word lifecycle
  state, staged lists of unequal length, the storage-exhausted message,
  decode and encode floors, example ordinal bounds, a reserved queue
  larger than the loan, a preflight message that exactly fills the loan,
  one-sided staging, a web byte range ending exactly at `u32::MAX`,
  `gd_arena` region ends, an empty loan to `gd_submit`, pending replies
  that move when a loan grows (`test_gd_queue_growth` polls the same
  bytes as a session that never grew), and an empty frame that commits
  by rewinding standalone but stays in recorder history
  (`test_gd_empty_commit`).

One K change came from this: `gd_encode` now refuses an image of exactly
`gd_start` words (`<=`), which cannot hold a tree. Before, it read header
words as a tree.

## F4. Large cases

Each of the 16 validation vectors over 10,000 bytes now runs whole, with
no reduction, as its own three-arm `laser test` job (native -O3, forced
ASan/UBSan, Pilot). `oracle/arms.py large` gives each job a word loan
sized from native replay. With compiler 9d7587d8 and the current
harness each job took 12 to 16 seconds. In the audited run (compiler
dc92ac9b, one batch) 37209 hit the 600-second limit. I did not isolate
whether the compiler update or the harness change removed the cost.
A timeout or failure is recorded against that vector, the later jobs
still run, and `evidence.py` fails unless all 16 appear in
`large_validation.whole`. Evidence lists the vector ID, byte size and
word loan of every trace Pilot ran whole.

| Original IDs | Bytes | Words |
|---|---:|---:|
| 37209 | 73,166 | 32,768 |
| 57154–57159 | 176,172–304,278 | 126,976–155,648 |
| 57187–57190 | 153,700–154,290 | 106,496 |
| 57202–57206 | 153,760–256,436 | 106,496–180,224 |

Sizes are those of the current committed corpus, as `large.json`
records them. The earlier reduction harness (`oracle/reduce.rs`) is
removed because nothing depends on it.

## F5. Storage after polling

Before changing the recorder, test_gd_reclaim failed with
`FAIL test_gd_reclaim: pilot=Ok(0)` and 11/12 passed. The same test
passed after the change. Pending replies occupy a contiguous area at the
high end of the loan. The queue stores record lengths and reconstructs
indices when polled. A short output retains all replies. A larger loan
moves the queue before allocation. A successful poll releases the entire
area, including refusals between accepted frames. The temporary duplicate
surface map also rewinds.

[stress.rs](oracle/stress.rs) compares every poll with the original
recorder through 50,000 refusals in 16 MiB. No words remain allocated
for these submissions. A second sequence mixes 300 accepted and refused
submissions, forces storage and output retries, and compares final usage
with a recorder that received only the 60 accepted frames. Accepted
history, descriptors, retired entries and removed attachment storage
can still cost more than their Rust equivalents.

## F6. Unused declarations

The unused request and wait declarations were removed. test_gd_reflection
constructs and reads all three bundle record types. They are data only.
test_gd_reclaim and test_gd_reply_loans exercise gd_submit_next, including
ID exhaustion and failure without consumption. test_gd_table_boundaries
checks detach and reset. test_gd_change_counts and
test_gd_descriptor_equality check private comparisons, differing counts,
generation, auxiliary data, keys, retirement and short descriptor loans.

## F7. Verification and retry behavior

The replay and session readers check the packet cursor explicitly.
The compiler rollout rejected the old loop syntax with
`[LSR0102] unknown K function 'invariant'`. The port now uses executable
stack guards, explicit cursor checks and the unsigned index type for
nonnegativity. The evidence check rejects LEAN_CUTPOINT_FAIL.
Each large job runs independently. A timeout is a failure, later jobs
still run, and the next invocation retries failed jobs. Only successful
results are cached. The historical decode measurement in research.md was
taken before these changes and has no current performance claim.
