# Store web B

All 3 files reached rung 3, with 1,019 lines. Rungs 0, 1, 2 and 4 have zero files as their highest rung. The private implementation is complete. Both test files are replayed.

1. Laser `3214567e49a7c269f30b969994aa3e2fde1541a2` (update 7) and `rustc 1.100.1 (20ddd0171 2026-11-25)` passed the full check. The join hash is `30ecc8c0`. Lean approved 795 sites on each target and kept 551 runtime checks. There are no f32 expressions or named silent findings in B.
2. The Linux x86-64 check ran on a full git archive of `38886ce259` with fresh caches and no lane variables. `check.sh` and the scripts it calls name no lane: tools come from `LASER` and `K_PIN`, and the Rust tree from `RUST_TREE` or `EXACT3_BASE`. All 76,821 archived regular files kept their hashes and modification times. macOS arm64 was unavailable.
3. With RUST_TREE and EXACT3_BASE unset, 39 committed vectors and 11 loan tests (50 in all) passed on native O3, ASan/UBSan, Pilot and Wasm.
4. The overlay passed 347 store tests, 3 allocation tests, 106 dependent tests and the ignored hourly case. All 10 assigned cases agreed on 55 deterministic lines. Each of 25 exports rejected a default bypass and a matching transcript bypass. The adapter made 581 recorded K calls.
5. The wc counts are 392 complete source lines and 452 plus 175 replayed test lines. The evidence records measured versions, hashes, targets and cases.
6. Each overflow setting passed 1,000,000 generated memtables with the opposite debug assertion setting. The 7 native tests include `order_after_apply`, `order_twice`, `split_boundary` (255 to 513 edits) and `varied_batches`. The comparison covers caller-visible state after panics.
7. All 59 directed faults failed, including the auditor's 12. The `kmutate --fast` sweeps (40 faults, 2 jobs) refused 37 of 40 rows faults and 40 of 40 order faults. The 3 rows survivors are the equivalences in mutation-survivors.tsv. No fault timed out.

The audit findings G1 to G3 are closed. AUDIT-RESPONSE.md gives each finding, the change and the check that covers it.

## Integration and limits

After merging `origin/port/exact3` (already current at `31a620780c`), the separate aggregate join of 97 sources (sha256 `f42cdf3d`) passed Lean on both targets with 4,678 of 7,325 sites approved. The parent inventory still counts a trailing empty field and rejects the three corrected counts. NOTES.md gives the lead the exact change. The integration merge changed other groups. No compiler issue blocks this group.

Rust supplies physical allocation, drops, iterator loans and test-only allocation defects. The original log and enclosing store remain Rust in the overlay. Very large loan limits were tested with synthetic counts. Allocator failure is untested. See research.md for earlier failures and fixes, including the first four rows survivors and the repeated endpoint writes in order.

Nine paired 11,262-entry samples gave medians of 3.873 ms for Rust and 7.752 ms for K. Each used 36 allocations and peaked at 1,712,976 live heap bytes. Keep shipping Rust.

The offline npm check passed with 22 of 22 caps tests. The earlier baseline's first npm invocation made an unintended successful npm registry version lookup outside the brief's allowance. No package was installed. The audit rerun disabled network access in npm and its update notifier.

During the audit response, a wait loop of mine stopped processes by command-line pattern rather than by PID. It also killed PID 2239655, a polling loop of lane `web-g-records` that waited on its cargo build. Their build process was not touched, and no files of that lane were affected. The kill ended that lane's pending wait early. I now stop only PIDs I recorded at launch.
