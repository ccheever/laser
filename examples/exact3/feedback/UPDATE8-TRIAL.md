# Update 8 compiler trial

## What builds

| Request | Trial | Open seams | Rust source lines | Lines with a working build on both targets | Lines still waiting for build evidence |
|---|---|---:|---:|---:|---:|
| 25 Persistent owners and tables | Partly | 113 | 94,529 | 16,771 | 77,758 |
| 17 Host calls | Partly | 80 | 72,242 | 0 | 72,242 |
| 14 Sum payloads | Partly | 28 | 38,869 | 0 | 38,869 |
| 16 Traits and generics | Not satisfied | 49 | 38,319 | 0 | 38,319 |
| 15 Caller-supplied operations | Partly | 54 | 33,404 | 0 | 33,404 |
| 10 Borrowed fields | Not satisfied | 17 | 31,872 | 0 | 31,872 |
| 72 Stored callables | Not satisfied | 37 | 27,665 | 0 | 27,665 |
| 05 Arena bindings | Partly | 29 | 21,380 | 0 | 21,380 |
| 65 Weak handles | Not satisfied | 1 | 906 | 0 | 906 |
| 38 Panic propagation | Not satisfied | 1 | 461 | 0 | 461 |
| 36 End a named view at last use | Satisfied | — | — | — | — |
| 40 Reordered fields and mixed indentation | Partly | — | — | — | — |
| 70 Indexed field assignments | Satisfied | — | — | — | — |
| 71 Pass a field for editing | Satisfied | — | — | — | — |
| 73 Prove the short-circuit length guard | Satisfied | — | — | — | — |
| 87 Reject missing callees before lowering | Satisfied | — | — | — | — |

[inferred] **Hold the fleet update until four ports can supply their
standard functions before lowering.** All 11 requested joined builds
pass. Five additional joins depend on the previous behavior of
[87](repro/delivery-undefined-call.md). They lower on the pin and fail
on the trial. Run `laser lower-k FILE` on the K input from each linked
script, before it combines the result with the standard Beam source.
These are lowering probes outside the timed builds.

| Port and join | First diagnostic on the trial | Minimal input |
|---|---|---|
| [data/crypto replay](../data/crypto/oracle/kreplay.sh) | ``[LSR0102] unknown K function `validate_utf8_range` `` | [UTF-8](repro/87-late-utf8.lsrk) |
| [trust replay](../trust/oracle/kreplay.sh) and [web/output trust](../web/output/oracle/adapter/bootstrap.py) | ``[LSR0102] unknown K function `sha256_digest` `` | [Digest](repro/87-late-provider.lsrk) |
| [delivery transfer and trust](../delivery/oracle/check.py) | ``[LSR0102] unknown K function `sha256_compress` `` | [Compression](repro/87-late-compress.lsrk) |

[observed] For each reduction, prepend `std/utf8.lsr` or `std/sha256.lsr`
to the pin's lowered Beam. Both compilers accept `laser check` on that
join. In the [guide](workarounds.md) the same digest join is the only
one of 37 K snippets to fail on the trial. All 37 pass on the pin.
The [Beam import](repro/10-std-import-target.lsr) uses
`use std.sha256.{sha256_digest}`. With `--std-dir "$STD"` both compilers
pass `laser test` on all three arms, build both targets and pass the
wasm32 test. This verifies the small example. Copy each K reduction
to `app.lsrk` and prepend `from "std:sha256" import sha256_digest`
or the corresponding import of `sha256_compress` or `validate_utf8_range`
from `std:sha256` or `std:utf8` respectively. Both `check` and `lower-k` on both compilers give
`K line 1: unknown bundled K module. Expected "std:fmt_bytes"`.

[inferred] Resolve declared standard functions during K lowering.
Keep rejecting genuinely missing callees. The four ports need either
that support or a change to their joins.

[observed] The trial is `ea114b5aa98ba1f8df6bd15910f314c2e783712d`.
The fleet pin is `3214567e49a7c269f30b969994aa3e2fde1541a2`. Both
use the same Lean checker. The 14 commits leave its sources unchanged.
Clang 21.1.8 and LLD 23.1.5 were on the build path. These runs do
not repeat the historical Clang 18 or macOS linker comparisons.
The trial was built with `cargo build --release --bin laser` in a
separate clone. The shared compiler and pin stay in place.

