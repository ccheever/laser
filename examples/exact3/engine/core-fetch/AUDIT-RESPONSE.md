# Response to the audits of engine/core-fetch

Two audits refuted the port. AUDIT.md was written on compiler 91ed8193 and
AUDIT-2.md on 2f0700f0. This file answers both. Each finding lists the
change and the check that now covers it. That check fails if the fault
comes back.

Each wrong answer below first became a vector. I watched it fail, then
fixed it. The vectors live in `oracle/regressions.rs`. That program links
the unmodified Rust crate (`reference`) and the K mirror (`candidate`), and
compares each answer by value, including refusal kinds and texts. It runs
inside `./check.sh` (`generated.audited`). It prints its comparison count
and exits 2 on any difference (`SHOW=1` prints every pair). The same
inputs also went into the fixtures the K suites replay
(`oracle/urls.tsv`, `oracle/probes/*.lsrk`).

A third audit (AUDIT.md of 2026-12-15, on 335a4d45) found the three
judged rows complete and listed gaps in the check and its cost. The next
section answers it. The whole check was then rerun on compiler 3214567e
(update 7). The counts are in `evidence.json` and in the summary at the end.

## Third audit: verified with gaps

| finding | change | covering check |
|---|---|---|
| C1: a clean check stopped at `vendored()`. Another lane had changed `engine/core-data/lib.lsrk` upstream, and the vendored copy was stale. | The joins never used that file or 12 other vendored files (`engine/core`, `engine/core-data`, `core-http/lib` and `matching`, `num` tests and helpers, `plan/types`). They are removed, so only joined files are vendored. The 7 base files equal the newest snapshot, now 007. | `vendored()` in `./check.sh` and `./check.sh k-only`: 7 base files equal 007, and 42 other files equal their sources |
| C2: `laser test` could not link on the audit host (macOS, `ld64.lld: undefined symbol: printf`) | None in the port. This is the host toolchain, and the auditor's own five-line program failed the same way. Every `laser test` stage passed on Linux x86-64 in the final run. | three-arm, messages and seeded-mutation stages of `./check.sh` |
| G1: `traced_calls` accepted an adapter that calls K on a dummy input and returns the Rust answer | The trace build can corrupt K's output. While the driver checks the entry named by `CORRUPT_ENTRY`, every binding flips each word and byte of its output slices and negates a boolean result. For each of the 12 entries the run must then fail with a difference in that entry, or stop. I reproduced the auditor's fault b in a scratch copy of the adapter. The trace still accepted it, but under corruption the run exited 0, so the new assertion refuses it. | `generated.compare`, `corrupted_k_output` in `evidence.json` |
| P1: long strings in request bodies took 50–84× Rust's time | The adapter lent 256 bytes and doubled, rerunning the whole build each time. It now lends room for the whole request on the first call: six bytes per argument byte, eight per word and 256 more. `order` gets two entries per field row. Retries remain for templates that repeat an argument. At 1.6 MB of `\u{1}é"`, K went from 322 ms to 37–92 ms, against Rust's 18–30 ms under heavy load. Reverse-sorted keys at N=2,000 take 1.6–4.5 ms against 0.6 ms. | regressions `P1 string {4, 4000, 1600000}` (values); `TIME=1` timings in `research.md` |
| P1: IDNA hosts 7–52× | Not fixed. Measured here at 1.4–10× (one label of 10,000 `é`, 4,000 `é.` labels, 40,000 ASCII labels), and all answers agree. Lending K's 32-bytes-per-byte room up front gave no clear gain in one measurement, so I reverted it. See `research.md`. | regressions `IDNA` cases |
| mutant `twice` (`w[14]==1` → `w[14]!=0`), called equivalent by the auditor | It is not equivalent at K's interface. On the errors pass the mutant frees the root list frame, and `t[21]` falls from 132 to 98 words. The listing adapter reads `t[21]` as the start of free words. | probe `test_fetch_graphql_errors_frame` (`[1]`, GraphQL, empty pointer: `t[21]==132`), checked against the mutant |
| mutant `neg-checked` (`bits=0-%value` → `0-value`, vendored `pull.lsrk:102`) | Equivalent. `base_read_number` is reached only through `base_pull` and `base_render_json`, and so only from `base_accept`, `base_json` and `base_json_pretty`, which neither fetch nor the adapter calls. | `mutation-survivors.tsv` |

