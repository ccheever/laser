# Browser store host

This is an experimental port of exact-store-web-host. The mapping describes the target interface. See coverage.csv for what has passed. The cdylib has no public native module. The reader tests import the pool and rig by path. The collection host imports the worker modules by path.

| Rust surface | K entry or state | Ownership |
|---|---|---|
| debt BASE, PER, THIRD, FLOAT, SMALL, LIGHT, SHARE, FLAT, rate | wh_rate and debt constants | K prices a byte at the current file size |
| share | wh_share | K charges both entry and extent bounds |
| Debt, Default, Seed, open, charge, refuse, read, pay | wh_debt | Each session owns an opaque ledger including seen pace, credit, flight, held reply and stop flag. Only K changes it |
| resting, waited, lent, owed, state | wh_query | K reads one ledger without changing credit |
| invalid, Packet, new, keys, range, batch | wh_packet | K checks framing and limits before publishing borrowed offsets or edits. The caller keeps input alive |
| UNIT, FILES, PIECE, Seed, Pool, new, clone, seed | wh_pool, wh_config | Clones share one inventory. K owns slot transitions and determines storage growth |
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
| build main, session_export, session_exports | build and export scaffolding | Linker options and exported names belong to the target |
| named example main, bound, refused | oracle fixture | The memory store supplies named cases |

A refused write can change a length. Only a successful length read or a known cut restores certainty. A crash discards transient choices and reopens from the raw image. The host completes a synchronous request once and retains no K loan after return.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE, EXACT3_PIN and K_PIN set. The planned benchmark is rate lookup across varying file sizes. Compare alternating optimized runs by elapsed nanoseconds for identical sums and report working storage. No shipping replacement decision follows from this microbenchmark.