[observed] At `aa4e82d684f3c2e1ef9e4f829c033dfd7fc66653` the 39
`SEAMS.tsv` files have 521 open entries. The [source join](update8/seams.tsv)
uses the [census](seam_census.py) request keys on the current open
entries. Of those, 517 have a matching [shape](seam-shapes.tsv).
Classify the new workspace object in `apple/tool` as an owner and
the two catalogue payloads and `contract/cli` terminal payload as values.
Read the first five fields where a ledger also supplies a filename.
Of the 521 entries, 409 map to a request. The 1,299 links include 56
to tests, examples and build scripts. Eight seams have only these links.
Count all open seams, then filter to `coverage kind=src` for lines.
Use `coverage.csv` source lines once per distinct Rust path per request,
including rows with other statuses while their seam is open. The ten
requests with open seams reach **179,977 distinct lines** in 351 files.
The last six rows show changes without a separate census assignment.
Do not sum overlapping rows.

[inferred] Credit a build only for an identified implementation on both
native64 and wasm32, allowing the port's source join or a mechanical
change to the calling convention. For 25 require every owner file named
in a row's `k_paths` to build. One owner builds directly, 19 after joining
and one after splitting a record input. The [file results](update8/owners.tsv)
cover 20 Rust rows. This measures the reach of the owner interface.
It does not implement a missing provider or finish those rows.
Of the 16,771 lines, 16,428 have a build without changing the owner
interface. The other 343 need scalar inputs. The remaining 137 Rust
rows have no matching owner file in their coverage.
A zero elsewhere means no demonstrated conversion of the waiting seam.
A passing reduction alone earns no lines.

[observed] The [command pairs](update8/requests.tsv) give acceptance
or the first failure for each compiler. Run from `feedback/` with
`laser` set to each binary on `PATH`, `STD` set to the checkout's `std`
and a fresh writable `OUT` per invocation. For 08 copy the `.lsrk.txt`
input into scratch under its `.lsrk` name first and use the recorded
memory bound plus an eight-second timeout. The check results include
standalone provider files and the root of each example graph.
Of 994 command pairs, 399 succeed twice, 524 fail twice, 67 start
succeeding and four start failing. All four are the lowering probes
in 87. A test input without a test function gives
``no zero-arg `test_*` functions found``. These counts include such
refusals, intentionally invalid programs and repeated inputs under
different flags.

[observed] The trial satisfies both explicit targets for `OwSnapshot`
and the plain `OrHolder` record return. The pin refuses both target flags.
The trial runs the [forwarded predicate](repro/15-forward.lsrk) and
[record input](repro/15-input.lsrk) on all three test arms and wasm32.
Both were rejected at the pin. The new check and Lean verification
also accept 36's last use, 40's reordered fields, both indexed writes
in 70 and the field edit in 71. In 73 the [length guard](repro/73-length-guard.lsrk)
goes from `73-length-guard.four failed certify bounds_eliminated` to
1/1 Lean sites approved and both builds pass. The [mask](repro/74-mask.lsrk)
still gives `74-mask.read failed certify bounds_eliminated`.

[observed] Exercise 40's existing test. For 36, 70 and 71 append one
boolean test in scratch per input. Read a one-byte
zeroed buffer and require length and byte both 1 for 36. For 70 pass
three zeroed cells and slot 2. Only cell 2 changes, to 2 with the
indexed write and 3 with the computed value. For 71 start at 17 and
require zero after `reset`. Run `laser test main.lsrk --json` and
`laser build main.lsrk --release --lean --target=wasm32 -o a.wasm`
followed by `node "$FEEDBACK/examples/tests.cjs" 1`. The pin refuses
all five inputs at the same operations as in the command pairs.
The trial passes all five on the three arms and wasm32.

[observed] For [87](repro/delivery-undefined-call.md) both compilers reject direct
K checks. On the pin, lowering first, building the Beam and running the
Rust caller gives `Ok(1) [0]`. On the trial, `laser lower-k probe.lsrk`
stops with ``[LSR0102] unknown K function `missing_initializer` ``.

## What still waits

[inferred] Rank by the final column above. The counts measure exposure
to a request. They are upper bounds on the work a compiler change could
remove. In particular, an absent K implementation is not a compiler
refusal. Run `laser check` on each linked input except where a build is
specified. Outside the line ranking, [mixed indentation](repro/40-mixed-indentation.lsrk)
in 40 still gives `K line 5: mixed indentation. Use one tab or two spaces per level throughout the file`.

