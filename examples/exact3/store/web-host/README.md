# Browser store host

This is an experimental port of exact-store-web-host. The table maps the pinned Rust interface to the experimental implementation. See coverage.csv for what has passed. The cdylib has no public native module. The reader tests import the pool and rig by path. The collection host imports the worker modules by path.

| Rust surface | K entry or state | Ownership |
|---|---|---|
| debt BASE, PER, THIRD, FLOAT, SMALL, LIGHT, SHARE, FLAT, rate | wh_rate and debt constants | K prices a byte at the current file size |
| share | wh_share | K charges both entry and extent bounds |
| Debt, Default, Seed, open, charge, refuse, read, pay | wh_debt | Each session owns an opaque ledger including seen pace, credit, flight, held reply and stop flag. Only K changes it |
| resting, waited, lent, owed, state | wh_query | K reads one ledger without changing credit |
| invalid, Packet, new, keys, range, batch | wh_packet | K checks framing and limits before publishing borrowed offsets or edits. The caller keeps input alive |
| UNIT, FILES, PIECE, Seed, Pool, new, clone, seed | wh_config and pool metadata | Clones share one inventory. K owns slot transitions and determines storage growth |
| Asked, needed, finished | wh_serve | The store lends two ordered views until the step returns |
| scan, records, held, present | wh_scan, wh_inventory | K owns the verified prefix, lengths and uncertainty. The host supplies storage and raw file calls |
| failed, serve | wh_failed, wh_serve | K selects writer check, take-back, hand-out, flush, retry and failure |
| open, destroy | wh_directory | K sequences inventory, manifest, reservation, store and cleanup. The directory owns its lease |
| FileLayer len, read, write, truncate, flush | wh_io | K maps file numbers, cuts pieces and accepts one completion per request |
| WorkerFiles, pool_files, visit, Host files, claim_writer, busy, allowance, FileLayer methods | wh_file, wh_status | Worker imports supply exclusive handles, synchronous visits and raw completions |
| Session, session_new, session_drop | wh_session | A worker owns the session until drop. Store and directory are opaque effects |
| input, details, options, pool, served | wh_session, wh_report, wh_config | K admits the loan, publishes result fields and consumes pending preparation once |
| open, close, destroy | wh_session | K gates operations on liveness and records repair and freshness |
| get, get_many, range | wh_session, wh_answer | K selects reads and visit order. Answer references expire at next input |
| commit, maintain, debt, debug rate | wh_session, wh_debt, wh_query, wh_rate | Acceptance charges the ledger before serving. Preparation failure stays separate |
| space, backpressure_count | wh_session, wh_report | K publishes three fields, including the absent allowance sentinel |
| build main, session_export, session_exports | wh_build, order and export scaffolding | K emits the Cargo directives. The host links the exact exported names |
| named example main, bound, refused | wh_named, wh_bound, wh_error | K applies edits and serializes the cases over the vendored memory store |

A refused write can change a length. Only a successful length read or a known cut restores certainty. A crash discards transient choices and reopens from the raw image. The host completes a synchronous request once and retains no K loan after return.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE, EXACT3_PIN and K_PIN set. The benchmark is rate lookup across varying file sizes. Compare alternating optimized runs by elapsed nanoseconds for identical sums and report working storage. No shipping replacement decision follows from this microbenchmark.

## What runs

The native test driver copies the store subtree under CARGO_TARGET_DIR. The original packet, debt and pool modules are replaced there by the corresponding files in oracle/adapter. The original tests and the reader's path import are unchanged. All of the pinned regular and hourly tests run. The worker-only modules run through the actual Wasm exports in Node. Browser and OPFS coverage is outside this run.

K owns the verified inventory prefix, uncertain-length bits, writer checks, reservations, alignment, charges and holds. One file effect completes before the next is requested. Stage numbers are local to each operation. The driver stores numeric state in backing loans across calls. It owns the physical Vec allocations, Rc and typed directory and store handles, callbacks, imports, exported pointer lifetimes, refusal strings and Rust API value construction. WebStore and Batch are actual dependency calls. The shared K source files under vendor are unchanged copies. The private helpers use a fixed source order. No compiler-generated bindings are tracked.

The host shim has 974 Rust lines in oracle/adapter. The Rust harness has 549 lines in oracle/*.rs. Python orchestration has 386 lines, the Node driver has 105 lines and there are 225 lines of K test helpers in oracle/replay.lsrk. These are scaffolding and excluded from port totals.

## Verification

* `./check.sh` compares the Rust oracle with committed input and answer vectors, runs the three K builds, checks Lean and freestanding Wasm, regenerates packets and file headers, and runs the adapter suites. The two long suites can take tens of minutes on a loaded host. The Rust tree must be the pinned workspace with its offline dependencies. The script uses the toolchain selected by the environment. Use Node, Python 3, Clang with wasm32, Cargo and rustc with wasm32-unknown-unknown installed.
* `./check.sh bench` prints paired samples for the named workload and writes oracle/bench.txt.
* The normal check injects six disjoint K faults and checks a witness for each. It separately skips each K entry in a control build of the adapter. The additional recorded kmutate sweeps use seed 31 and up to six mutations per file. To repeat one, for example, run `kmutate pool.lsrk --root . --max 6 --seed 31 --run 'python3 oracle/sweep.py pool' --out "$CARGO_TARGET_DIR/pool.tsv"`. Substitute the file stem in all three places. The check validates the recorded rows against their source lines.

The three-build differential covers selected transitions. The exhaustive run of the crate's own test schedules is native. An approval count identifies eliminated checks. Residual sites retain their runtime guards.
