# Session archive

This group owns session/src/abandoned.rs, including its crate-visible methods.
The six embedded tests stay Rust. Exact3 LLP 1194 D3.2 sets the retention
bounds. The pinned implementation uses probabilistic retirement filters.

| Rust interface | K counterpart | State and lifetime |
|---|---|---|
| RAM_CAP, DISK_CAP_BYTES | SES_ARCHIVE_RAM, SES_ARCHIVE_DISK | K defaults of 1024 records and 16 MiB |
| Abandoned { capability, why }, Clone | SesAbandoned with SesCapability and Requested pool references | The resident lends input values for one call. K manages the indexed block chains. K plans and indexes both overflow channels with SesArchivePages. |
| AbandonedLookup, Eq, PartialEq, Debug | SesResult with tags Found 0, Expired 1, SpillUnreadable 2, NotFound 3 | K publishes a payload reference or the expiry certainty, query and cap. The consumer copies a found value before releasing scratch. Rust derives belong to the test interface. |
| AbandonedStore, Default, new | ses_archive_begin, ses_archive_new | One exclusive store per session. K initializes and partitions caller storage, clamps capacities and owns all indices. |
| insert | ses_archive_route, ses_archive_receive, ses_archive_retain, ses_archive_put, ses_archive_assign, ses_archive_plan | K orders by insertion, retires the oldest pair, retains holder evidence and starts a spill. |
| has_ram_ticket, get_ram | ses_archive_has_ram_ticket, ses_archive_get_ram, ses_archive_extent, ses_archive_project, ses_archive_access, ses_archive_page | Project the chosen slot. Only get_ram caches a Rust reference until its next exclusive replacement. |
| is_evicted_holder, test is_abandoned_holder | ses_archive_is_evicted_holder, ses_archive_is_abandoned_holder | K tests the full key with no disk access. |
| lookup_why, has_reference | ses_archive_find, ses_archive_has_reference | K selects RAM first, scans complete segments in age order, separates exact proof from uncertain expiry and I/O loss. |
| test ram_len, disk_bytes, expired_count | ses_archive_ram_len, ses_archive_disk_bytes, ses_archive_expired_count | K counts only published rows and bytes. |
| SpillHandle drop | ses_archive_bind, ses_archive_directory_token, ses_archive_close | K schedules cleanup. The host holds descriptors and performs requested OS calls. |

## Ownership at the boundary

K owns the store layout, slot selection, links, filter bank, file rotation,
sequence numbers, retry and loss decisions, codec, cleanup order and lookup
results. A successful insert transfers the former slot to a single pending
spill when required. K publishes a segment only after the requested byte
count was written. It accepts a read only after validating the whole file.
See [NOTES.md](NOTES.md) for the call sequence and [PLAN.md](../PLAN.md)
for the shared types.

For ordinary records K stores the payload in 64-word blocks, links the free
list and requests additional backing space. A failed capacity check
publishes no new record. The resident preserves both loans when growing.
Rust provides the raw buffer allocations, mutex, file handles and OS
calls. It projects engine and session types into a positional tape.
The get_ram projection lasts until K reassigns that slot. For tapes
outside the slice or pool range, K assigns pages of 65,536 words or
524,288 bytes and chooses the compact header on wide spills. Each
SesArchiveBorrow holds the published entry and generation. The shared
SesSpillHandle binds the Unix path and validates the descriptor token
through cleanup. The adapter uses K for JSON encoding and decoding. The adapter replaces the body
in a scratch copy and retains the original test module byte for byte.
The control builds that copy before substitution. The coverage row is
partial at rung 2. See [research.md](research.md) for limits and the
unfiltered failure comparison.

## Verification

Compiler `3214567e` and `rustc 1.100.1 (20ddd0171 2026-11-25)` produced
[the recorded evidence](evidence.json). Lean approved 1,237 sites
and retained 843 checks. All 126 tests passed on optimized native,
ASan/UBSan, Pilot and Wasm, including 93 Rust-derived cases.
All 49 directed changes caused test failures. The suite caught all 32
binding bypasses. The unmodified suite reached 29 bindings. The
additional oversized run forced the other three by changing only
the measured sizes supplied to the K route selector.

The stock and adapter outcomes matched. Both session runs had
432 passes, 11 failures and 73 ignored tests. All 6 archive cases
and 14 dependent cases passed in both. The comparison passed.
The strict gate exited 1 because both session runs failed.

## Reproduction

Use the port environment with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE, RUSTUP_TOOLCHAIN, K_PIN and EXACT3_PIN.
Keep CARGO_TARGET_DIR dedicated to this run and use a short path for
Unix socket fixtures. The commands below run from the group directory.

| Command | Result |
|---|---|
| `./check.sh build` | Check vendor identity, verify Lean and build the native K library without Rust sources. |
| `./check.sh replay` | Replay the committed vectors and private checks on all three Laser arms. |
| `./check.sh differential` | Rebuild, regenerate and compare vectors, run the generated codec and page comparisons, three-arm replay, directed mutations and Wasm replay. |
| `./check.sh` | Also exercise a million pool inserts and run the unfiltered stock and adapter suites, then skip each binding. Write evidence.json and exit nonzero if either suite fails. |
| `./check.sh compare` | Run the same full comparison. Require identical target, test name and outcome inventories, successful archive tests and all skip controls. Exit 2 on differences. Matching stock failures stay in the evidence and prevent rung 3. |
| `./check.sh bench` | Print nine alternating pairs of optimized six-probe samples. Write raw results under CARGO_TARGET_DIR/archive/bench.json. |

The 91ed8193 audit sampled the original seven implementation files
with `--max 12 --seed 20261215`. Only resident.lsrk was added on
3214567e. The mutation driver runs the committed corpus on Wasm.
The full gate also requires actual test failures
for its fixed mutations, so a compiler error alone cannot pass that check.

```sh
export SES_TYPES="$(realpath ../types.lsrk)"
kmutate resident.lsrk --root . --max 40 --seed 20261216 --run 'python3 -B oracle/seed.py' --out "$CARGO_TARGET_DIR/resident.tsv"
```

Scaffolding outside the coverage count includes 944 lines of Rust harvest,
generation, stress and benchmark code, 796 lines of Rust adapter including
typed projections, 453 Python lines and 15 JavaScript lines. The committed
vectors occupy 1,224 K lines. The K file double and codec replay helper
occupy 106 lines. Private and pool tests occupy another 688 K lines.
The emitted bindings stay in the build directory.
