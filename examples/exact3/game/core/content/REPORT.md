# Game core content report

K now owns the read protocol in look_read.rs, including the decision
to request a decode or clone and the response to a failed operation.
The caller supplies the game constants and performs those typed operations.
Together with authoring/command_value.rs this makes two complete sources.
Three source files and one Rust test file remain partial.

## Coverage by highest evidence

| Rung | Files | Assigned Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 9 | 3720 |
| 4 | 0 | 0 |

Rung 3 covers the runtime behaviors named in coverage.csv and README.md.
The totals include mixed files with substantial remaining Rust.

| Status | Files | Assigned Rust lines |
|---|---:|---:|
| Complete source | 2 | 262 |
| Partial source | 3 | 1644 |
| Replayed tests | 3 | 1284 |
| Partial tests | 1 | 530 |

## Evidence

Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, rustc 1.100.1,
Laser 2f0700f0c59dbe568fb89bcc0548a577065dcede. The group check
`./check.sh` passed. Its receipt is evidence.json. The production join
also builds with `./check.sh build` without the Rust checkout.

* Native64 and wasm32 passed Lean and release builds. Each has 1,947
  approved sites and 1,562 residual. The 140-source game core aggregate
  passed `../check.sh build` on both targets with 4,927 of 9,050 approved.
* The final K replay passed 439/439 on native optimized, native sanitized
  and Pilot. All 95 targeted mutations failed. The three isolated bounds
  cases passed and four guard removals failed. Two bounds cases overlap
  the main replay. The final kmutate samples refused all 44 edits across
  six production files with zero timeouts. Seven initially survived.
  See oracle/sample-2f0700f0.tsv and research.md.
* All 418 recorded rows matched byte for byte. Five seeded series of
  one million comparisons each agreed with unmodified Rust. They cover
  command messages, look-part decoding and admission, primitive codecs
  and declared keys. All 16,384 additional native decimal comparisons
  and 176 Wasm calls passed.
* Unchanged Cargo tests passed through runtime bindings. Core passed
  887 with 19 ignored. The real dependent exact-game-scene passed 127
  with 2 ignored. No failures. All 55 assigned cases passed. The trace
  observed K on 18/19 content, 27/27 initializers, 4/4 bake and 5/5 rows.
  Eight negative runs detected a skipped K implementation, once for
  all group bindings and once for each of seven individual bindings.
* The offline repository gate passed 22/22 budget tests, issue checks
  and 1,637 references across 24,877 files. Independent local ledger
  checks verified paths, line counts, traces, unchanged Rust tests and
  the joined source and vector hashes.
* Nine checksum-matched pairs of 20,000 content hashes using the latest
  archive gave median Rust 5.79 ms and K 7.72 ms. Combined process peak
  RSS was 9,984 KiB. See oracle/benchmark-requests.txt. The prior baseline
  used the same compiler and a busier host. Shared-host timing varies.

## Remaining work

The ranges and minimal probes are in BLOCKERS.md and repro/. The
percentages count mixed source ranges still affected by the boundary.

1. In src/authoring.rs the game supplies typed reflection, generated
   metadata and construction of the public object graph. K expands tool
   keys, encodes candidate nodes and chooses interned indices. The open
   Listing interface affects 294/660 lines (44.5%).
2. In src/content.rs K requests the check, hooks and session preparation
   and consumes failures. Host-owned open callbacks, typed history roots,
   deferred publication, fault effects and error delivery still affect
   455/671 lines (67.8%). The closed Blob session and u32 publication
   have separate rung 2 tests.
3. In src/look_rows.rs K owns transport encoding and decoding, row work,
   lookup and reader selection. The game-specific decoder table and
   Rc<dyn Any> value lifetimes affect 53/313 lines (16.9%).
4. The no-content case in tests/content.rs exercises Checkpoint::open
   without calling a content entry. The History join lacks the named
   implementation. This affects 8/530 lines (1.5%).
5. The separate `python3 ../oracle/ledger.py --groups` command still
   stops before Content with
   `AssertionError: ('delivery', '378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe')`.
   Delivery's older receipt needs renewal for the combined ledger.

## Earlier failures and process deviation

The failed first comparison at byte 58,769 of the vector stream, the
escaped counter inversion, the seven sampled survivors and the compiler
and adapter diagnostics are recorded in research.md. After the additional
regression tests, the K replay stage was rerun on the same freshly built
join and captured Rust vectors during the Cargo run. It replaced the
436-case, 90-mutation replay with the 439-case, 95-mutation result
before the receipt was issued. No compiler edits, pushes or installs
were made.

The first npm check in the earlier pass triggered an automatic npm
version GET to registry.npmjs.org/npm, contrary to the lane's network
restriction. Subsequent npm runs used offline mode with the notifier
disabled.
