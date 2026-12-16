# Update 9 compiler trial

[observed] The trial is `5c29b7f1bc7648521f20e47ea259720b8582a46b`,
branch `compiler-trial2`, built with `cargo build --release --bin laser`
in a separate clone. The fleet pin is `3214567e49a7`. The port checkout
is `31a620780c`. Clang is 21.1.8. This machine has no LLVM linker on
the shared path. Wasm32 builds here link with the Rust toolchain's
`rust-lld` named `wasm-ld`, which reports `LLD 22.1.6`. The host has
24 cores and a load average between 107 and 120 during every run below,
so wall times are long and noisy.

## 1. The lowering break (request 87)

[observed] **Request 87 still breaks all four ports.** The trial keeps
rejecting a K file that calls a standard function before lowering. The
port scripts run unchanged with `LASER` set to the trial stop at that
step. The trial adds `--join-beam=FILE.lsr` to `lower-k` and `build`.
It builds every port join on native64 and wasm32. It runs no test arm
on a port join, and it takes no `--symbol-prefix`.

| Port and join | Unchanged script on the trial | `build --join-beam=std.lsr` native64, wasm32 | Three-arm replay |
|---|---|---|---|
| [data/crypto replay](../data/crypto/oracle/kreplay.sh) | ``crypto.lsrk: [LSR0102] unknown K function `validate_utf8_range` `` | pass, pass (`LEAN 689/751`) | no route |
| [trust replay](../trust/oracle/kreplay.sh) | ``trust.lsrk: [LSR0102] unknown K function `sha256_digest` `` | pass; wasm32 stops on a replay test's stack frame, below | no route |
| [web/output trust](../web/output/oracle/adapter/bootstrap.py) | ``web_output.lsrk: [LSR0102] unknown K function `sha256_digest` `` | pass, pass (`LEAN 973/1371`) | no route; the script also needs `--symbol-prefix` |
| [delivery transfer](../delivery/oracle/check.py) | ``del_transfer.lsrk: [LSR0102] unknown K function `sha256_compress` `` | pass, pass (`LEAN 206/255`) | no route |
| [delivery trust](../delivery/oracle/check.py) | ``del_trust.lsrk: [LSR0102] unknown K function `sha256_compress` `` | pass, pass (`LEAN 1008/1426`) | no route |

[observed] The two `kreplay.sh` scripts ran whole, with `STD` set to
this checkout's `std`. For web/output and delivery the row runs the
script's own `lower-k` step on the same staged K, because each script
needs a Rust tree before that step. Each staged input joins the files
the script names in its order. Its `std.lsr` is `std/sha256.lsr`,
followed by `std/utf8.lsr` where the script adds it.

[observed] The paths to a three-arm replay are closed on the ports:

- `laser test FILE.lsrk --join-beam=std.lsr` gives
  `--join-beam: expected lower-k or build FILE.lsrk --join-beam=FILE.lsr`.
- `laser lower-k FILE.lsrk --join-beam=std.lsr` prints the joined Beam
  for the three reductions, after
  `Inspection only. For execution use laser build FILE.lsrk --join-beam=std.lsr with the same target.`
  For all five port inputs it gives
  `formatted Beam differs from checked K. Use laser build with --join-beam directly`.
- With `--symbol-prefix web_output_del_` the joined build gives
  `--join-beam: unsupported option --symbol-prefix. expected lower-k or build FILE.lsrk --join-beam=FILE.lsr`.

[observed] On the [UTF-8 reduction](repro/87-late-utf8.lsrk) with two
tests appended, the printed joined Beam passes `laser test joined.lsr --json`
on all three arms: `"ok":true,"passed":3`. A port whose join prints
cleanly could therefore replace `cat std; lower-k` by
`lower-k --join-beam` and keep its replay. None of the five port inputs
prints cleanly.

[observed] The four command pairs that started failing at the first
trial are `laser lower-k` on the three reductions and on
[the missing callee](repro/delivery-undefined-call.lsrk). The trial
gives the same messages as before, for example
``87-late-utf8.lsrk: [LSR0102] unknown K function `validate_utf8_range` ``.
The pin accepts all four. With `--join-beam=std.lsr` the three
reductions lower and build on both targets (`LEAN 46/46`, `123/123`,
`122/122` on wasm32). The missing callee is still refused, now with its
line: ``delivery-undefined-call.lsrk:7: [LSR0102] unknown K function `missing_initializer` ``.

[inferred] Each port could build its join on both targets after a
change to one command. Its replay tests, which are the port's check,
cannot run. A fleet move breaks the four test gates, as at the first
trial. The [command table](update9/lowering.tsv) gives every command,
input hash, exit status, first line and wall time.

