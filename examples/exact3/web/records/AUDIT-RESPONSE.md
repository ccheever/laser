# Web records audit response, round 3

This answers the round 2 audit (`AUDIT.md` of 2026-12-15, findings F6 to
F8, question Q4 and the stale vendored copies). The answer to round 1
(its F1 to F5) is in commit 34d31a5e4 and the round 2 file before this
one (`git show c56a81612a:examples/exact3/web/records/AUDIT-RESPONSE.md`);
its regression cases stay in the replay and the differential.

Everything below ran on compiler `3214567e` (Update 7, `$K_PIN`), the
Exact3 pin `fa6a2bcc`, rustc 1.100.1, Linux x86-64. The counts are
those of the committed [evidence](evidence.json): see "Check run".

## F6 · The exact catalogue id was unguarded

Mutant N4 (`diagnostic.lsrk`, the exact compare of `id` with
`contract-module-target-unsupported` made a prefix compare) passed all
385 replay tests.

- The harvest ([harvest.rs](oracle/harvest.rs), `compiler_id`) now records
  Rust's answer for the auditor's input: pass `""`, message `/: `, span
  (2,5,3), app `//app`, file `//app/.x`, with the id one letter short,
  exact, and one letter long (`contract-module-target-unsupportedx`).
  Rust gives `web.input-invalid` for the short and long ids. The three
  vectors replay on native O3, ASan/UBSan, Pilot and Wasm.
- N4 is in `oracle/faults.py` as `audit_faults` entry `compiler_id`; the
  check applies it on its own and requires the named test to fail. With
  N4, `test_web_records_compiler_id_299` (the long id) fails on all three
  native and Pilot arms.
- The differential ([differential.rs](oracle/differential.rs)) draws the
  id from exact, one short, one long and `input-{x}` (a quarter each) in
  its 1,000,000 compiler cases, and its fixed grid now runs every cell
  with id `x` and with the long id (5,600 cells, was 2,800).
- `diagnostic.lsrk` was swept again with `kmutate --fast` (see
  "Mutation sweeps").

## F7 · `ir_hash` did not identify the IR

`lsri_hash` in the generated header is an ABI identifier: it does not
change when only a function body does. The evidence no longer calls it
an IR digest.

- [join.py](oracle/join.py) `build_hashes` records, per module,
  `header_lsri` (the header value, under its own name), the sha256 of
  each emitted C unit with only the `command:` comment line removed (it
  holds the absolute input path), and the sha256 of `librecords.a`.
- [run.py](oracle/run.py) builds the join twice in separate directories
  and requires equal C and header hashes, then builds the auditor's N4
  join (one body line changed) and requires its `records.c` hash and
  archive hash to differ from the committed build's. Both comparisons
  are asserted again by `./check.sh compare` from the evidence. They
  are `native.generated_c_sha256`, `native.rebuilt`, `native.archive_sha256`
  and `native.prefix_control` in the evidence.
- The comment at `join.py` that called the header "the module's complete
  IR digest" is gone, and README "Shared modules" says what each hash
  identifies.

## F8 · The stock server count differed between hosts

The one server failure was
`sdui_demo_runs_all_three_routes_live_in_chromium_with_zero_csp_errors`
(`sdui/server/tests/sdui_demo_e2e.rs`). It binds two loopback ports at
line 305 before anything else, and returns early with a pass at line 360
when `node_modules/playwright-core` is absent. The check ran every suite
under [offline.py](oracle/offline.py), which made `socket(AF_INET)`
return EPERM, so the bind at line 305 panicked on this host. The
auditor's run passed it, so on that host the bind succeeded.

- Both server suites (stock before install, and with the adapter) now
  run under `offline.py --bind-only`, which allows sockets and binds
  and refuses `connect`, `accept`, `accept4`, `sendto`, `sendmsg` and
  `sendmmsg`. The bind no longer depends on the host's socket rules.
- The check records, per server suite, the demo test's outcome, the
  runner, and whether `playwright-core` and a Chrome binary are present
  (`integration.*.demo`), and [stock.py](oracle/adapter/stock.py)
  requires the same runner for stock and adapter and an `ok` demo when
  a suite has no failure.
- I could not reproduce the auditor's host. The point stays open as the
  coordinator says: this response shows the stock and adapter results
  on this host under the same runner, nothing more.

