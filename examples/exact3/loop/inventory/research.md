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