| Waiting lines | Capability still needed | Trial refusal |
|---:|---|---|
| 77,758 | **25** Pass plain record inputs to a persistent owner on both targets. Carry private messages on wasm32. | [Record input](repro/25-owner-input.lsrk) gives `expected a scalar or one of this owner's private messages (plain records are result-only)`. The [private result](repro/25-owner-message.lsrk) builds on native. Wasm gives `Wasm owner build: private owner messages require a native issuing session`. |
| 72,242 | **17** Make checked host operations available to joined callers with borrowed data and typed replies. | [Borrowed text](repro/trial-host/color.lsrk) gives `host operation: K line 2: host inputs must be integer or bool copies`. |
| 38,869 | **14** Carry a wider value or a record in a variant. | [Wide payload](repro/14-wide-payload.lsrk) gives `K line 2: expected a variant name, Variant(field: i32) or Variant(field: u32)`. Both narrower forms check. |
| 38,319 | **16** Accept a generic record and an implementation chosen by a trait bound. | [Generic](repro/16-generic-record.lsrk) and [trait](repro/16-trait.lsrk) both give `K line 2: expected fn or pub fn`. |
| 33,404 | **15** Lend a caller-selected operation and its state to a public function. | [Visitor](repro/15-seam-query.lsrk) gives `[LSR0105] function parameters require a private function. Export a wrapper with a concrete target`. |
| 31,872 | **10** Lend a slice in a record while bounding its lifetime by the source loan. | [Public view](repro/10-borrow.lsrk) gives `K line 2: public record fields require a fixed-width integer, float, bool or shared record`. |
| 27,665 | **72** Keep a callable for later invocation. | [Stored field](repro/72-callable-field.lsrk) gives `K line 2: expected one typed field per line`. |
| 21,380 | **05** Cross the host boundary with a typed arena binding. | Build [arena](repro/05-arena-binding.lsrk) with `--release --lean --target=wasm32 -o "$OUT/a.wasm"`. `Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.` |
| 906 | **65** Upgrade a weak reference while its owner lives. | [Weak reference](repro/65-weak-handle.lsrk) gives ``[LSR0101] unknown type `Weak` ``. |
| 461 | **38** Propagate a panic payload to the caller. | [Panic](repro/38-panic.lsrk) gives ``[LSR0102] unknown K function `panic_any` ``. |

### Owner inputs

[observed] From `examples/exact3/` use a fresh output directory per
file and target. For both reductions above `name=Queue`. For the port
use the name in the [owner register](update8/owners.tsv). The register
contains every tracked K file declaring an owner outside `feedback/`,
including duplicates under `vendor/` and negative inputs under `repro/`.
A dash in a build column means that additional form was not run.

```sh
laser build "$file" --owner "$name" --lean --release --target=native64 --emit-abi "$OUT/abi"
laser build "$file" --owner "$name" --lean --release --target=wasm32 -o "$OUT/test.wasm"
```

[observed] The same **35 of 235** files build directly on both targets.
The first diagnostics agree in cause across targets. There are 97
files outside vendor and repro directories, of which 15 build directly.
Each line count below joins the failed file to request 25 through
`coverage.csv`. Different failures can affect the same Rust row.

| First result on the original file | Files | Linked Rust lines |
|---|---:|---:|
| Accepted | 35 | 674 |
| Parent path rejected as a sibling import | 8 | 9,972 |
| Missing type in a fragment | 123 | 3,729 |
| Absent sibling in the source directory | 24 | 3,070 |
| Missing K function | 33 | 2,427 |
| Executable sibling where only records and imports are allowed | 1 | 1,374 |
| Borrowed slice escapes a method | 5 | 0 |
| Unknown identifier | 2 | 0 |
| Unsupported method parameter | 1 | 0 |
| Unsupported persistent local | 1 | 0 |
| Unknown arena method | 1 | 0 |
| Plain record argument | 1 | 0 |

[observed] Of the 21 owners linked to open 25 rows, only
[CeProjectionSizes](../engine/core-engine/projection/intrinsics.lsrk)
stands alone. Stage the remaining 20 with the declaration providers
and joins below. Nineteen then build unchanged on both targets.
[CorePagedColumn](../engine/core/lead/column.lsrk) reaches the record
argument refusal after adding its constants and three records from
[types](../engine/core/types.lsrk). Split `id: CoreSlotId` in the three
methods into `slot,generation: u32` and pass
`id: CoreSlotId(slot:,generation:)` at each call. Both targets build
that spelling. The original record refusal therefore costs **343 lines**
before the split and zero after it. It is separate from the 77,758
lines with no mapped owner.