## Q4 · The rendered diagnostic above `u32::MAX`

The adapter asserted when the rendered diagnostic would exceed
`u32::MAX` bytes, where Rust answers.

- K gains `web_records_diag_part` ([diagnostic.lsrk](diagnostic.lsrk)),
  which copies one piece of a long string field and keeps, in a
  four-word state, the byte length so far, the app-pass mode and the two
  offsets of the first `": "` after a leading `/`, also when the
  separator straddles two pieces. Offsets are `u64`; a piece that would
  overflow the running length is refused with `-3`.
- When the message, fix or id is 1 MiB or more,
  [the adapter](oracle/adapter/diagnostic.rs) renders the fixed fields
  through the ordinary K call and moves the long fields through K in
  1 MiB pieces. The pointer and remedy are cut at the offsets K returns.
- Tests: `test_web_records_diagnostic_piece` in the replay (refusals for
  a short state and short output, the separator split across pieces,
  offsets past 2^32, the overflow refusal); in the installed adapter,
  `web_records_large_refusal_over_u32` (4,294,967,298 rendered message
  bytes), `web_records_large_refusal_raw_field` (a 2^32-byte field),
  and `web_records_large_refusal_parts` (pieces at `PART-1`, `PART`,
  `PART+1`, both passes, a separator at each piece boundary, an id over
  1 MiB). All compare the whole typed diagnostic with the pinned Rust.
- The differential cuts every one of its 1,000,000 compiler messages at
  a generated byte (inside a scalar or the separator included) and
  compares the two pieces' bytes and offsets with Rust's `split_once`
  (`diagnostic_parts`, 1,000,000 matched).
- A `parts` seam answer is marked and discarded like the other three:
  the installed probe fails without K's answer.
- What remains: the file path and the file text read for the range are
  each passed whole and must fit a `u32` slice. The coverage row says so.

## Stale vendored copies

`vendor/diag/types.lsrk` and `vendor/op/{diag,envelope,records}.lsrk`
were refreshed from their publishers (commit a0bc7f35bf); `cmp` with
each publisher is equal. The seven `vendor/base` files equal snapshot
007, the newest, which the check prints (`base/refresh.py`).
`$KPORT/STALE-BASE.tsv` lists nothing for this directory.

## Also in this round

`build_fields.lsrk` now refuses a receipt whose publication object
repeats `open_reused`, `reinstalled`, `plan_replaced_in_place` or
`live_plan_revision`, even with a null value, as Rust's derive does.
Four new `receipt_raw` vectors come from the Rust harvest
([receipt.rs](oracle/receipt.rs) `product_cases`), and the differential
covers them.

## `check.sh` from any checkout

`check.sh` no longer reads `LANE_ROOT`. It takes the Rust tree from
`RUST_TREE`, else `EXACT3_BASE` from `~/k-port/env.sh`, requires `LASER`,
`LASER_PIN` and `EXACT3_PIN`, and puts build output under
`CARGO_TARGET_DIR`, else under `TMPDIR`. No script names a lane or an
absolute path. Generated K (`linked/private.lsrk`, `order`) is committed
and the check asserts it equals a fresh join.

## Mutation sweeps

