# rec4 provenance (Studio A, 2026-10-26)

start/end and load:
    2026-10-26T19:53:04Z
    12:53  up 3 days, 22:12, 1 user, load averages: 1.22 2.17 9.08
    2026-10-26T19:54:17Z
    12:54  up 3 days, 22:13, 1 user, load averages: 1.63 2.08 8.49

SHA-256 of runner, binaries and inputs on Studio A:
    62fba215664d7267ba5983aa97faee2b44ee5641735dc95da5255b16d26c0042  run.mjs
    41754b8f31e94230c9a2a5476afd261ec17238091c6704c8a33def27b71c867e  bin/b
    e236a59f2a5bc404a1e6960bb4fce37d5f2a34b99419f53c2efd4dce1344753d  bin/c-O3
    e78c256eca159f4f278d53cc56d66af2cedd098d15f536af90524974c8a83041  bin/d-s3
    926c67df673e0962cae3fadbaa79b0ec72d3e21b0b8088008d1b446bffd49fbb  bin/d-s4homes
    8ac149c9713346646e6f3f120d4ae2c90c936e00d80f8d30a120e14aa762fbb9  bin/d-s4recipe
    b12c2fcda4bb5b74dd4fd275a9663f1cad6e5784296071b252c1943059645fd7  bin/d-s4lite
    7a310b977e4dfd05518b19a366989f54c3f3d8f67b4e8da18b7b81be185c5753  bin/d-s4v2
    eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b  inputs/dev-accepted.cat
    a3bbeec7dc71d938ad33dab925435cc58f785088b0e494b48e49229c6a5d3465  inputs/input.exact

Command (in ~/laser-bench/lexer):

    node run.mjs bin/b bin/c-O3 bin/d-s3 bin/d-s4homes bin/d-s4recipe bin/d-s4lite bin/d-s4v2 --input inputs/dev-accepted.cat --input inputs/input.exact --rounds 9 --iters 51 --warmup 5 --out rec4-cat.jsonl

Results (median of the nine round medians, ms; 126/126 runs exited 0):

| Arm | dev-accepted.cat | input.exact |
|---|---:|---:|
| b | 1.456 | 0.373 |
| c-O3 | 2.727 | 0.712 |
| d-s3 | 29.825 | 11.829 |
| d-s4homes | 22.969 | 7.989 |
| d-s4recipe | 18.719 | 6.448 |
| d-s4lite | 14.773 | 5.519 |
| d-s4v2 | 7.598 | 2.798 |