| Directory under `examples/exact3/` | Inputs prepared in scratch |
|---|---|
| `engine/core-engine/drawing` | `oracle/owners.py` stages head, payload and roster with `tests=False`. |
| `engine/core-engine/input` | `oracle/link.py` links commands, holds and storage with `owner=True`. |
| `engine/core-engine/projection` | `oracle/providers.py` supplies `ledger()`. |
| `engine/core-engine/publish` | `oracle/run.py` supplies `source_code()` for queue and view. Strip `@export_abi` for view as in `build_view`. |
| `engine/core-engine/snapshot` | `oracle/check.py` supplies `source('mount')`. |
| `engine/core-plan/links` | `oracle/holders.py` joins the plan reference operations to the table with its record sibling. |
| `engine/core-plan/session` | `oracle/source.py` supplies `live_owner()`, `timer_owner()` and `implementation()`. Use the lead's `imported_owner` plus `owner.lsrk` for the last. |
| `game/core/content` | Prefix `native_owner.lsrk` with the output of `oracle/owner.py`. |
| `game/core/delivery` | Use `pending.lsrk` with `fields.lsrk` from `oracle/owner.py`. |
| `game/core/views` | `oracle/owners.py` joins the shared providers privately for layer, scene and snapshot. |

### Host calls

[observed] These are the three largest open 17 seams by distinct Rust
source lines. Each reduction keeps one necessary boundary and removes
other arguments or simplifies the result to isolate the first refusal.
Run both commands with `file` pointing to the linked input.

```sh
laser build "$file" --host --release --target=native64 --emit-abi "$OUT/abi"
laser build "$file" --host --release --target=wasm32 -o "$OUT/host.wasm"
```

| Seam | Lines | Boundary attempted | First diagnostic on both targets |
|---|---:|---|---|
| [web expr-eval](repro/trial-host/web.lsrk) | 9,771 | `web/src/expr_analysis.rs` passes a plan, a two-word code range and a scope to `constant`. Even the range alone fails. | `host operation: expected a fixed-width integer or bool in a host signature, got Code` |
| [ColorValue::parse_light_dark](repro/trial-host/color.lsrk) | 5,391 | `kernel/style/src/style.rs` borrows text. Keep the bytes and ask only whether a color was found. | `host operation: K line 2: host inputs must be integer or bool copies` |
| [StyleProps::row_projection](repro/trial-host/row.lsrk) | 5,218 | `kernel/style/build.rs` generates `get` returning a borrowed `RowValue`. Even a one-field copy fails. | `host operation: expected a fixed-width integer or bool in a host signature, got RowValue` |

[observed] The [handle control](repro/trial-host/scalar.lsrk) uses
`u32` handles. A Rust implementation and a Node instance both returned
true then false with five calls total. The second call skipped the final
projection. The host now owns backing storage, lifetimes and lookup.
This control does not parse a color, evaluate an expression or return a
borrowed row. The [sibling control](repro/trial-host/graph.lsrk) gives
`host operation: K line 1: a host unit cannot import a sibling or define an owner`.

[observed] On the scalar control, `test` and `verify` give
`host operations need standalone check or build --host`.
`build --host --lean` gives `host operation: unsupported host argument --lean. Use a standalone K file with runtime checks only`.
No Pilot result is produced. A successful host binding alone supplies
neither the three-arm tests nor the Lean evidence for rungs 1 and 2.

The unchanged [files](repro/17-seam-files.lsrk) and
[loopback](../web/output/repro/delivery-host.lsrk) declarations build
on both targets with `--host`. The [window surface](../game/native/repro/platform.lsrk)
builds on native64. Its `u64` reply gives
`host operation: wasm32 host results must fit 32 bits`.

[observed] In a separate [callback scan](update8/callbacks.tsv), check
each of the 157 non-vendored K files outside `feedback/` with a top-level
`extern fn` or a single-line function signature containing `: fn(`,
allowing whitespace after the colon. Of those, 61 check on both versions,
93 fail on both and only the three host examples above start checking.
An isolated fragment can lack a provider. No new private function
parameter case in this scan establishes a completed runtime callback.