The kmutate reports now record the compiler each file's sample ran under.
`select.lsrk` gained a probe, so it was swept again on 3214567e: the same 40
faults, all refused. The other ten files kept their text, vectors and tests,
so their 335a4d45 samples stand. `./check.sh` verifies each file's source
hash against its sample.

## Wrong answers

| finding | file | change | covering check |
|---|---|---|---|
| F1: a GraphQL reply with a non-object root was projected (`["ok"]`, `[1]`, `[false]`, `[[]]` at `/0`) | src/select.rs | `select.lsrk` `fetch_document`: when the row checks GraphQL errors (`w[14]==1`), a non-record reply projects only from an object root, as `Reader::root` does. | regressions `F1 decode`, `F1 flat`, `F1 page` (6 bodies, string, number, bool, enum and list types); grammar `graphql` entry, 1,000,000 typed replies |
| F2: request body errors followed sorted key order; duplicate names failed | src/lib.rs | `request.lsrk`: `fetch_check` validates in declaration order with an explicit stack (first error wins; 6 shape, 7 non-finite, 8 record arity, 9 shape refused by the plan). `fetch_json` emits keys from a stable merge sort (`fetch_sort`) and skips earlier duplicates, so the last one wins, as in `serde_json::Map`. | regressions `F2 {json,graphql} nested={false,true} duplicate={false,true}`, `F2 cyclic`; grammar `request` entry (random shapes with cycles, duplicate names, NaN and mismatched values), 1,000,000 |
| F2 (cyclic shape before a bad value): Rust reports the shape error of `z` | src/lib.rs | K now returns status 9 with the parameter index in `t[6]`. The adapter reports the text that K's `fetch_plan` (js/value) wrote for that parameter. | regressions `F2 cyclic`, `depth 61..67 {json,graphql}` |
| F3: `failure` panicked on a type id outside the plan | src/lib.rs | `oracle/adapter/http.rs` `report` reads the row name through `get`. For an absent row, K receives an empty spec and the raw index, and js/value's diagnostic in K writes `no type row 99`, as Rust's does. | regressions `F3` (plans with 0 and 3 types, bodies `1` and `!`) |
| F4: references and anchors with `:` in the first segment, and anchors with empty userinfo or extra slashes | src/select/paged/link.rs | `url.lsrk` is a state-by-state port of url 2.5.9 (scheme, special authority, userinfo, host through the grants IDNA, port, path, query, fragment, file and opaque URLs). `link.lsrk` `fetch_join` cleans and parses the reference against the base, as `Url::join` does. The anchor is joined without `authority_ok`, as in Rust. The link is still validated before the anchor drops it. | regressions `link` cases (`1abc://`, `a_b://`, `/C:/../x`, seven anchors, `<//>` with `anchor="1:b"`); `oracle/probes/link.lsrk` `test_fetch_anchor_spelling`; grammar `link` entry, 1,000,000 |
| F5: backslashes, a special scheme without `//`, and IDNA expansion beyond `16+4*len` | src/select/paged/link.rs | Same parser. `fetch_normalize` returns `FETCH_NONE` when the output does not fit. `oracle/adapter/paging.rs` doubles the buffer and retries, for normalization and for `fetch_link` (status 7). | regressions URL list (the four audit URLs and the 50 × `㍿.` host); `oracle/urls.tsv` rows; `oracle/probes/url.lsrk` `test_fetch_url_buffers`, `test_fetch_url_room`; grammar `normalize` entry, 1,000,000 |
| N1: `..` popped a drive-letter segment | src/select/paged/link.rs | `fetch_segments` keeps a Windows drive-letter segment, as url's `last_slash_can_be_removed` does. | regressions (`C:/../x`, `a/C:/..`, `C\|/../x`, `c:/./../x`, `:08080/C:/../C:#é`); `test_fetch_url_paths` |
| N2: an empty port before trailing whitespace or C0 | src/select/paged/link.rs | `fetch_authority_ok` tests the raw string (first `://`, no `@`, no trailing `:`) before `fetch_clean` trims, in Rust's order. | regressions (`https://a.b: `, `https://a.b:\x0c`, ` https://1.2.3:\x0c`, `\nhttps://a.b.: `, `https://a.b:`); `test_fetch_raw_authority` |
| Grammar (this round): a next URL whose path contains `user@host`-like text kept its userinfo in the origin | src/select/paged/link.rs | `fetch_origin_copy` writes `scheme://host[:port]` without userinfo, as `Url::origin` does. | grammar `link` entry; `test_fetch_protocol_origins` |

