# Exact Android media lane

[Coverage](coverage.csv) records the four sources and five test files
assigned to media. The other Android groups own the remaining files.

| Rung | Source files | Test files | Rust lines |
|---|---:|---:|---:|
| 0 | 0 | 0 | 0 |
| 1 | 0 | 0 | 0 |
| 2 | 4 complete | 5 replayed | 2,554 |
| 3 | 0 | 0 | 0 |
| 4 | 0 | 0 | 0 |

K owns the three tail codecs, live membership, SVG traversal and paint
selection, symbol conversion, href decisions and draft sizing. The
session supplies storage, provider effects and typed rows. The
[public map](README.md) lists the boundaries. Original Rust stays in
place. The source rows account for 769 lines and the tests for 1,785.

## Shared node membership

The merge at 2eb275736a confirmed the shared interface described in
[the lead's media instructions](../LEAD-NOTES.md#media). All three
rows already used the published `AhNodeSet` via `shared/nodes_api.lsrk`.
No row was raised and none waits for a node operation. The three
writers now pass the ordered IDs from `ah_live_index` directly into
`ah_live_publish`. Rust no longer reconstructs the list from snapshot
rows. K owns the union, flags, retained IDs and removal decisions.

| Row in review order | Rust lines | Checks on empty writes |
|---|---:|---|
| vectors.rs | 308 | EXVC patch retained all IDs and whole frame cleared them |
| transforms.rs | 201 | EXTF matched both transitions, with engine and dialog effects still supplied by the session |
| video.rs | 165 | EXVD matched both transitions and preserved existing buffer contents |

All six writer and helper combinations refused a skipped call and
detected substitution of a Rust answer after K succeeded. These checks
are separate from the 14 entry controls. Each compares the installed
writer with its original Rust body and watches both helper calls on
zero-byte frames. The K graph, vectors and mutation inputs were
unchanged. This pass verified the recorded hashes without a new sweep.

## Earlier wide reader work

The pre-edit ledger had no partial, adapter or untouched rows. No
row was promoted. The pre-edit check passed on compiler 3214567e49a7
with 1,465 of 2,296 sites approved per release target and 397 vectors.
The new shared [reader](window.lsrk) moves wide input progress,
row assembly, UTF-8 boundaries and inline icon field selection into
K. Rust lends bounded chunks and materializes successful results.
The session still supplies the engine effects named in coverage.csv.
The existing shared declarations suffice.

## Verification

The [receipt](evidence.json) records the compiler and Exact3 pins,
toolchain, commands, results, flags and per-case calls.

* Both release targets approve 1,524 Lean sites with 938 residual
  checks. The K graph builds without the oracle tree. All vendored
  base files matched the newest published snapshot by content.
* Capture passed 62 checks and the media adapter passed 63. The
  reference yielded 475 observations and 397 distinct vectors.
  All 20 K tests passed under optimized native, ASan/UBSan and Pilot.
  The Wasm runner checked all 397 vectors. The six additional window
  tests replayed 179 decoder vectors at two loan sizes on the same
  three arms and Wasm.
* All 14 entries refused a skipped call. All 14 also detected a
  result replaced after a successful K call. Nine controls use original
  Rust bodies and five model the live set or growth helper in Rust.
* Native comparisons matched one million inputs each for video,
  vectors, transforms and symbols. The segmented path repeated the
  three million frames and checked a million derived inline icons.
  Nine boundary cases and four sparse slices above 4 GiB
  matched Rust. These do not exercise huge effective SVG content.
* The 91 transform field probes found two NaN sign differences on
  infinity modulo 360. Arithmetic NaNs compare by class under R4.
  All copied fields and other results matched by bits. For roundf and
  fmodf, one million finite inputs each matched libm bitwise with zero
  host differences.
* The recorded window sweep refused all 40 edits in the fast stage,
  including two stalled replays caught by the Node deadline. The
  previous five files retain 156 refusals in 160 edits and 18
  directed refusals under the original pin. In total 196 of 200
  mechanical edits were refused. The three vector and one symbol
  equivalences are in [mutation-survivors.tsv](mutation-survivors.tsv).
  Normal checks verify the pinned scripts, vectors, K graph and
  per-file tables instead of rerunning unchanged sweeps.
* The unchanged native package tests gave 178 passed, 12 ignored
  and zero failed both in Rust and with the joined media, delta and
  session adapter. The omitted configuration passed 12 of 12 on both
  paths in the five assigned targets. Those runs overlap. There are
  21 distinct assigned tests, including three omitted-only cases.
* Eighteen tests reached a logged bridge operation. A separate five-case
  observation target covered three source or admission cases and two
  mixed cases. Its 101 observations matched on all three builds and
  Wasm. Six seeded query edits were refused.
* Repository checks passed the budget checks, all 22 caps tests,
  issue formatting and the LLP reference and metadata scan.

## Additional integration check

Before the wide reader change, the [lead harness receipt](oracle/joined.json) covered the 149-input
release with all 14 landed groups. On native and Wasm it approved
4,049 sites and kept 3,113 residual checks. The unmodified suite
passed 178 tests with 12 ignored. The lead also refused 15 fields
and navigation bypasses and passed 12 predictive-back tests with
one ignored in the back-to-first-tab configuration. These counts
are separate from the media bypasses and give no dependent credit.

## Performance

The earlier benchmark covers the unchanged decoder. For 100,000
owned EXVC decodes the Rust median was 11.530 ms, the
adapter median was 24.376 ms and the second Rust control was 11.414 ms.
The median paired ratio was 2.12. Both results held 200 bytes of
capacity. The K path also held a 276-byte draft. See [measurements
and limits](research.md) and [raw timings](oracle/bench.txt).

## Failed attempts and resolutions

The first reduced run completed its comparison but the capture-only
trace reader expected a file from the integration tests. Quick mode
now skips reading that file. The full check still requires byte
equality with the committed vectors.

```text
FileNotFoundError: [Errno 2] No such file or directory: '.../trace.txt'
```

A strict arithmetic NaN probe showed why the R4 distinction matters.
The generated test records raw differences as well as checking class.

```text
assertion `left == right` failed: [1.0, 1.0, 1.0, 1.0, 1.0, inf, 1.0]
  left: 2143289344
 right: 4290772992
```

The first window sweep exposed two loops and three missed cases.

```text
kmutate: media/window.lsrk: 40 seeded, 35 refused, 2 timed out, 3 SURVIVED
media/window.lsrk:55  == -> !=
media/window.lsrk:78  > -> >=
media/window.lsrk:109 >= -> >
```

The next run used the flag-2 and continuation-byte probes and
a bounded Wasm runner. No edits survived.

The first added live-press probe assumed that an earlier revision
with the same generation would be rejected. The unmodified engine
allows it. The revised probe checks both published frames and the
changed-generation refusal.

```text
---- ah_ordinary_href_press stdout ----
thread 'ah_ordinary_href_press' (3636647) panicked at android/hybrid/src/lib.rs:940:5:
assertion failed: session.take_delta().is_none()
test result: FAILED. 43 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.16s
error: test failed, to rerun pass `-p exact-android --lib`
```

The focused mutation join needed import coalescing after adopting
AhRequest and AhCompletion. The builder now puts imports first.

```text
K line 435: place native imports before all declarations
```

The first sweep exposed four non-equivalent survivors.

```text
media/transforms.lsrk:43  bank[0]==0 or bank[0]>5 -> false
media/publish.lsrk:49     != -> ==
media/publish.lsrk:60     >= -> >
media/publish.lsrk:97     <= -> <
```

The terminal reply, unchanged repaint, duplicate row and two-root
short-buffer probes now refuse all four. The omitted-feature adapter
also failed once before its scene projection followed exact_vectors.

```text
error[E0432]: unresolved import `exact_scene::VectorPaint`
error[E0599]: no variant, associated function, or constant named `VectorPaint` found for enum `exact_scene::Table` in the current scope
error[E0609]: no field `vectors` on type `&exact_engine_api::Revision`
error: could not compile `exact-android` (lib) due to 3 previous errors; 3 warnings emitted
```

## Remaining limits

The tail writers and effective SVG parser still require contiguous
loans. A direct ABI probe admitted 4,294,967,295 bytes and returned
OverflowTrap for one more. [BLOCKERS.md](BLOCKERS.md) identifies the
affected bodies and a [minimal reproducer](repro/slice.lsrk).


Cargo metadata and the reverse dependency tree both show no package
depending on exact-android at the pin. This precludes the dependent
test required by rung 3. No independent review was requested or
performed. See [BLOCKERS.md](BLOCKERS.md) for reproduction and scope.