Only the two K files whose text changed were swept again, each with
`kmutate --max 40 --jobs 2 --fast` (the file's own replay group on Wasm)
and `--run` (the whole replay on the three native and Pilot arms), on
compiler `3214567e` ([sweep.py](oracle/sweep.py)).

- First pass: `diagnostic.lsrk` 37 of 40 refused, `build_fields.lsrk`
  39 of 40. The new survivors were real gaps:
  - `diagnostic.lsrk:145`, either `or` made `and` in the UTF-8 guard of
    `web_records_compiler_refusal`. The replay had no call with exactly
    one malformed field. `test_web_records_compiler_utf` now sends a
    malformed pass, then a malformed id outside the app pass (where the
    writer never sees the id, so only the guard refuses it), then a
    malformed message, each with the other two valid, and the all-valid
    call. Both mutants fail it.
  - `build_fields.lsrk:71`, `diff==0` made `true` in the ordered merge
    of prior inputs. The only vector with several keys sorted to the
    same result. `test_web_records_fields_prior` now also loads two
    distinct keys out of order (`c`, then `a`) and checks the count,
    each kind and the pool bytes. The mutant drops `c` and fails.
- Second pass, after those tests: `diagnostic.lsrk` 39 of 40 refused,
  `build_fields.lsrk` 40 of 40. The one survivor,
  `diagnostic.lsrk:104` `n<0` to `n<=0`, keeps its line in
  [mutation-survivors.tsv](mutation-survivors.tsv) (a catalogue name is
  never empty).
- `mutations.json` stores, per swept file, the compiler pin and an
  `inputs_sha256` over every K file of the group, the shared and
  vendored K, the vectors and every script the sweep runs
  ([sweep_inputs.py](oracle/sweep_inputs.py)). `check.sh` checks those
  hashes instead of sweeping again, and fails if a swept file's inputs
  changed. The other 17 files keep their recorded sweeps and the pins
  they ran under, since their text did not change.
- Three reasons left `mutation-survivors.tsv` (`diagnostic.lsrk` 118 and
  163, `build_fields.lsrk` 138), because the new sample of 40 did not
  draw those faults. The summary refuses a reason with no survivor.
- Totals over the 19 files: 712 seeded, 702 refused, 10 survived, all
  explained.

## Check run

`./check.sh` ran unedited from a fresh `git clone` of this branch, with
`lane-env.sh` sourced and `LANE_ROOT`, `LANE` and `RUST_TREE` removed
from the environment. It took the Rust tree from `EXACT3_BASE`, exited 0
and took 23m25s at a load of about 120 on 96 threads. The results are
in the committed [evidence](evidence.json), and `./check.sh compare`
passes on it in this checkout.

| Stage | Result |
|---|---|
| vendored base | 7 files equal snapshot 007 |
| sweep identity | `diagnostic.lsrk`, `build_fields.lsrk` verified against `inputs_sha256` |
| harvest | regenerated `vectors.json` equal to the committed 304 vectors (297 before, plus 3 `compiler_id` and 4 `receipt_raw`) |
| replay | 394 passed, 0 failed on native O3, ASan/UBSan, Pilot; Wasm 394 |
| lane faults (`broken.lsrk`) | 28 faults, 174 failing tests, each fault's test named |
| audit faults | 7 of 7 refused one at a time (N4: `test_web_records_compiler_id_299`) |
| Lean | native 1,044 of 1,987 sites approved; Wasm 3,764 of 4,924 |
| identity | rebuild equal on `generated_c_sha256` and `header_lsri`; N4 build: same `lsri_hash`, different `records.c` and archive hash |
| ABI negative controls | 39 of 39 entries refused (38 before, plus `web_records_diag_part`) |
| diagnostic skip / discard | 3 of 3 skips caught by the trace, 3 of 3 discards fail |
| seams marked / original | `plan`, `table`, `inputs`, `parts` ok / all four FAILED |
| large diagnostics | 4 passed (2 GiB rendered, 4,294,967,298 rendered message bytes, piece boundaries, 2^32-byte field) |
| provenance tests (`--include-ignored`) | 9 passed, every case reached K |
| differential, seed 0x5eed | 12 streams x 1,000,000 matched; grid 5,600 |
| `exact-static-web` | 1,033 passed, 51 failed, 250 ignored; 50 match the lead's stock log and 1 the stock `authored_data` rerun; 0 unexpected |
| stock `exact-sdui-server` | 40 passed, 0 failed (demo `ok`, `playwright-core` absent) |
| `exact-sdui-server` with adapter | 40 passed, 0 failed (demo `ok`) |
| stock gate | passed; `suites_passed` false because the web suite fails in stock too, so no rung 3 |

Not rerun here: the auditor's other host, the 11 `kmutate` sweeps of
unchanged files (their recorded results and pins stand), and the 1M
differential against the N4 library. The replay refuses N4, and so
does the audit-fault stage of the check.

## Coverage

Unchanged and, as far as I can tell, what the auditor would now find:
`diagnostic.rs` complete, rung 2. `build_record.rs`, `provenance.rs`
and the three `tests/support` files are partial, rung 2, with the
remainder named in each row. `provenance_tests.rs` is replayed, rung 2.
No row claims rung 3: the stock web suite does not pass.
