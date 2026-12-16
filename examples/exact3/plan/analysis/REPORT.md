# Exact plan analysis

All 11 source files (3,840 lines) are complete at rung 3. No files
remain at rungs 0, 1 or 2. There are no dedicated test files or rung 4
claims. No implementation blocker remains.

## What moved into K

delivery.rs (547 lines) was the last partial row. K now supplies the
development constructor and the authority predicate in Rust const
expressions as well as runtime calls. The adapter executes the actual
compiled K Wasm bodies in both contexts. The Rust-only const variant
and handwritten debug formatter were removed. Native K still owns receipt
parsing and admission. Production omits the development constructor.

The small interpreter implements only the straight-line i32 instructions
emitted for these two exports. A new compiler could require additional
instruction support. Node's direct execution matched 519 scalar checks
across the production and linked modules. Both injected Rust answers
failed the Wasm execution probes. The same adapter library passed the
const consumer, runtime replay and generated comparisons.

## Verification

The untouched prior revision passed its full check with Update 7 using
its original snapshot directory. The first merged-tree run stopped on
the stale 006 marker. All six vendored files match 007 byte for byte.
The final run used an archive of the staged source and proposed coverage
row. The before and after hashes matched for all 184 archived crate files.
The committed implementation, test sources, vectors and coverage match
that archive. Evidence, measurement tables and documentation were
refreshed after execution.

Linux x86-64 ran compiler 3214567e49a7c269f30b969994aa3e2fde1541a2,
rustc 1.100.1 (20ddd0171 2026-11-25) and Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. macOS arm64 was unavailable.
The complete receipt is in evidence.json.

All 12 Lean builds passed and produced native and Wasm code. Across
these builds, 8,165 of 14,324 sites were approved with 6,159 residual
sites retaining runtime checks. Production had 1,904 of 3,346 sites approved and 1,442 residual.
The development link had 1,906 of 3,348 sites approved and 1,442 residual.
A separate build from K, vendor, order and join.py with RUST_TREE unset
produced identical joined source, native library and Wasm module.

The 34 Laser tests passed on Pilot, optimized native and native
ASan/UBSan. All 10,572 vectors passed on those arms and Wasm, including
10,518 answers or refusals and 54 expected panics. Production and
development Wasm replayed the same corpus under their respective authority
policies. All 86 hand-seeded faults failed their designated tests. Every
version 2 test report identified the requested path and completed entry.

| Suite | Cases | Panics included | Rejected faults |
|---|---:|---:|---:|
| check | 21 | 0 | 5 |
| delivery | 464 | 0 | 12 |
| device | 885 | 0 | 9 |
| page | 6,570 | 0 | 5 |
| project | 569 | 24 | 7 |
| reads | 46 | 3 | 7 |
| scans | 94 | 12 | 10 |
| surface | 128 | 6 | 10 |
| values | 352 | 6 | 10 |
| viewport | 1,443 | 3 | 10 |
| Production authority | — | — | 1 |

All 28 inline analysis tests and 9 exact-plan-kernel-helpers
tests passed unchanged through K. The 37 test names matched Cargo.
The dependent wake path and 53 native boundary and ROM comparisons
passed. The adapter reproduced 10 answer files and 6 panic files.
All 67 entries rejected a correct-answer bypass.

The release comparison ran 1,000,000 rounds for each listed entry in
AUDIT-RESPONSE.md with seed 5eed12345678, and checked all
1,112,064 Unicode scalars. No differences were observed.
The float comparison covered 4,108 values per parameter. NaN results
compare by class. Signed zeros and all other floats compare by bits.

The combined kmutate survey covered 27 local files, rejected 840 of 861
changes and had zero timeouts. Both changed K files rejected all four
faults on Update 7. The per-file table retains the original results and
pins for the other 25. mutation-survivors.tsv explains the 21 equivalent
changes and two equivalent reviewer cases. The new entry probes reached
all 146 local K functions.

## Cost and scope

The eleven paired page-background samples gave medians of 1,166,281 ns
for Rust and 3,033,795 ns for K per million calls. Each returned 500,000
true answers. This scalar call allocates no heap storage. An earlier
paired process peaked at 1,536 KiB RSS. The comparison excludes plan
projection and adapter allocation.

The following release timings include the adapter and reflect the shared
host. Each workload also compared the returned values or errors.

    keys 2000 duplicate=false Rust 872.019µs K 1.403737ms
    keys 2000 duplicate=true Rust 653.671µs K 1.181824ms
    keys 8000 duplicate=false Rust 3.985864ms K 5.561331ms
    keys 8000 duplicate=true Rust 3.336911ms K 6.451917ms
    keys 32000 duplicate=false Rust 16.68994ms K 24.480898ms
    keys 32000 duplicate=true Rust 14.010977ms K 21.284969ms
    keys 64000 duplicate=false Rust 32.12194ms K 40.941643ms
    keys 64000 duplicate=true Rust 32.302631ms K 45.196812ms
    descending slots 1000 Rust 64.607µs K 220.611µs
    descending slots 2000 Rust 113.941µs K 434.913µs
    descending slots 4000 Rust 199.269µs K 945.068µs
    descending slots 8000 Rust 417.848µs K 2.003608ms
    descending slots 16000 Rust 858.359µs K 4.457913ms

Large grids require host memory for the final Vec. The check tests page
transitions and distant offsets without allocating a multi-gigabyte result.
Internal plan links must be valid. See research.md for the remaining
representation costs and measurement limits.