[observed] The joined trust replay builds on native64 with
`--join-beam=std.lsr`. On wasm32 Clang stops in two generated replay
tests: `stack frame size (65840) exceeds limit (65536) in 'laser_trust_replay_fit' [-Werror,-Wframe-larger-than]`.
The trust script builds no wasm32 replay, so this is outside its gate.

## 2. One test arm in mutation sweeps

[observed] **The one-arm screen loses no kill in 64 valid mutants.
It saves 22% to 24% of CPU where most mutants die, and costs 14% more
where most survive.** Every killed mutant failed on all three arms.
No mutant was killed by Pilot alone or by the sanitizer arm alone.

| Crate | Unit mutated | Mutants (valid) | Kills, three arms | Kills, `native-o3` | Kills that differ | CPU s, three arms each | CPU s, screen | Wall s, three arms each | Wall s, screen |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `color` | `hue.lsrk` | 24 (24) | 22 | 22 | 0 | 218.1 | 169.3 (−22.4%) | 1,500.7 | 590.4 (−60.7%) |
| `engine/core-regions` | `forest.lsrk` | 24 (24) | 22 | 22 | 0 | 168.1 | 128.4 (−23.6%) | 1,597.5 | 458.6 (−71.3%) |
| `web/output` | `delivery.lsrk` | 24 (16) | 8 | 8 | 0 | 255.0 | 289.8 (+13.6%) | 1,613.5 | 1,360.9 (−15.7%) |
| **Total** | | 72 (64) | 52 | 52 | 0 | 641.2 | 587.5 (−8.4%) | 4,711.7 | 2,409.9 (−48.9%) |

[observed] Each crate's test input is the joined K and replay its own
oracle passes to `laser test`: `color/oracle/sweep.py` with the x86-64
cases, `engine/core-regions` `join()` plus `oracle/private.lsrk` and
`oracle/vectors.lsrk` (117 tests), and `web/output` `stage()` plus
`replay.tests()` (640 tests). [sweep_stage.py](update9/sweep_stage.py)
writes each. [sweep_run.py](update9/sweep_run.py) takes kmutate's
faults for the unit with seed 1, alternating conditions, arithmetic
and constants, and runs each mutant with `laser test M --json` and
then with `laser test M --arm native-o3 --json`. Each mode keeps its
own cache. CPU is `wait4` user plus system time of the compiler and its
children. The [per-mutant table](update9/sweeps.tsv) gives every row.

[observed] The screen column counts the unmutated file on three arms
once, every mutant on `native-o3` and the three-arm run of each mutant
`native-o3` did not kill. Those three-arm costs are the measured runs
of the first column, not repeated runs. Eight `web/output` mutants
were rejected before any arm ran: six changed `-` to `+` and two
changed `..<` to `..<=`. For example
``[LSR0013] expected expression; found `+` ``. They cost under 0.3 s each
way and count as invalid.

[observed] One `web/output` mutant, `delivery.lsrk:39` `1` to `2`, ran
past the sweep's 360 s limit on three arms and was killed. `native-o3`
passed it in 98 s. A rerun passed 640 tests on three arms in 11 s, and
Pilot alone and the sanitizer arm alone passed in 2.5 s and 5.3 s. It
survives every arm. The timeout came from this machine's load.

[observed] Per valid mutant the three arms cost 8.6, 6.6 and 14.7 CPU
seconds and `native-o3` alone 5.8, 4.4 and 9.3. The optimized native
arm is 63% to 68% of the CPU. Its wall time is about a third of the
three-arm wall time on this loaded host.

[inferred] The screen pays for survivors twice. It saves CPU only where
more than about a third of the mutants die. Kill rates here were 92%,
92% and 50%. Sweeps are about 40% of the port's CPU, so a fleet using
the screen with these kill rates would save about 3% to 10% of port
CPU. The wall time saving is larger, 16% to 71%, because the arms
run one after another.

## 3. Host calls with borrowed data (request 17)

[observed] The trial lends `Slice[u8]` and `Slice[u32]` inputs to a
synchronous host on native targets. The three largest open host seams
from the first trial were rewritten under that route. Each builds with
`laser build FILE --host --release --emit-abi "$OUT"` on native64.
None reaches the port: the same four refusals stop all three.