[observed] The [994 paired commands](update8/requests.tsv) include checks
of all 200 original K and Beam files and eleven new inputs. The guide's
`python3 examples/check.py` also passed all 12 examples on each compiler.
A Rust client and a Node instance each added child 42 to `OwSnapshot`
and read `OrPoint.x` as zero from `OrHolder`. The wasm32 read replaced
a nonzero sentinel. The tests for 15 each returned one on wasm32.

[observed] For the auxiliary reproducers in `repro/` the following
results agree on both compilers. Use the corresponding build in the
[command pairs](update8/requests.tsv).

* After the 131072-byte stack build,
  `node 04-wasm-stack-driver.js "$OUT/test.wasm"` prints
  `status 0 result 49 bytes changed below the stack 0`.
* After the native export, `clang -I "$OUT/abi" 05-slice-i64-driver.c "$OUT/abi/05-slice-i64-export.c" -o "$OUT/driver"`
  gives `passing 'LaserSliceU8' to parameter of incompatible type 'LaserSliceI64'`.
  The old driver uses a different slice type from the generated header.
  For 05 the native arena build still emits
  `// C only. No Rust ABI for ab_refresh.`.
* Build 32's private file, then its exported file at the same path
  `visibility.lsrk` with the same cache. Use `laser build "$file" --release --lean --target=native64 --emit-abi "$OUT/abi" --static-lib "$OUT/lib.a"`
  with separate output directories. `nm -g "$OUT/lib.a"` shows
  `T laser_vs_value` only for the export. Its fresh-cache header
  matches and the symbol remains. For 41 the same build with
  `/usr/bin:/bin` as the search path gives `T laser_sl_id`.
* On wasm32, 30's two 1 MiB flag spellings both give
  `__stack_pointer.value` of 1048576. In 47 the storage module exports
  `__stack_pointer` and `__heap_base` at 65536 and 65552.
  `laser_grow(1,p)` on a fresh page returns status 0 and writes 1.
* `rustc -O --crate-name zero_ties 88-zero-ties.rs -o "$OUT/zero"`
  followed by `"$OUT/zero"` selects the second zero's sign in all four
  columns. Both K test runs agree on all four input pairs.

## Fleet impact

[inferred] **The trial alone closes no verified partial row.**
Eleven lanes gain a portable build for owners used by
20 partial rows. Of those, 19 rows (16,428 lines) also wait on at least
one other numbered request. The one remaining candidate,
[engine/core/src/slot.rs](../engine/core/coverage.csv), still needs generic
stable addresses and session journal integration. The field split
changes how a slot ID crosses the boundary. It implements neither task.

[observed] The table identifies the lanes that can use the owner build
now. Attribute each coverage directory to the most frequent `Merge lane`
label for its nearest `research.md` in the first-parent history through
`aa4e82d684`, including the merge diff. Count a Rust path once. The other
requests are from the [open seam join](update8/seams.tsv). The last
column counts only a row whose remaining work the trial supplies.

| Lane | Partial rows | Lines using the owner build | Other open requests or work | Finishable lines |
|---|---:|---:|---|---:|
| `engine-core-engine-g-projection` | 3 | 3,543 | 10, 14, 17 | 0 |
| `engine-core-engine-g-input` | 4 | 3,265 | 14, 16, 17 | 0 |
| `engine-core-plan-lead` | 2 | 2,427 | 14 | 0 |
| `engine-core-engine-g-snapshot` | 2 | 1,841 | 14, 17 | 0 |
| `game-core-g-views` | 2 | 1,374 | 10, 16 | 0 |
| `engine-core-engine-g-publish` | 2 | 1,323 | 14 | 0 |
| `engine-core-engine-g-drawing` | 1 | 1,148 | 14, 16 | 0 |
| `game-core-g-content` | 1 | 670 | 72 | 0 |
| `engine-core-plan-g-links` | 1 | 548 | 17 | 0 |
| `engine-core-lead` | 1 | 343 | Generic addresses and journal | 0 |
| `game-core-g-delivery` | 1 | 289 | 15 | 0 |
| **Total** | **20** | **16,771** | | **0** |

[inferred] The portable builds remove a target restriction. A lane
still has to connect its caller, supply missing behavior and replay
the row's tests. Neither the host reductions nor static forwarding
demonstrate another partial row that can close.

