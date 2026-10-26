# rec5 provenance: held-out timing (Studio A, 2026-10-26)

[observed] The held-out split was unsealed for S5 at 2026-10-26T20:00:05Z.
`node showcase/lexer/bench/corpus.mjs` at exact2 `82556569` regenerated both
splits. The regenerated `dev-accepted.cat` has the same SHA-256 as the dev
input timed in rec4 (`eb0a89da…`). Before timing, all seven arms were
span-equal on Studio B (`same-spans.mjs`): 310 held-out files, 0 differing
files, 0 execution failures; and `heldout-accepted.cat`, 0 differing.

Start and end, with load (lima VM stopped):

    2026-10-26T20:03:01Z
    13:03  up 3 days, 22:22, 1 user, load averages: 1.79 1.86 5.37
    2026-10-26T20:03:38Z
    13:03  up 3 days, 22:23, 1 user, load averages: 1.44 1.76 5.19

SHA-256 of runner, binaries and input on Studio A (same binaries as rec4):

    62fba215664d7267ba5983aa97faee2b44ee5641735dc95da5255b16d26c0042  run.mjs
    41754b8f31e94230c9a2a5476afd261ec17238091c6704c8a33def27b71c867e  bin/b
    e236a59f2a5bc404a1e6960bb4fce37d5f2a34b99419f53c2efd4dce1344753d  bin/c-O3
    e78c256eca159f4f278d53cc56d66af2cedd098d15f536af90524974c8a83041  bin/d-s3
    926c67df673e0962cae3fadbaa79b0ec72d3e21b0b8088008d1b446bffd49fbb  bin/d-s4homes
    8ac149c9713346646e6f3f120d4ae2c90c936e00d80f8d30a120e14aa762fbb9  bin/d-s4recipe
    b12c2fcda4bb5b74dd4fd275a9663f1cad6e5784296071b252c1943059645fd7  bin/d-s4lite
    7a310b977e4dfd05518b19a366989f54c3f3d8f67b4e8da18b7b81be185c5753  bin/d-s4v2
    52e1f1ad3e671f3bc1e50a6eab5882ab43dde7f56d48943dc5537c2d826d24b2  inputs/heldout-accepted.cat

Command (in ~/laser-bench/lexer):

    node run.mjs bin/b bin/c-O3 bin/d-s3 bin/d-s4homes bin/d-s4recipe bin/d-s4lite bin/d-s4v2 --input inputs/heldout-accepted.cat --rounds 9 --iters 51 --warmup 5 --out rec5-cat.jsonl

Results: the median of the nine round medians, in ms. All 63/63 runs
exited 0. Every run consumed all 1,094,188 bytes with 0 refusals.

| Arm | heldout-accepted.cat | × arm (c) | × arm (b) |
|---|---:|---:|---:|
| b | 1.030 | 0.53 | 1.00 |
| c-O3 | 1.935 | 1.00 | 1.88 |
| d-s3 | 21.238 | 10.98 | 20.63 |
| d-s4homes | 16.267 | 8.41 | 15.80 |
| d-s4recipe | 12.883 | 6.66 | 12.51 |
| d-s4lite | 10.519 | 5.44 | 10.22 |
| d-s4v2 | 5.456 | 2.82 | 5.30 |
