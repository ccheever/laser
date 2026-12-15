# Response to the independent audit of `logic/abi`

The audit (`AUDIT.md` in the lane root, model `neon`, laser revision `aa1a78cb3`, compiler `2f0700f0`) gave the verdict **VERIFIED WITH GAPS**. It confirmed all four coverage rows: `draw.rs` and `lib.rs` complete at rung 3, and both test files replayed at rung 3. It listed four findings. Each is closed below, and the table names the check that now covers it. Everything was rerun on compiler `9d7587d8` (Update 4) after merging `origin/port/exact3`. The results are in `evidence.json`.

| Finding | What changed | Check that covers it |
|---|---|---|
| F1. `M3_prefetch_process` survived (`read.lsrk:179`, the `exact-process:` prefetch refusal) | `oracle/extra.rs::raw_prefetch_process` sends a raw `call_reply` prefetch for `exact-process:`, `exact-process`, `exact-process:x` and `https://x`, so the guard has a vector on each side. Rust refuses the first with `exactPrefetch requires a plain HTTP read` and accepts the others. The audit's mutation is row 97 of `oracle/mutations.tsv`. | Replay in `laser test` (three arms), Wasm replay, and the seeded-mutation stage, which must refuse all 97 rows. |
| F2. `check.sh` passed with the eleven public free functions replaced by plain Rust | New route stage (`oracle/routes.py`, `oracle/routes.rs`). It is built as a Cargo example of the untouched crate and links a copy of the generated K bindings with a counter after each successful K call. All 18 adapter entries (the eleven free functions, `Session::{new, output, dispatch, draw, exported_draw}`, `Recorders::default` and the export guard) must reach K and match unmodified Rust. For each of the eleven free functions (the substitution the audit made), a negative control returns the Rust answer at that entry instead, and the stage must fail with `bypassed K`. The eleven refusals are recorded as `rust_substitutions_refused`. The seven `Session`, `Recorders` and export-guard entries are held by the same per-call K events, but have no substitution control of their own. | Route stage of `./check.sh`, which fails if any entry skips K or any control passes. |
| F3. No grammar-based differential (R11) | `oracle/grammar.rs` runs inside the route stage: a seeded generator (SplitMix64, `0x7d341b2918cd5093`) for each of the seven decoders, 1,000,000 distinct inputs each, comparing K with unmodified Rust. The inputs cover all tag bytes, truncation, corruption, invalid UTF-8, bad counts, nesting at the depth limit, special float bits and the pair `MAX_MESSAGE`/`MAX_MESSAGE+1`. It compares results, refusal texts, Store effects, published output and, new in this round, the number of `grants()` observations. The first differing input is printed. | Grammar stage of `./check.sh`; per-decoder accepted/refused counts are in `evidence.json` under `grammar`. |
| F4. Literal test counts in `oracle/check.py` (R12) | The driver no longer asserts any count. It takes the set of `tests::` and `socket_tests::` names from the stock Rust run, requires the traced run and the rung-3 run to pass exactly that set, and records the header-vector count it reads. | `cases_in()`, `traced==original` and `integrated==original` in `oracle/check.py`. |

## The rest of the mutation survivors (steer item 2)

The audit sampled 11 mutations; the steer asked for the rest. The earlier scan sampled 40 faults per file. This round ran `kmutate` exhaustively (`--max 100000`) over all twelve implementation files: 3,067 faults. Every codec module's command now includes the native boundary probe (`oracle/mutate.py header`), because the 16 MiB inputs live there. The previous command left the probe out for `decode.lsrk`, so three real refusals were reported as survivors.

| | faults | refused by the scan | survived the scan | of those, refused by new vectors and tests | of those, equivalent |
|---|---:|---:|---:|---:|---:|
| 12 files | 3,067 | 2,917 (plus 1 non-termination) | 149 | 112 | 37 |

Per-file counts are in `oracle/scan.tsv`, and every survivor's final status is in `oracle/scan-survivors.tsv`. The 37 equivalent changes each have a line in `mutation-survivors.tsv` giving the reason; a script checked that the two lists match exactly. The one timeout (`read.lsrk:58`, `depth-=1` → `depth-=0`) makes the value walk loop forever where Rust terminates; the replay cannot finish, so the change counts as detected.

What closed the 112:

- **Rust vectors through public entry points** (`oracle/extra.rs`). The previous session's UTF-8 cases called Rust's private `read_result`, which the harvest does not trace, so they produced no vectors. They now go through `call_reply`, `Session::dispatch`, `overlay_reply` and `unit_reply`. The new cases cover: text versus raw fields in HTTP requests, protocols, long polls, error texts, storage and surface results; duplicate protocols at positions 1 and 2; nested lists with siblings; value tag 8 at depths 62 to 65; names before the grants observation; socket-op, close, overload and outcome text; truncated socket-turn rows; target indices at `u32::MAX` and one past it; buffered socket lookups; an unsupported socket op; a failed activation; raw request bodies and storage payloads; long polls with body files; mixed `rtl`/`p3` draw flags; and an `Err` reply whose text starts with the Unit tag byte.
- **K tests of the host contract** (`oracle/edges.lsrk`, partly generated by `oracle/utf8_edges.py`). A text field the adapter lends to `labi_encode` comes from a Rust `String` and cannot be invalid from Rust. So for each encoder text site, a complete descriptor must encode and the same descriptor with that one field pointing at `0xff` must be refused with 57. Further tests pin the first-error-wins writer invariants, the codes that have no message text, the exact-size loan, the permission and ticket layouts, the reply op bound, and the header mode.
- **Native boundary cases** (`oracle/boundary.rs`). A descriptor refused after more than 16 MiB of measured output must keep error 57 instead of the size error 20. This covers `encode.lsrk:108`, `encode.lsrk:165` and `write.lsrk:263`.
- **Two wrong test expectations fixed.** The previous session's uncommitted edge test had a draw payload two bytes too long and expected code 3 where K correctly reports `PLAN_TRUNCATED`. A snapshot test reused a writer that already held error 57, so its out-of-range case passed without running.

## Rows that Rust still serves (steer item 2, last sentence)

No row was lowered. The audit found no claimed work done in Rust. The adapter still owns only foreign host objects (`DataSource`, `Store`, `Plan`, `Value`, `Context2d`), raw pointers, the export macros, and one immutable `Vec<u8>` snapshot of the published output behind `Session::output`. That snapshot remains because K cannot lend an owner's arena: `BLOCKERS.md` reproduces the limit on `9d7587d8`.

## Portability and standalone build (steer item 3)

`check.sh` names no lane or absolute path. It takes `LASER`, `RUST_TREE`, `CARGO_TARGET_DIR` and the pins from the environment, sets `CARGO_PROFILE_RELEASE_LTO=false`, and uses no Python feature newer than 3.9. `./check.sh k` builds and replays the committed K with `RUST_TREE` unset. All K, including the vendored copies, is committed. The check also fails if a vendored base file is not the newest snapshot (R13), and records whether each vendored plan and seam file still equals its sibling port.

## Coverage (steer item 4)

`coverage.csv` is unchanged: `draw.rs` and `lib.rs` complete at rung 3, and `tests.rs` and `socket_tests.rs` replayed at rung 3. Its line counts equal `wc -l` of the reference, and the check asserts that.
