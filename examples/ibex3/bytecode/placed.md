# Move the carried set without changing the algorithm

[LLP 0047.010.003](../../../llp/0047.010.003-register-placements.rfc.md#decision)
compares [the dense solver](adjacent.lsrm) with a
[placed version](placed.lsrm) on Darwin Arm64. The four-word
columns, budgets, portable K, checked caller, validation, branch
targets and order of stores stay fixed. The two values carried
to the next row move from v0 and v1 to v24 and v25. There is a
one-word helper at two sites. The row index and pass count are
named too. A separate test swaps those two locations and thereby
changes the private result register. Only the vector change is timed.

## Reproduce

Start with [the toolchain and input preparation](commit.md#reproduce)
through `direct_update_replay`. This now exercises the three new
placements and five earlier listings on the 749-case file with 16
additional self-edge cases. The tests assert the combined digest.
`lean_machine_updates` now checks six local proofs, adding the
placed solver with the original scalar assignments. The automated
[mask test](../../../crates/laser-cli/src/test_cmd/native/region/event_tests.rs)
compares all words and the driver's embedded demand. It also
restores the original locations and checks two refused assignments.
Run from the repository root.

```sh
cargo test --offline -p laser-cli --bin laser placement -- --include-ignored
for pass in first repeat
do
    LASER_ENTRY_FIELDS=placed LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/$pass.csv" \
        cargo test --offline -p laser-cli --bin laser measured_construction -- --ignored --nocapture
    python3 -B examples/ibex3/bytecode/adjacent.py --csv "$work/$pass.csv"
    cmp "$work/$pass.memory" examples/ibex3/bytecode/adjacent_repeat.memory
done
```

The additional v22 check substitutes `v22` for `v24` in the lower
placement. The separate `lean_placement_in_a_dead_interval_on_the_solver`
test pins its exact image and checks two changes to the reported
names without altering a single instruction.

The first measurement preceded the additional scalar operand
comparison in Lean. The repeat includes it. Both ran the same
linked leaves. The replay checked 728 region entries and 37
refusals. With or without placement the static bound was 9,472,144
steps and the largest observed call used 59,046. The caller and
the placement pass do not relax the original loan checks.

| Private image | Direct leaf BLAKE3 |
| --- | --- |
| Raw or restored | `9b2fc313353d94a33b7e2926ff6c7ea8944cb70e3dd14ecdc3a16e9b3cde0524` |
| Vector relocation | `c420144f35709587e49c865d39da9286212460f17d9c299231353a47017e5d3e` |
| Reuse v22 during the handler | `96f2c668564a7551788bd0b872a8859c4f2415ce2bf76177cc470fba6ae867e5` |
| Also exchange scalar names | `3fc05236b75aec19ce7de02d1d3b0dac9ecf5d5d07ebea0f03eb4240b93749be` |

## What the compiler checked

[The decoder](../../direct/placement/README.md) uses a separate
Rust oracle. The solver uses generated Ibex3 cases. In the table
below each row records one release CLI invocation with the final
operand checks. Build time is the direct trial build reported by
the CLI. Proof time is for the ordinary exact certificate. RSS
is the maximum resident size from `/usr/bin/time -l` in MiB.
These isolated measurements include host noise and first-run costs.
They give a scale for the cost of the experiment.

| Replay | Words | Lean ms | Direct build ms | Max RSS MiB |
| --- | ---: | ---: | ---: | ---: |
| Prefix raw x2 | 15 | 2393 | 315 | 766 |
| Prefix named x2 | 15 | 2629 | 311 | 781 |
| Prefix named x9 | 15 | 2625 | 305 | 785 |
| Prefix x2 reused | 15 | 2487 | 315 | 784 |
| Solver raw | 141 | 7211 | 364 | 1418 |
| Solver named in original registers | 141 | 11169 | 607 | 1444 |
| Solver placed | 141 | 14232 | 417 | 1447 |

The [joint test](commit_tests.rs) separately replays all fourteen
memory access requests, the order of both stores, register placement,
resource checks and local machine results. The combined input was
187,963 bytes and took 24.12 s on this run. The original dense test
without the memory requests or placements was 146,719 bytes and
took 6.25 s. These check different statements. Neither proves the
initial state of each block or the whole solver.

## Runtime and storage

Use [the paired design and arm definitions](adjacent.md#read-the-comparisons).
Each ratio divides placed time by the named control time. `old`
means dense K. `rust` means dense matched safe Rust. `original`
means original Rust through the test hook. `tuned` means independently
written safe Rust with the same checked writer and cap. `specialized`
uses construction facts and only returns final results. The last
two answer different questions. `rows` starts from prepared storage.
`live` includes building, allocating and converting the result.

[First pairs](placed.csv) and [repeat pairs](placed_repeat.csv)
each have 15 processes per workload, arm and layout. Take the
median of 12 paired ratios per process and then the median over
processes. [The analysis](adjacent.py) resamples those 15 values
10,000 times. Here are descriptive 95% intervals from the repeat.
The full tables, noise controls and uncapped results can be
regenerated from either CSV with the command above.

| App | Control | Normal | Reversed |
| --- | --- | ---: | ---: |
| Mini | rows_old | 0.9953 [0.9913, 0.9993] | 1.0079 [1.0062, 1.0115] |
| Dashboard | rows_old | 0.9950 [0.9915, 1.0001] | 1.0065 [1.0013, 1.0089] |
| Mini | rows_rust | 0.9535 [0.9483, 0.9591] | 0.9643 [0.9586, 0.9669] |
| Dashboard | rows_rust | 0.9447 [0.9366, 0.9485] | 0.9544 [0.9491, 0.9619] |
| Mini | rows_tuned | 1.3194 [1.3162, 1.3231] | 1.3315 [1.3272, 1.3354] |
| Dashboard | rows_tuned | 1.3328 [1.3238, 1.3358] | 1.3367 [1.3315, 1.3396] |
| Mini | live_old | 0.9927 [0.9872, 0.9957] | 0.9988 [0.9975, 1.0035] |
| Dashboard | live_old | 0.9953 [0.9933, 1.0028] | 1.0020 [0.9990, 1.0038] |
| Mini | live_rust | 0.9836 [0.9745, 0.9857] | 0.9871 [0.9859, 0.9877] |
| Dashboard | live_rust | 0.9827 [0.9815, 0.9871] | 0.9878 [0.9857, 0.9913] |
| Mini | live_tuned | 1.0340 [1.0297, 1.0414] | 1.0461 [1.0428, 1.0481] |
| Dashboard | live_tuned | 1.0362 [1.0329, 1.0432] | 1.0458 [1.0437, 1.0520] |
| Mini | live_specialized | 1.1250 [1.1214, 1.1344] | 1.1295 [1.1224, 1.1390] |
| Dashboard | live_specialized | 1.1369 [1.1307, 1.1422] | 1.1430 [1.1312, 1.1459] |
| Mini | live_original | 0.7793 [0.7776, 0.7884] | 0.7834 [0.7789, 0.7847] |
| Dashboard | live_original | 0.7844 [0.7827, 0.7900] | 0.7864 [0.7840, 0.7915] |

Both [allocation reports](adjacent_repeat.memory) were identical
to the earlier baseline. Prepared calls allocated nothing.
Full calls requested 982 allocations for Mini and 765 for
Dashboard with peak requested storage of 98,400 bytes in both.
Original Rust used 1,175 and 904 respectively with 120,560 bytes
peak. This excludes stack and allocator overhead.

The placed leaf began at 0x100067778 and 0x100000f20. The dense
leaf began at 0x10006916c and 0x10000095c. Two placements do not
cover all possible alignment effects. In both link orders LLVM
objdump of the first [tuned Rust](adjacent_rust.rs) symbol
`8authored6expert` showed a packed successor comparison and a
conditional comparison (`ccmp`) feeding a branch. One update
path uses a pair of `bic` operations, unions the uses and stores
two vector pairs before accumulating changes with `orr`. K still
performs separate tests and computes differences on the dense
path. That is a reason to investigate how to supply first-pass
and fallthrough facts. It does not isolate their contributions.

## Trial input digests

The [driver](authored.py) records these SHA-256 values for the
normal, reverse and memory builds in that order. Keep the two
runs separate even though the direct leaf bytes are identical.

```text
first
e2344f979bd53fc40ab6662d0c80133631e07ca7d9f9e555b785421fdcc993a0
7a01071b9111f04c6dc6d92d2165859cc34ff879a8d925804e1445d0d1b9533f
96359aeb4b07d09917c3a9738ef4fee5ac7ce57563a97c813eb5b66a939aec2b
repeat
cbb9ce68a9e4746e867ec6424ddbeff6788ff7433658c3744f373c97b18c89c3
34579973f8be4cfa65e5fd0c055ae34cb2b82261bebc5455f3a89d6a88294cca
847b488f59df1b95856d92253b60c31c7df3a8242d940b8d2d66049f0cef834c
```