| Seam | Lines | Lent-input file | native64 | wasm32 | What stops it |
|---|---:|---|---|---|---|
| ColorValue::parse_light_dark | 5,391 | [color](repro/trial2-host/color_lent.lsrk) | builds; a Rust host runs it | `host operation: borrowed host inputs require a native target` | no test arm, no joined caller, no wasm32 |
| web expr-eval `constant` | 9,771 | [web](repro/trial2-host/web_lent.lsrk): source bytes and the code range as words, plan and scope as handles | builds | same | as above, and the plan and scope stay host handles |
| StyleProps::row_projection | 5,218 | [row](repro/trial2-host/row_lent.lsrk): style words lent, one `u32` back | builds | same | the borrowed `RowValue` reply: [reply](repro/trial2-host/row_reply.lsrk) gives `host operation: K line 2: use extern fn operation(inputs) -> scalar without a body` |

[observed] The [Rust driver](repro/trial2-host/color_lent_driver.rs),
compiled with `rustc --edition=2024 color_lent_driver.rs -Lnative=. -lstatic=color_lent`
beside the generated `color_lent.rs`, prints
`Ok(true) Ok(false) Ok(false) calls=2 seen=  light-dark(red, blue)`.
The host saw the lent bytes after the K offset. The call with offset 99
returned false without entering the host.

[observed] Three refusals keep the route from replacing Rust lines:

- `laser test color_lent.lsrk --json` gives
  `color_lent.lsrk: K line 2: host operations need standalone check or build --host`.
  The route has no Pilot or sanitizer arm and no Lean evidence.
- A K caller that imports the host unit, [caller](repro/trial2-host/caller.lsrk),
  gives `caller.lsrk: K line 1: .../color_lent.lsrk: K line 2: expected fn or pub fn`.
  The seam's K cannot join the crate that needs the call.
- The first trial's [web](repro/trial-host/web.lsrk) and
  [row](repro/trial-host/row.lsrk) reductions still give
  `host operation: expected a fixed-width integer or bool in a host signature, got Code`
  and `... got RowValue`.

[inferred] **The lent-input route frees no Rust line in these three
seams.** The color seam is closest: its call shape is right on native
code. It needs a test arm, a joined caller and wasm32 before the
5,391 lines can move. The other two also need host handles for plan,
scope and style objects and a structured reply.

## 4. Sum payloads (request 14)

[observed] Private sums now carry several labelled fixed-width integer
or `bool` fields, `u64` included. All three reproducers check on the
trial. On the pin [the wide payload](repro/14-wide-payload.lsrk) gives
`K line 2: expected a variant name, Variant(field: i32) or Variant(field: u32)`.
The other two check on both.

[observed] The two seam files with the most waiting lines are
`engine/core-engine/src/publication.rs` (1,497 lines, `scene_delta::NodeEdit`)
and `engine/core-engine/src/input.rs` (1,496 lines, `plan::Value` among
four payload seams). The trial gives:

| Payload as Rust has it | File | Trial |
|---|---|---|
| `Removed(SlotId)`, a record payload | [record](repro/trial2-sums/edit_record.lsrk) | `K line 6: expected a fixed-width integer or bool payload` |
| `Number(f64)` | [number](repro/trial2-sums/value_number.lsrk) | `K line 3: expected a fixed-width integer or bool payload` |
| inline text as a byte view | [text](repro/trial2-sums/value_text.lsrk) | `K line 4: expected a fixed-width integer or bool payload` |
| `SlotId` split into `slot, generation: u32` | [flat](repro/trial2-sums/edit_flat.lsrk) | three arms pass, wasm32 `LEAN 4/4` |
| `f64` carried as `u64` bits | [bits](repro/trial2-sums/value_bits.lsrk) | three arms pass, wasm32 `LEAN 3/3` |

[observed] A variant with one payload must be matched as
`Value.Number(x)`. A labelled binding gives
`K line 8: bind one payload explicitly with Type.Variant(name):`.
Public sums stay refused.

[inferred] The trial removes the narrowest limit: a lane can now flatten
a small record into scalar fields, as `NodeEdit` shows for `SlotId`.
`TextNode` itself carries text, properties and an optional layout, and
`plan::Value` carries text, lists and records. Neither seam file closes.
The remaining need is a record, a float and a borrowed view in a
variant.

## 5. Signed zero and NaN

[observed] The trial adds no operation. Its tie and signed-zero tests
spell each policy as an ordinary private K function over
`f64_to_bits`. The [worked example](repro/trial2-zero/zero.lsrk) runs
on this x86-64 machine against the [Rust probe](repro/trial2-zero/zero_probe.rs)
built with `rustc 1.100.1 -O`:

| Expression | Rust x86-64 | K, all three arms | K wasm32 |
|---|---|---|---|
| `max(+0, -0)`, second-zero policy | `8000000000000000` | `8000000000000000` | same |
| `max(+0, -0)`, ordered policy | `8000000000000000` | `0000000000000000` | same |
| `0.0/0.0` | `fff8000000000000` | `7ff8000000000000` | same |
| `f64::from_bits(0x7ff8000000000001) + 1.0` | `7ff8000000000001` | `7ff8000000000000` | same |
| `f64::from_bits(0x7ff8000000000001).to_bits()` | `7ff8000000000001` | `7ff8000000000000` | same |

[observed] Rust keeps the second of two unlike zeros in both `min` and
`max` here ([output](repro/trial2-zero/rust-x86_64.txt)). The arm64
review reports `-0` for `min` and `+0` for `max` in both orders. That
is the ordered policy. Four K tests return the XOR of the result with
the Rust x86-64 answer, and `test_max_ordered` returns its bits. The
three NaN tests fail with the same nonzero value on every arm and on
wasm32 ([wasm32 output](repro/trial2-zero/wasm32.txt)).

[inferred] **No spelling makes K agree with Rust bit for bit on both
architectures.** K now gives one answer everywhere, and a port can
pick the zero policy one architecture's Rust uses. Rust itself gives
different zeros on x86-64 and arm64, and K has no target constant to
follow it. `f64_to_bits` returns the canonical NaN `7ff8000000000000`
for every NaN. That matches arm64's default NaN and neither x86-64's
`fff8000000000000` nor any preserved payload. A port can agree on both
architectures only by comparing NaNs by class and by giving the Rust
reference the same explicit zero policy.

## Arm disagreements