## Limits, panics and cost

| finding | change | covering check |
|---|---|---|
| F6: quadratic key emission in `request` (195× Rust at N=2000) | `fetch_sort` is a bottom-up merge sort over an index slice the host lends (`order`), O(n log n). The host doubles `order` on status 1. | regressions `F6 reverse {200,500,1000,2000}` (values); timings in `research.md` |
| F5 capacity: fixed `16+4*len` output | retry on `FETCH_NONE` / status 7 (see F5) | as F5 |
| F3 panic | see F3 | as F3 |

## Accepted mutations

| mutation | where | answer |
|---|---|---|
| m4 / M-a: drop `dst[j]==0` from the header refusal | `request.lsrk` header check | `oracle/probes/request.lsrk` `test_fetch_header_breaks` (NUL, LF and CR refuse with 5; 0x01, TAB, VT, FF, 0x0e pass) refuses it on all three arms; regressions `M-a` (`a\0b`, `a\rb`, `a\nb`, `a\tb`, `ab`) refuse it against Rust. |
| m5: `base+stack[0]>=64` → `>=65` | `vendor/engine/core-http/json.lsrk:258` (`http_skip_gate`) | Unreachable. Fetch calls one core-http function, `http_string`. Neither the K sources nor the adapter call `http_skip_gate`, so the changed program gives the same answer for every fetch entry. Recorded in `mutation-survivors.tsv`. The limit Rust applies to request shapes is js/value's `plan.lsrk`, reached through `fetch_plan`. The regressions `depth 61..67` cross it on both sides (request and failure). |
| m6: `base+depth>=64` → `>=63` | `vendor/engine/core-http/json.lsrk:207` (`http_skip`) | As m5. |
| m8: `base_subtract` borrow `-%` → `-` | `vendor/base/006` (`base_subtract`) | `oracle/probes/bound.lsrk` `test_fetch_base_borrow` (`[0,0,1] - [1]` borrows through two limbs). It traps under the checked `-` on every arm. |

The auditor's mutations were samples, so `kmutate` ran on each of the 11 implementation files (`oracle/mutate.sh`, seed 1, 40 faults per file, compiler 335a4d45). The first pass let 31 faults through. Six were already recorded as equivalent. Fifteen are now refused by new probes:

- `select.lsrk`: `test_fetch_cursor_token_limit`, `test_fetch_spelled_room` and `test_fetch_open_room`.
- `request.lsrk`: `test_fetch_reason_texts`, `test_fetch_print_fit`, `test_fetch_template_names` and `test_fetch_header_room`.
- `url.lsrk`: `test_fetch_url_edges`.
- `link.lsrk`: `test_fetch_link_edges`.

Each new probe was run against the mutant it targets, and it fails there. The link inputs were also added to the regressions and match Rust. The other ten are equivalent changes, with an argument in `mutation-survivors.tsv`. The final sweep: 440 sampled, 424 refused, 16 equivalent (`oracle/km/summary.json`). `./check.sh` verifies those reports against the sources, the ledger and the pin (`oracle/record.py`).

