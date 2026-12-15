# Exact plan analysis

Ten source files (3,293 lines) are complete at rung 3. One
file, delivery.rs (547 lines), is partial at rung 3. This accounts
for all 3,840 newline-terminated lines across eleven files. There
are no dedicated test files or rows at rungs 0, 1, 2 or 4.

## Remaining blocker

The two BuildAuthority methods call K in the runtime adapter. Stable
Rust rejects the same calls inside const functions with E0015. The
separate const-compatible build implements those two operations as
Rust tag construction and access. Its const consumer matches stock
Rust. This leaves delivery.rs partial. No other source file is blocked.
See BLOCKERS.md and AUDIT-RESPONSE.md for the two review responses.

## Clean check

The full check passed on Linux x86-64 in a Git archive of
5938e4ce1c21e279beca7e478b61bf6166973583. The before and after hashes
matched for all 176 archived crate files. The check used compiler
91ed8193ec878057442a32463ff2c33e4a7b57be,
rustc 1.100.1 (20ddd0171 2026-11-25) and Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The receipt is saved as
evidence.json. macOS arm64 was unavailable.

All 12 Lean builds passed and produced native and Wasm code. Across
these builds, 8,142 of 14,322 sites were approved with 6,180 residual
sites retaining runtime checks. Production had 1,902 of 3,346 sites approved and 1,444 residual.
The development link had 1,903 of 3,347 sites approved and 1,444 residual.
A separate build from K, vendor, order and join.py with RUST_TREE unset
produced identical joined source, native library and Wasm module.

The 34 Laser tests passed on Pilot, optimized native and native
ASan/UBSan. All 10,572 vectors passed on those arms and Wasm, including
10,518 answers or refusals and 54 expected panics. Production and
development Wasm replayed the same corpus with their respective authority
policies. All 85 hand-seeded faults failed their designated tests.

| Suite | Cases | Panics included | Rejected faults |
|---|---:|---:|---:|
| check | 21 | 0 | 5 |
| delivery | 464 | 0 | 11 |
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
Every one of 67 wrapped entries rejected a correct-answer bypass.
The separate stock substitutions for is_device_line and sends also failed.

The release differential ran 1000000 rounds for each listed entry in
AUDIT-RESPONSE.md with seed 5eed12345678, and checked all
1,112,064 Unicode scalars. No differences were observed.
Grid NaNs compare by class. Signed zeros and other results compare by bits.

The additional kmutate survey covered 26 local files, rejected 837 of
858 seeded changes and had zero timeouts. mutation-survivors.tsv explains
the 21 equivalent changes and two equivalent reviewer cases. Independent
entry probes reached all 144 local K functions.

## Cost and scope

The eleven paired page-background samples gave medians of 1,169,827 ns
for Rust and 8,486,884 ns for K per million calls. Each returned 500,000
true answers. This scalar call allocates no heap storage. An earlier
paired process peaked at 1,536 KiB RSS. The comparison excludes plan
projection and adapter allocation.

The following release timings include the adapter and reflect the shared
host. Each workload also compared the returned values or errors.

    keys 2000 duplicate=false Rust 894.093µs K 2.043258ms
    keys 2000 duplicate=true Rust 755.455µs K 1.410347ms
    keys 8000 duplicate=false Rust 4.018574ms K 6.439919ms
    keys 8000 duplicate=true Rust 3.538843ms K 6.961553ms
    keys 32000 duplicate=false Rust 18.171635ms K 41.181473ms
    keys 32000 duplicate=true Rust 43.449419ms K 49.309918ms
    keys 64000 duplicate=false Rust 38.95453ms K 87.139349ms
    keys 64000 duplicate=true Rust 41.470147ms K 69.575277ms
    descending slots 1000 Rust 73.24µs K 280.141µs
    descending slots 2000 Rust 118.088µs K 532.76µs
    descending slots 4000 Rust 231.998µs K 1.078259ms
    descending slots 8000 Rust 470.206µs K 2.36505ms
    descending slots 16000 Rust 942.515µs K 4.95549ms

K owns the key index, sort, depth masks, grid cursor and error selection.
The Rust adapter retains backing allocations, type conversions and
presentation traits. Large grids require host memory for the final Vec.
The run tested page transitions and remote offsets without allocating
a multi-gigabyte result. The implementation assumes valid internal plan
links. See research.md for remaining local representations, historical
failures and measurement limits.
