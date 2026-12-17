# Return to a second place in a checked Ibex3 loop

[LLP 0047.010.004](../../../llp/0047.010.004-private-calls.rfc.md#what-ran)
tests an experimental Arm64 procedure. The [inline solver](placed.lsrm),
[single call](outlined.lsrm) and [two calls](shared_handler.lsrm)
use the same K caller, graph validation, two four-word outputs,
pass limit and input storage. The last version decides where to
continue before the merge. It can destroy x11, x12, v20 through
v23 and NZCV. The pair of results is in v16 and v17. The private
convention reserves the separate scalar x17 for the incoming link.
No data is spilled by these listings. Register pressure and spills
in C outside these words remain the host compiler's choice.

## Reproduce

Follow [the input preparation](commit.md#reproduce) on Darwin
Arm64 through the production of `all.cases`. Run these commands
from the repository root with the absolute paths `work` and
`IBEX3` and the same environment as that experiment. The
[smaller control](../../direct/placement/README.md#share-a-routine)
does not need Ibex3.

```sh
d=examples/ibex3/bytecode
LASER_CASES="$work/all.cases" cargo test --offline -p laser-cli --bin laser \
    private_call_solver -- --include-ignored --nocapture
for arm in outlined outlined_repeat shared_handler
do
    LASER_ENTRY_FIELDS="${arm%_repeat}" LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/$arm.csv" \
        cargo test --offline -p laser-cli --bin laser measured_construction -- --ignored --nocapture
    python3 -B "$d/adjacent.py" --csv "$work/$arm.csv"
    cmp "$work/$arm.memory" "$d/adjacent_repeat.memory"
done
```

The [dedicated test](commit_tests.rs) adds 16 self-edge cases to
the 749-case file and requires the digest of that exact corpus.
Both solvers entered 728 times. The other 37 cases passed without
entering the region. These runs compare with externally expected
results and both columns in addition to portable K. Pilot counted
10,167 visits to BL word 97 in the first listing and 2,445 and
7,722 to words 99 and 103 respectively in the second. The latter
executes an extra branch on each nonfinal edge. These are replay
counts, independent of hardware timings.

The two-site test initially stopped at the previous harness's
one-to-one word count check. The [revised test](caller_trials.py)
pins the two-site image, exact lengths and both BL positions.
Other listings keep the original equality test. Each measured
process compares the words at the loaded addresses before use.
The common checked caller has BLAKE3
`db7825f6fed3fd509a6f860640353c12fcd3884f5912d85d71fce499f05dff27`.

| Image | Charged words | Linked words | Direct BLAKE3 |
| --- | ---: | ---: | --- |
| Inline | 141 | 141 | `c420144f35709587e49c865d39da9286212460f17d9c299231353a47017e5d3e` |
| One site | 145 | 145 | `44fd052c72a19427be2b5353a400d30b8198e893d305f4fbff3e6712ff0cab7b` |
| Two sites | 173 | 149 | `82742f7b09f9ef277cdd1c2ed0283f99ddbaed083c4ba24700ac017974b09268` |

The [timing harness](caller_bench.rs) also checks the portable
and native paths on the accepted and invalid sets. It builds
the full input and checks the final results against the original
Rust path. The [prior controls](adjacent.md#read-the-comparisons)
describe the writer, borrow probes, uncapped comparisons and costs.
The two application batches are small in proportion to the full
corpus. Only seven of 66 complete Mini solves and four of 47
Dashboard solves have handlers. One solve in each has nonfinal
edges. To see the dynamic distribution for the complete solves,
use the `mini.budget` and `dashboard.budget` files generated in
[the earlier experiment](commit.md#reproduce). Each valid row
contains two bounds in 32-bit words. A handler entry spans two
words and each completed pass visits the entire graph.

```sh
python3 - "$work" <<'PY'
import json, pathlib, sys
for app in ("mini", "dashboard"):
    totals = []
    for line in (pathlib.Path(sys.argv[1])/(app+".budget")).read_text().splitlines():
        fields = line.split()
        graph, passes = json.loads(fields[0]), int(fields[8])
        edges = [(b-a)//2 for a,b in zip(graph[2::4],graph[3::4])]
        totals.append((sum(max(n-1,0) for n in edges)*passes,
                       sum(n>0 for n in edges)*passes, len(edges)*passes))
    print(app, len(totals), [sum(v) for v in zip(*totals)],
          [sum(n>0 for n in v) for v in zip(*totals)])
PY
```

Mini has 56 nonfinal edges, 510 final edges and 9,559 row
updates. Dashboard has 56, 384 and 7,747. A small aggregate
difference here says little about the cost per call.

## Measurements

Use the [first one-site run](outlined.csv), [one-site repeat](outlined_repeat.csv)
and [two-site run](shared_handler.csv). In both one-site runs the
direct instructions were identical. The repeat included the first
link theorem. The two-site run includes the revised through-body
proof. The proof runs before timing. Each cell summarizes 15
processes, each contributing a median of 12 paired ratios.
Intervals resample those 15 values 10,000 times. Separate link
orders expose layout sensitivity. The table uses the repeat for
one site. The complete tables, including same-pointer noise and
uncapped controls, come from the command above.

Smaller ratios are better for K. `old` is the inline K program,
`rust` is safe dense Rust, `tuned` is the separately authored
safe solver with the same checked boundary. `original` runs the
original Rust implementation through a test hook. `specialized`
uses additional construction facts and computes only the final
answer. `rows` begins with prepared storage. `live` includes
construction and conversion back to the caller's format.

| Sites | Program | Control | Normal | Reversed |
| ---: | --- | --- | ---: | ---: |
| 1 | Dashboard | live_old | 1.0018 [0.9961,1.0032] | 1.0022 [0.9975,1.0042] |
| 1 | Dashboard | live_original | 0.7849 [0.7789,0.7870] | 0.7891 [0.7857,0.7918] |
| 1 | Dashboard | live_rust | 0.9880 [0.9822,0.9913] | 0.9828 [0.9785,0.9848] |
| 1 | Dashboard | live_specialized | 1.1368 [1.1339,1.1400] | 1.1375 [1.1092,1.1412] |
| 1 | Dashboard | live_tuned | 1.0426 [1.0380,1.0443] | 1.0405 [1.0361,1.0447] |
| 1 | Dashboard | rows_old | 1.0023 [0.9970,1.0101] | 1.0102 [1.0069,1.0144] |
| 1 | Dashboard | rows_rust | 0.9552 [0.9465,0.9580] | 0.9573 [0.9513,0.9604] |
| 1 | Dashboard | rows_tuned | 1.3315 [1.3233,1.3396] | 1.3380 [1.3242,1.3453] |
| 1 | Mini | live_old | 0.9963 [0.9935,1.0010] | 1.0011 [0.9987,1.0037] |
| 1 | Mini | live_original | 0.7837 [0.7769,0.7911] | 0.7888 [0.7853,0.7916] |
| 1 | Mini | live_rust | 0.9814 [0.9777,0.9877] | 0.9850 [0.9812,0.9886] |
| 1 | Mini | live_specialized | 1.1241 [1.1213,1.1341] | 1.1267 [1.1152,1.1324] |
| 1 | Mini | live_tuned | 1.0377 [1.0336,1.0398] | 1.0405 [1.0354,1.0426] |
| 1 | Mini | rows_old | 1.0077 [1.0022,1.0094] | 1.0191 [1.0159,1.0214] |
| 1 | Mini | rows_rust | 0.9532 [0.9490,0.9539] | 0.9601 [0.9565,0.9661] |
| 1 | Mini | rows_tuned | 1.3227 [1.3107,1.3292] | 1.3337 [1.3322,1.3403] |
| 2 | Dashboard | live_old | 0.9973 [0.9947,1.0027] | 1.0001 [0.9965,1.0020] |
| 2 | Dashboard | live_original | 0.7888 [0.7849,0.7924] | 0.7849 [0.7820,0.7896] |
| 2 | Dashboard | live_rust | 0.9856 [0.9797,0.9909] | 0.9862 [0.9841,0.9878] |
| 2 | Dashboard | live_specialized | 1.1331 [1.1292,1.1454] | 1.1432 [1.1404,1.1506] |
| 2 | Dashboard | live_tuned | 1.0400 [1.0373,1.0408] | 1.0450 [1.0433,1.0478] |
| 2 | Dashboard | rows_old | 0.9983 [0.9930,1.0104] | 1.0053 [0.9973,1.0115] |
| 2 | Dashboard | rows_rust | 0.9522 [0.9510,0.9575] | 0.9604 [0.9556,0.9657] |
| 2 | Dashboard | rows_tuned | 1.3317 [1.3224,1.3392] | 1.3393 [1.3203,1.3480] |
| 2 | Mini | live_old | 1.0002 [0.9958,1.0061] | 1.0002 [0.9987,1.0065] |
| 2 | Mini | live_original | 0.7810 [0.7778,0.7891] | 0.7795 [0.7713,0.7873] |
| 2 | Mini | live_rust | 0.9868 [0.9818,0.9888] | 0.9854 [0.9819,0.9887] |
| 2 | Mini | live_specialized | 1.1319 [1.1215,1.1339] | 1.1345 [1.1302,1.1384] |
| 2 | Mini | live_tuned | 1.0399 [1.0394,1.0427] | 1.0449 [1.0435,1.0488] |
| 2 | Mini | rows_old | 1.0118 [1.0023,1.0184] | 1.0070 [1.0027,1.0128] |
| 2 | Mini | rows_rust | 0.9602 [0.9555,0.9659] | 0.9643 [0.9569,0.9677] |
| 2 | Mini | rows_tuned | 1.3243 [1.3190,1.3381] | 1.3297 [1.3224,1.3373] |

Across these three runs the allocation reports matched
[the existing counts](adjacent_repeat.memory) byte for byte.
Prepared calls allocated nothing. The full K path, safe dense
Rust and tuned Rust asked for 982 allocations for Mini and 765
for Dashboard. Peak requested storage was 98,400 bytes. Original
Rust through the hook used 1,175 and 904 with 120,560 bytes peak.
Stack and allocator overhead are separate.

## Input hashes

The [input recorder](authored.py) prints these SHA-256 values
for normal, reverse and allocation builds in that order. They
cover each timed trial separately.

```text
outlined
dab20325b16fe1e5ae194990dad1e299451ac271fd2e3c5c52f6f8edfbab5d68
8fca11c5e328d766803f4328ed55d4f4ca527f9b600159e7a219826019699429
d76035c56eb03cc04d6873a21049eb629c1a02b9e5dee2b701f44fb4486f413e
outlined_repeat
0a592ecd937b840088aafdaff946b9c36e14bbc8697f88947d7208ad4591d22f
3cdffa527bfeb5a6e31808bf3f8fb6299752c71f0ca24c454599cd1aa4444981
99ad0547fd942a9402c64a846083f972fd345ffd5b5775b5c5bb4fe16143f664
shared_handler
d7c781d9f1fbb38674cd3c7ff351f4d93cd6c9c59787bde7cc8393408c810cdd
946a7227b3057180dfb507036d3b27781db1518d936e5dfc4cecf970eaf888f7
466e851ed18425e85c519e809bbfde19dabc896a08b63c99ff652fd9fa1f5094
```