## Existing ports

[observed] **All 11 joined native builds pass on both compilers.
No crate loses approvals.** The trial approves 457 more of the same
116,378 checks. `plan` gains 252 and `toolchain` gains 87. Each pair
below runs from pin to trial. Wall and CPU times are arithmetic means
in seconds over two fresh builds per compiler. C counts files that
differ after removing only the opening compiler banner, out of the
generated `.c` files. With the banner, all 118 differ.

| Crate | Joined input | Result | Lean approved | Residual | C changed | Wall s | CPU s |
|---|---|---|---:|---:|---:|---:|---:|
| `android/hybrid` | `hybrid.lsrk` | pass → pass | 3,694 → 3,715 | 2,869 → 2,848 | 1/8 | 13.03 → 16.17 | 11.05 → 9.68 |
| `contract/syntax` | `joined.lsrk` | pass → pass | 12,634 → 12,646 | 6,176 → 6,164 | 1/1 | 33.24 → 38.11 | 29.41 → 31.05 |
| `kernel/style` | `style.lsrk` | pass → pass | 7,123 → 7,162 | 3,060 → 3,021 | 1/1 | 21.99 → 25.31 | 19.70 → 21.30 |
| `layout/block` | `combined.lsrk` | pass → pass | 11,991 → 11,992 | 9,144 → 9,143 | 1/1 | 15.02 → 17.03 | 13.52 → 15.38 |
| `layout/corpus` | `corpus.lsrk` | pass → pass | 7,507 → 7,534 | 2,356 → 2,329 | 1/1 | 11.89 → 10.58 | 10.34 → 9.82 |
| `layout/flex` | `link_native64.lsrk` | pass → pass | 12,632 → 12,632 | 9,310 → 9,310 | 1/1 | 17.18 → 17.16 | 14.10 → 13.90 |
| `layout/grid` | `joined.lsrk` | pass → pass | 3,970 → 3,978 | 2,140 → 2,132 | 0/1 | 5.60 → 6.02 | 4.56 → 4.90 |
| `gpu/metal` | `metal_joined.lsrk` | pass → pass | 613 → 613 | 477 → 477 | 0/52 | 4.48 → 3.09 | 6.48 → 6.92 |
| `plan` | `all.lsrk` | pass → pass | 7,237 → 7,489 | 3,229 → 2,977 | 1/1 | 13.38 → 16.56 | 12.18 → 15.15 |
| `store/file-host` | `joined.lsrk` | pass → pass | 345 → 355 | 241 → 231 | 1/5 | 2.01 → 2.34 | 1.56 → 1.41 |
| `toolchain` | `xtc.lsrk` | pass → pass | 6,510 → 6,597 | 3,120 → 3,033 | 9/46 | 11.15 → 15.30 | 20.83 → 21.63 |
| **Total** | | **11 → 11** | 74,256 → 74,713 | 42,122 → 41,665 | | 148.97 → 167.68 | 143.73 → 151.14 |

[observed] The sum of mean times changed by **+18.71 s wall
(+12.6%)** and **+7.41 s CPU (+5.2%)**.
With the pin first the wall totals were 143.78 and 170.31 s.
With the trial first they were 165.04 and 154.16 s in execution order.
Both retained rounds use a different compiler for each side. An
attempt that invoked the trial twice was discarded and rerun with the
compiler paths checked. Two pairs on a busy shared host cannot
establish a stable speed change.

[observed] Run each crate's `check.sh build` in a scratch checkout to
the point where it invokes the joined native build. Capture its working
directory and arguments, then replay that command on the same generated
input with separate caches and output directories. For `layout/flex`
the combined file comes from `oracle/link.py`, before the smaller
`flex.lsrk` gate. The [44 build records](update8/builds.tsv) give root
hashes, commands, individual timings and results. Use each command in
its staged directory with a fresh `OUT`. The SHA-256 covers the root
file. Its imported files stay in the same checkout for both compilers.

[observed] Time the compiler and its children through exit with a
monotonic clock and Linux `wait4` user plus system CPU. Preparation,
the rest of the crate gate and any extra C export are outside the
timer. For `layout/flex` and `layout/grid` repeat with `--emit-abi`
to read the C. Compare by basename across the entire generated graph.
17 files change beyond the banner. `layout/grid` gains eight approvals
with identical C bodies. `layout/flex` changes C at unchanged counts.
