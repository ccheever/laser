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

## Verification

The [receipt](evidence.json) records the compiler and Exact3 pins,
toolchain, commands, results, flags and per-case calls.

* Both release targets approve 1,465 Lean sites with 831 residual
  checks. The K graph builds without the oracle tree.
* Capture and the media adapter each passed 62 checks. The reference
  yielded 475 observations and 397 distinct vectors. All 20 K tests
  passed under optimized native, ASan/UBSan and Pilot. The Wasm runner
  checked all 397 vectors. The 13 adapter bypasses and 18 directed K
  edits were refused.
* Native comparisons matched one million inputs each for video,
  vectors, transforms and symbols. For roundf and fmodf, one million
  inputs each matched libm bitwise. The host comparison also found
  zero mismatches.
* Fresh mechanical samples refused 156 of 160 edits with zero timeouts.
  The three vector and one symbol equivalences are in
  [mutation-survivors.tsv](mutation-survivors.tsv). Normal checks verify
  the stored sample and hashes. Use `./check.sh audit` to repeat it.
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

The [lead harness receipt](oracle/joined.json) covers the 149-input
release with all 14 landed groups. On native and Wasm it approved
4,049 sites and kept 3,113 residual checks. The unmodified suite
passed 178 tests with 12 ignored. The lead also refused 15 fields
and navigation bypasses and passed 12 predictive-back tests with
one ignored in the back-to-first-tab configuration. These counts
are separate from the media bypasses and give no dependent credit.

## Performance

For 100,000 owned EXVC decodes the Rust median was 10.413 ms, the
adapter median was 22.616 ms and the second Rust control was 10.647 ms.
The median paired ratio was 2.17. Both results held 200 bytes of
capacity. The K path also held a 276-byte draft. See [measurements
and limits](research.md) and [raw timings](oracle/bench.txt).

## Failed attempts and resolutions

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

## Remaining gate

Cargo metadata and the reverse dependency tree both show no package
depending on exact-android at the pin. This precludes the dependent
test required by rung 3. No independent review was requested or
performed. See [BLOCKERS.md](BLOCKERS.md) for reproduction and scope.
