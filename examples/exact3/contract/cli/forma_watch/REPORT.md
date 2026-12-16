# Forma watch lane

Keep shipping Rust. All five assigned test files have watch-input
coverage. Each of the three source files still needs a producer.
There is no complete file replacement, adoption claim or rung 3 result.
The [ledger](coverage.csv) counts assigned Rust lines. It gives no
credit for harness or adapter code.

| Rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 0 | 0 | No untouched inputs |
| 1 | 5 | 2,010 | Replayed test files |
| 2 | 3 | 1,933 | Partial source files with differential evidence |
| 3 and 4 | 0 | 0 | No integrated replacement or independent review |
| Total | 8 | 3,943 | |

## Changes since the compiler rerun

* **forma_retention_reuse.rs** moved from 25/26 direct cases to input
  coverage for 26/26. The last case compares library builds. Its six
  pairs now also send both versions of each fixture through the K file
  digests and retention writer. Rust retains the build assertions.
* **forma_limits.rs** moved from 4/8 direct cases to input coverage for
  8/8. The four library-only setups now replay five snapshots, including
  both the axis and when limits. Rust still tests build limits and time.
* **forma_walk.rs** now uses K to write the whole retention key, including
  escaped strings, metadata, condition lists, ranges, axes, exports and
  fallback SHA-256. K also sorts module paths, sorts and deduplicates
  observed inputs, keeps the first spelling of equal paths and writes
  the params key. Rust supplies parser leaves and live graph objects.
* **forma_scrub.rs** now gives file, digest, token and CSS bytes to a
  K-managed open-addressed table. K owns IDs, byte offsets, admission
  and rebuilds. Rust retains the planner, snapshot and reply.
* **forma_check.rs** now keeps job identity, the latest pending payload,
  key and print bytes and path IDs in K. One operation interns inputs,
  advances the checker, releases dead bytes and remaps live IDs.
  Rust still constructs OS channel messages and invokes the compiler.

The [assigned case trace](oracle/trace.json) records 42 direct native
hits in 47 tests. These include all five batch, two scrub and six cache
tests. The [additional replay](oracle/input-replay.json) compares the
other five setups with unmodified Rust functions on 17 snapshots, five
file digests per snapshot and one assembled key each. The supplemental
fixture is built in scratch after the original suites. The [private
tests](oracle/private.json) complete the watch entry list.

## Verification

[Evidence](evidence.json) records both pins, the host, commands, stages,
hashes and counts. The unchanged gate on 3214567e is commit 7bb9ba6c13.
It passed 35 tests per target. The intermediate gate in 7789a3b539
recorded 45 tests per target, 31 watch bindings and 56 focused Cargo
passes on each side. The final gate includes the path ordering changes
and the extra session boundaries.

* All 53 tests passed on native O3, ASan/UBSan, Pilot and Wasm.
  Lean approved 859 native sites with 540 residual and 1,824 Wasm
  sites with 600 residual. All three dependency examples passed
  separately on the native and Pilot arms.
* Fixed observations include nine scanner inputs, 41 retention values,
  160 checker events, 320 freshness decisions and 18 slot histories.
  The native comparison includes 13 filesystem snapshots, all 1,112,064
  Unicode scalar values and one million each of row values, retention
  values, metadata stamps, pool inputs, checker events and path lists.
  No watch ABI parameter is floating point. The classifier recognizes
  numeric text without returning a floating-point number.
* All 33 watch bindings were observed in the binaries. For each binding,
  the probe rejected both a skipped call and substitution of the expected
  Rust scalar after a call. The controls cover the return boundary.
  They cannot establish ownership of higher-level Rust callers.
* Across ten files, 395 of 400 seeded changes were refused below the
  timeout. Four had [equivalence explanations](mutation-survivors.tsv).
  One unchanged historical retention fault stopped after 304 seconds.
  Its result is carried separately from timely refusals. The six
  unchanged hashes were retained. The four new modules used two jobs,
  40 changes each, fixed-vector fast stages and no timeouts.
* Both focused runs passed 56 tests. Stock and adapted Contract each
  passed 2,274, failed the same 118 by name and ignored two. The
  dependent exact-agent-mcp passed all 19 tests on both sides. Both
  broad Cargo commands exited 101. The comparison gate exited zero.
  [Suite details](oracle/suites.json) include names and failure excerpts.
  The dependent links the library and cannot itself drive this private
  CLI worker. Neither broad suite was green.
* The two repository checks exhausted the 60-second limit at
  `LLP references and metadata: spawnSync python3 ETIMEDOUT`. Seven
  budget categories, 22 cap tests and issue format passed. Running
  ref-check separately passed 337 LLP documents and 2,475 references.
  The aggregate npm gate remains red.
* The [scanner triples](oracle/bench.tsv) show a paired median K/Rust
  ratio of 1.355 with range 0.258–2.918 and 512 bytes of caller backing
  per arm. This does not establish parity. [Research](research.md)
  records storage costs and the remaining integrated measurement work.

## What still blocks completion

* **Walk, 789 lines.** A design-only edit needs the live graph tail
  and params generation. The graph group's current API publishes
  supplied inputs. It cannot perform that load.
* **Scrub, 596 lines.** A pinned snapshot needs the complete synthetic
  edit plan through verification.
* **Checker, 548 lines.** The driver can issue a whole-compile request.
  It still needs an analysis provider to deliver success or refusal.

The [handoff](NOTES.md) and [blockers](BLOCKERS.md) name the required
payloads, host calls and minimal K cases. Unchecked areas also include
multi-slice inputs above the ABI length limit, resource exhaustion and
whole-session timing and memory. The brief precluded external review.

## Earlier runs

The [initial trials](oracle/initial-evidence.json) include a debug
stack overflow, a host stall and an interrupted optimized control.
An early count missed a should-panic case. The parser now reconciles
libtest totals per binary. Before the changes the stock suite also
failed `resource_clock_advice_grows_with_derives` with growth of 6.3x
for 4x the declarations. On the intermediate gate the additional
stock failure was `three_packages_pass_offline_before_build_and_keep_unused_slices_out`
at 1.129676666 s. The corresponding adapters passed both timing cases.
The supplemental test initially lacked the K static link. An earlier
writer mutation hung and was discarded. The records above use the
explicit link and the bounded writer loop.