## Check, portability and rules

| finding | change | covering check |
|---|---|---|
| AUDIT.md "Check rerun": `generated.rs` did not link the thin-LTO release rlibs | `check.sh` exports `CARGO_PROFILE_RELEASE_LTO=false` (R2). | `./check.sh` |
| Lane paths | `check.sh` and every script it calls take `LASER`, `K_PIN`, `RUST_TREE`/`EXACT3_BASE`, `EXACT3_PIN`, `RUSTUP_TOOLCHAIN` and `CARGO_TARGET_DIR` from the environment. No script names a lane path (grep in `check.sh` and `oracle/`). `oracle/*.py` parse with Python 3.9 grammar. | `./check.sh` |
| R9: the check fails when K is skipped | `generated.traced_calls` requires each entry to return from K at run time, and 12 `SKIP_ENTRY` builds must each be refused. Since the third audit, corrupting K's output must also change each entry's answer (G1). | `evidence.json` `rung2.generated` |
| R10: serde derives | None in `oracle/adapter` (grep). | grep |
| R11: a million generated inputs per parser entry | `oracle/grammar.rs`: seeded xorshift grammar for URLs, Link headers, requests and GraphQL replies, 1,000,000 per entry against unmodified Rust. It prints the first differing input, and the outcome classes are checked to sum to the count. `oracle/generated.rs` keeps 1,000,000 per entry for its 12 entries. | `evidence.json` `rung2.generated.audited` |
| R12: refusals, panics and limits | F3, F5, F6 and the depth limit above; panics in either library are caught and printed with the input. | regressions, grammar |
| R13: vendored base | `oracle/run.py` `vendored()` requires each `vendor/base` file to equal the newest snapshot (now `007`; the directory keeps its name `006`, and its 7 files are unchanged between the two snapshots), and every other vendored file to equal its source under `examples/exact3`. It prints both counts and fails otherwise. | `./check.sh`, `./check.sh k-only` |
| Committed generated K | The joined K builds from committed sources: `./check.sh k-only` needs no Rust tree. | `./check.sh k-only` |

## Rows

| file | before | now | what Rust still does |
|---|---|---|---|
| src/lib.rs | partial | complete, 3 | binds the const FetchLink callbacks, encodes plan rows and argument Values into words, materializes HttpRequest and Failure |
| src/select.rs | partial | complete, 3 | materializes published Values |
| src/select/paged/link.rs | partial | complete, 3 | lends URL scratch and doubles it on K's status 7, materializes failure tags |
| other source rows | complete, 3 | complete, 3 | unchanged; see `coverage.csv` |

## Summary of the final run

`./check.sh` from a fresh clone at da457cf8d3, compiler 3214567e, new
CARGO_TARGET_DIR and empty LASER_CACHE_DIR: exit 0 in 3,201 s on a machine
at load average 140–240. `git status` in the clone was clean afterwards.
The evidence is the committed `evidence.json`. Later commits change only
documentation and that file.

- Lean: main 2,085/4,157, diagnostic 1,064/1,763, replay 2,129/4,244, portable and diagnostic wasm32 as main and diagnostic.
- Control 32/0 and origin-control 177/2. Rung 3 is the same through K.
- Three-arm suite 629/629 and messages 22/22. Native and Wasm replay 464/464 each.
- Generated comparison: 1,000,000 per entry for 12 entries. All 12 entries returned from K, all 12 bypasses were refused, and corrupting K's output changed the answer of each of the 12 entries.
- Regressions: 105/105. Grammar: 1,000,000 per entry for 4 entries.
- Seeded mutations: 40/40. kmutate: 424 of 440 refused, 16 equivalent (select on 3214567e, ten files on 335a4d45).
- Vendored: 7 base files equal snapshot 007, and 42 other files equal their sources.