[observed] All five reports were rerun on the trial. Three of them
are one presentation defect and are filed as
[90](COMPILER-REQUESTS.md#90-name-the-trap-in-native-test-failures).
The arms agree in each case.

| Report | Reduction | Trial result | Verdict |
|---|---|---|---|
| `engine-core-regions` G3, N4 | [short work slice](repro/90-short-work.lsrk) | Pilot `slice.set(3) out of bounds (len=3)`. Both native arms `test_short_work 1 0` | All arms trap. Through the C ABI the call returns `status 1` (`LASER_TRAP_BOUNDS`) and the word after the 3-word window keeps its value |
| `engine-core-plan-g-links` Finding 1, M4 | [wrapping guard](repro/90-native-trap-row.lsrk) | Pilot `slice.take(4294967295) out of bounds (len=4)`. Both native arms `test_take_past_end 1 1` | All arms trap. [The C driver](repro/90-native-trap-driver.c) prints `status 1 out 77` |
| `web-g-design` prior F6 | [eq_at](../web/design/repro/eq_at.lsrk) | Pilot `slice.take(2) out of bounds (len=1)`. Both native arms `test_overrun 1 0` | All arms trap. Same as the pin |
| `web-g-split`, stale hash | [body hash](repro/91-body-hash.lsrk) | `lsri_hash=ff3f076e…` in the generated `.c`, `.h` and `.rs` before and after changing `40` to `41`, also with a fresh cache. The object hash changes | Not stale. The provenance names an interface hash only. Filed as [91](COMPILER-REQUESTS.md#91-identify-the-body-in-build-provenance) |
| `apple-tool-g-catalogue_inputs` F6, memmove | [row copy](repro/59-row-copy.lsrk) | Builds and imports nothing with Clang 21.1.8 or Clang 20 and LLD 22.1.6, on both compilers | Not reproduced here. No LLD 18 on this machine. Item 59 stands as recorded. The `game/render-core` joined build was not run |

[observed] Each native failure row has the form `NAME STATUS VALUE`
beside `"o3_success":true,"checked_success":true`. Status 1 is the
bounds trap. Pilot names the trap. Two reviewers read the native row
as a successful return.

## 6. Existing ports

[observed] **Seven of the eleven joined builds pass on both compilers
and none loses an approval. The trial approves 298 more of the same
68,964 sites.** `plan` gains 252, `android/hybrid` 24. The other four
inputs do not reach a joined build at `31a620780c` with either compiler.
One fresh build per compiler, pin first, each with its own cache.

| Crate | Joined input | Result | Lean approved | Residual | C changed | Wall s | CPU s |
|---|---|---|---:|---:|---:|---:|---:|
| `android/hybrid` | `hybrid.lsrk` | pass → pass | 4,024 → 4,048 | 3,097 → 3,073 | 1/12 | 38.19 → 31.36 | 11.09 → 10.02 |
| `layout/block` | `combined.lsrk`, owner `LbBands` | pass → pass | 11,991 → 11,992 | 9,144 → 9,143 | 1/1 | 14.17 → 58.38 | 10.32 → 11.91 |
| `layout/flex` | `link_native64.lsrk` | pass → pass | 12,635 → 12,635 | 9,310 → 9,310 | 1/1 | 19.35 → 18.63 | 11.15 → 12.63 |
| `layout/grid` | `joined.lsrk` | pass → pass | 3,981 → 3,991 | 2,143 → 2,133 | 0/1 | 5.78 → 4.94 | 3.61 → 3.79 |
| `gpu/metal` | `metal_joined.lsrk` | pass → pass | 942 → 943 | 626 → 625 | 0/64 | 5.57 → 6.45 | 9.54 → 8.36 |
| `plan` | `all.lsrk` | pass → pass | 7,237 → 7,489 | 3,229 → 2,977 | 1/1 | 28.71 → 43.87 | 10.13 → 9.27 |
| `store/file-host` | `joined.lsrk` | pass → pass | 354 → 364 | 251 → 241 | 1/8 | 13.16 → 7.53 | 1.59 → 1.46 |
| **Total** | | **7 → 7** | 41,164 → 41,462 | 27,800 → 27,502 | | 124.93 → 171.16 | 57.43 → 57.44 |
| `layout/corpus` | `corpus.lsrk` | fail → fail | | | | | |
| `contract/syntax` | not staged | | | | | | |
| `kernel/style` | not staged | | | | | | |
| `toolchain` | not staged | | | | | | |

[observed] The staged `layout/corpus` join gives
``[LSR0101] unknown type `LcCounts` `` on both compilers. Three gates
stop before their joined build with the pin standing in for every
earlier compiler call: `contract/syntax` with
`inline/outlets.lsrk:175: unresolved call to cs_norm_row7`,
`kernel/style` with `KeyError: ('StyleValue', 'kernel/style/src/style/cells.rs')`
in its seam check, and `toolchain` with
`ValueError: transport must stage the dependency xtc_download.lsrk in its join.order`.
These are port states at this checkout, not compiler results.

[observed] Each input is staged by running the crate's
`check.sh build` in a clone at `a1e8633c28` until it calls the joined
native build, with the pin answering every earlier call. That command
then runs once with each compiler in fresh output and cache
directories. C changed counts generated `.c` files that differ after
their first two lines, which hold the banner and provenance. CPU is
`wait4` user plus system time with children.

[inferred] The CPU totals agree to 0.01 s. Wall time rose 37%, with
`layout/block` alone accounting for 44 s. One round at load averages
between 75 and 120 cannot establish a speed change. The approval gains
are those of the first trial: `plan` reached 7,489 there as well.

## For the fleet

[inferred] **Do not move the fleet to `5c29b7f1`.** The trial breaks
the same four ports as the first trial and closes no partial row.

- **Ports that break.** The three-arm replays of `data/crypto`,
  `trust`, `web/output`'s vendored trust and `delivery` transfer and
  trust stop at ``[LSR0102] unknown K function `...` `` during
  `lower-k`. `--join-beam` builds each join on both targets, but
  `laser test` refuses it and `lower-k --join-beam` cannot print these
  joins. A fleet move needs `laser test FILE.lsrk --join-beam=FILE.lsr`,
  or `lower-k` that accepts declared standard functions.
- **Lanes that gain.** No lane gains a finished line. The host route
  runs the color seam natively but frees none of its 5,391 lines, nor
  the 9,771 and 5,218 of the other two seams. Request 14's wider
  payloads let `engine-core-engine-g-publish` and
  `engine-core-engine-g-input` flatten `SlotId` into a variant. Their
  seam files, 1,497 and 1,496 lines, still wait on record, float and
  view payloads. The seven measured ports gain 298 approvals. The
  first trial's owner builds, 16,771 lines across 11 lanes, were not
  re-measured here.
- **CPU the one-arm screen would save.** It lost no kill in 64 valid
  mutants. Over the three crates it saved 8.4% of sweep CPU, from 22%
  to 24% where nine mutants in ten died to 14% more where half
  survived. With sweeps at about 40% of port CPU that is about 3% of
  port CPU, up to 10% for crates whose mutants mostly die. Wall time
  fell 49%. Using the screen needs the trial compiler and so waits on
  request 87.
- **Arm disagreements.** None of the five reports is an arm
  disagreement on this machine. Three are native trap rows that read
  as successes ([90](COMPILER-REQUESTS.md#90-name-the-trap-in-native-test-failures)).
  One is an interface hash ([91](COMPILER-REQUESTS.md#91-identify-the-body-in-build-provenance)).
  The `memmove` link failure needs LLD 18 to reproduce.
