# Response to the independent game/math audit

Round 1 used Linux x86-64 at c1d03708 and a macOS arm64 follow-up on
dc92ac9b. The second follow-up used 378c10b8 with Rust 1.100.1.
The [receipt](evidence.json) now follows the current pin. The sweep
below is the historical sample on 378c10b8. The six rows and their rung 3 scope stand
as confirmed in rounds 2 and 3. The coordinator owns higher rung decisions.

## F1 — opposite zeros in min and max

Round 1 kept the first operand. Round 3 supersedes that decision. The Rust result can be
either zero. oracle/audit.rs records both orders and both functions.
oracle/audit.lsrk checks the Rust class and K bits. oracle/platform.rs
records the native return bits. The [platform table](README.md#floating-point-portability)
includes both hosts and the Wasm observation. The tie exception is local
to these two helpers.

## F2 — leading decimal literal

Added the Rust refusal vector before editing K. The first run returned

```
  FAIL test_gm_audit: pilot=Ok(0) arm1=`test_gm_audit 0 0` arm2=`test_gm_audit 0 0`
3-arm parity test check_audit.lsrk: 16/17 passed (Native -O3 == ASan/UBSan == Pilot) in 2058.62 ms
```

The Rust file produced ffffffff (refusal) for `1u32`, length 4 for
`x 1u32`, length 5 for `0x1fu32` and refusal for `1.0f32`.
gm_literal now returns status 6 before reading a predecessor at zero
unless the literal is hex. Both typed functions propagate the refusal
without writing. The adapter's status assertions restore the panic.
The focused run then passed 17/17. The expanded oracle checks twelve
strings, the F2 mutant changes the guard, and the adapter audit test
checks both panics and the hex result.

## F3 — NaN sign, payload and signaling state

Recorded all six examples in the README. The diagnostic driver reads the
actual native float returns. The arithmetic oracle compares NaNs by class,
including in the new scalar stream. Raw decoded data words remain exact.
The compiler's f32_to_bits canonicalization cannot show a raw arithmetic
NaN payload, so the separate diagnostic runs before that conversion.

## F4 — checkout and output paths

check.sh resolves its own directory. It takes tools, Rust sources, cache
and build paths from the environment. All seven absolute environment
loads were removed. The track oracle also no longer reaches a Rust file
through a fixed number of parent directories. The full run started
outside the checkout. It put the receipt and intermediate files under
CARGO_TARGET_DIR/game-math-check. Only the deliberate snapshot copy
updates the committed evidence.

## F5 — Rust-free K build

Committed the expanded CPU K and token literals for mix, pose, ramp and
sampling in shaders/definitions.lsrk and the sampling tokens in
shaders/sampling.def. build.sh joins the committed K sources and builds
both targets. A separate archive with only that script and K sources
built native64 and wasm32 with an empty compiler cache and no Rust tree
variables. Its core.lsrk compared byte-for-byte equal with the full
check's. The full check compares the Rust invocation's tokens with the
snapshot and the K generator's output with the committed source.

## F6 — mutation quality

Replaced the constant-return test generator. oracle/mutate.py now makes
one localized edit to the actual definition per build, e.g. a comparison,
operand, literal, sign, loop limit or order of operations. It leaves the
tests and vector files unchanged. Each compiled Wasm mutant takes the
same path as the unedited control through oracle/replay-wasm.mjs, stopping
at its first failure. The runner uses the actual K fixtures and the K
replay functions for packets, scalar words, roots, normalization and mix.
The control must exhaust all five streams and pass all fixtures and four
overflow checks. A failed build alone never counts. M8 invalidates a
no-trap certificate, so its edited source also runs under laser test,
where seven of the shared fixtures fail. Evidence names the first failing
check for each edit.

A single wrapping subtraction initially survived the two older overflow
checks because another operation still trapped. Added (0, 0, 257) to
isolate the subtraction and (u32::MAX, 0, 0) to isolate the multiply.
oracle/track.rs checks panic versus OverflowTrap and the Wasm runner
checks both refusals. The subtraction edit now fails.

## F7 — three survivors

| Audit seed | Input and check |
|---|---|
| M2 | Identity to (0.5, 0.5, 0.5, ±0.5) at phase 0.25. The Rust vector covers all three between forms. Both threshold edits fail test_gm_fixture_audit. |
| M9 | Rotations (±1, 0, 0, −0). Compare the admission flag and admitted w bits with Rust. Dropping the w guard fails test_gm_fixture_audit. |
| M4b | Span [3, 1] over abcd. test_gm_reversed_span requires status 5 from both sizing and writing, position zero and untouched output. The mutant traps. |

## F8 — ledger

Both test rows now read replayed. The previous K suites are retained.
coverage.csv uses the six assigned BRIEF line counts. README records the
difference from counting LF bytes. The generic shader macro stays partial.

## F9 — runtime ownership

The adapter calls the K equality and default functions for all four
records. ABI out slots are initialized separately to avoid recursion.
K shape and field metadata drive debug names, tags and ordering. Rust
performs formatting through the caller's Formatter. The adapter packs
built-in arrays as contiguous rows and calls gm_array_f32, gm_array_u8,
gm_array_q or gm_array_pose. The static pose metadata uses K has_default
and child for every tag. The adapter provides Rust function pointers and
static storage. The original public constants remain Rust constants.
oracle/adapter/audit.rs exercises these paths alongside the unmodified
math and audio suites. No shipping Rust files change.

## F10 — scalar coverage

Added one million 16-word scalar rows to the original 103,512 full
packets. The new file holds three actual input words per row and all
16 Rust answers, including the 14 non-sqrt scalar functions. It covers
explicit ties, domain boundaries, very large angles, powers and seeded
inputs. The three-arm replay compares all result words. The native ABI
and Node Wasm loops also consume the whole stream. The receipt derives
row counts from file lengths and checks both completion logs.

## Round 1 result on dc92ac9b

The earlier check exited 0 with 6,349 replay checks and 128 suite
checks. It reported 97 mutation rejections. F11 invalidates one of those
results because that compiler silently accepted an unknown name. Only
96 of the original 97 were valid tests. Both targets
matched the 103,512 full packets and one million additional scalar rows.
The original Rust tests passed through K (18 debug, 14 release and one
explicit exhaustive release), along with three additional adapter checks
per profile and 130 audio tests.

## Round 2

### F11 — the shader edit hit a declaration

The previous check stopped with exit 1. I reproduced the diagnostic
[LSR0102] for the unknown K function `gm_shader_fns` on the current compiler.
The edit had renamed a declaration. oracle/mutate.py now searches inside
the selected body and changes the emitted prefix from `pub fn gm_` to
`pub fn gn_`. The edited module builds and fails
`test_gm_shader_generation`. The runtime mutation gate still requires
an actual failing check for every edit.

### F12 — NaN operand selection

oracle/audit.rs calls the Rust helpers with NaN and 1 in both orders
and with two NaNs. oracle/audit.lsrk compares the result words with
arithmetic NaNs normalized by class. Removing the first-operand NaN
clause from min (N1) or max (N1-max) fails `test_gm_fixture_audit`.

### F13 — unit magnitude and infinite exponent

The same Rust and K fixture covers bases bf7fffff, bf800000 and bf800001
with each infinity as exponent. Both unit cases return 3f800000.
Deleting the exact-unit branch (N3) fails `test_gm_fixture_audit`.

### F14 — short joined output

`test_gm_joined_room` checks span [0, 4] over abcd, with capacities
2, 3, 4 and 5. The first two require status 4, size 4, position zero
and unchanged bytes. The others require exact output and any spare
byte untouched. This checks the K contract directly. Removing the
refusal (N6) traps in that test. The separate gm_typed test remains.

### Implementation sweep

I ran kmutate once per game/math implementation file with its default
sample (up to 40, seed 1), two jobs and `bash oracle/accept.sh` in
each copy. This includes the generated definitions. The unchanged
vendor/game-data snapshot belongs to the dependency. There were no
timeouts. The two zero rows had no candidates under the tool's rules.

| File | Seeded | Initially refused | Caught by added checks | Equivalent | Added checks or gate |
|---|---:|---:|---:|---:|---|
| types.lsrk | 0 | 0 | 0 | 0 | Record declarations |
| array.lsrk | 40 | 37 | 3 | 0 | Unequal lengths and quaternion row positions |
| data.lsrk | 40 | 25 | 15 | 0 | Record sizes, invalid kinds, field tags, defaults and inline metadata |
| shader_fns.lsrk | 40 | 35 | 3 | 2 | Unsigned split, short suffix and embedded digits |
| shaders/expand.lsrk | 40 | 34 | 5 | 1 | Copy room, comparison boundaries, empty arguments, unknown call and final identifier |
| power.lsrk | 40 | 31 | 5 | 4 | Split exponents near overflow and ½, reciprocal, square and 2^27 |
| scalar.lsrk | 40 | 35 | 1 | 4 | Integral threshold at ±2^23 |
| turn.lsrk | 40 | 29 | 10 | 1 | 2/π digits, carry, rounding, extra digits and quadrant cut |
| vector.lsrk | 40 | 32 | 8 | 0 | Two half-turn ties, finite components and equality with one changed field |
| mix.lsrk | 0 | 0 | 0 | 0 | Forwarding functions, exercised by the named mutations |
| shaders/definitions.lsrk | 40 | 40 | 0 | 0 | Byte comparison with regenerated output |
| Total | 360 | 298 | 50 | 12 | |

The initial column includes build and regeneration failures. The
acceptance command joined the K sources, checked regenerated shader
definitions and ran the committed fixtures and Rust streams on Wasm.
During the sweep I added guard tests and enabled release optimization
for the copy builds. A fresh archive of the final code passed the
unchanged control with 39 checks, four overflow refusals and five
streams.

I rechecked the 62 survivors in a three-arm batch. Each edit used a
separate copy of the affected function and its callers up to the guard.
For repeated operators on one line I checked every matching position.
All 16 original guards passed. Of the 74 edited checks, 61 failed and
13 passed, including repeated positions. Mapping back to the sampled
edits gives the last two counts in the table. The
[equivalence notes](mutation-survivors.tsv) give the reason for each
remaining edit. The 16 regressions run in check.sh. This exploratory
sample is separate from the 101 named edits, each of which must produce
a test failure on every full run.

### Round 2 result

The full check exited 0 on 378c10b8 in a fresh build and cache directory
outside the checkout. The audit run recorded 6,350 replay
checks, 129 suite checks (19 shared with replay), 16 additional checks
and 101 named mutation failures. Native and Wasm each matched 103,512
packets and one million additional scalar rows. The native sweep covered
all 2^32 square-root inputs. The adapter passed the original math tests
(18 debug, 14 release and one explicit exhaustive release), three extra
checks per profile and 130 audio tests. Both targets verified with
504 of 590 library sites approved, or 605 of 747 with the packet probe.
The remaining sites keep runtime checks. The two verifier examples are
covered by the overflow refusal tests.

### Export and shader changes on 335a4d45

The [current evidence](evidence.json) includes the sibling consumer.
The 378c10b8 sweep above remains the record for unchanged files. On
335a4d45 I sampled the three changed or new implementation files with
the same kmutate options. The shader files use `bash oracle/accept.sh`.
The export uses `bash oracle/shared.sh local-test`, which runs the
consumer and compares the regenerated module with the vendored file.

| Implementation | Seeded | Initially refused | Caught on recheck | Timed out |
|---|---:|---:|---:|---:|
| shared/lerp.lsrk | 40 | 40 | 0 | 0 |
| shaders/expand.lsrk | 40 | 37 | 3 | 0 |
| shaders/definitions.lsrk | 40 | 40 | 0 | 0 |

All three remaining edits failed `test_gm_guard_branches` in a three-arm
batch and again in separate Wasm builds. Removing the depth-zero close
check makes `),` trap on stack index 4294967294. Disabling the signed
suffix loses `as_i32`. Inverting the width check joins `else if` into
one identifier. The unedited Wasm control passed 41 tests, four overflow
refusals and all five streams. The operator test replaces the checks of
the removed comparison scan. That suite had 18 additional checks.

## Round 3 on 3214567e

### F15 — the adapter accepted Rust answers

The earlier stage compared answers only. Replacing sin, sqrt and
mix::exact_lerp with Rust passed every consumer test. The new stage in
oracle/adapter/run.sh runs controls.py on the prepared adapter before
the ordinary math and audio tests.

* entries.py lists concrete calls, including operators, trait instances,
  record callbacks, short and windowed text paths, generated functions
  and the five shader texts. It checks the list against the names of K
  calls in the adapter. Removing a unary function from the adapter macro
  cannot remove its probe, since the unary list comes from the original.
* The clean build first compares each call with the unmodified Rust crate.
  In a separate test linkage, observe.rs changes one successful ABI return
  or edited buffer at a time. The caller must observe each change. This
  catches skipping K and discarding a successful K result. Instrumentation
  does not run in the normal consumer builds.
* For each entry, a separately compiled driver evaluates the adapter and
  substitutes the original Rust result at the caller boundary. The harness
  requires exit 42 and the exact lost-result diagnostics for that entry.
  A compiler error, trap, panic or unrelated mismatch fails the harness.
* X1 edits the three bodies directly in an extra build. It calls libm::sinf,
  f32::sqrt and the pinned number_mix body. I also tried these edits in a
  separate copy through run.sh. It stopped with the following output.

```
adapter control failed: unused K result sin gm_sin
unused K result sqrt gm_sqrt
unused K result mix::exact_lerp gm_lerp
```

### Signed zero, readers and limits

Before the change, the opposite-zero test returned false on all three
arms. gm_min and gm_max now follow the Rust host. The check compares
the exact sign and exercises both target configurations. The current
machine is arm64. The x86-64 convention comes from the earlier Linux
audit. See [the target rules](README.md#floating-point-portability).

The new seeded run compares typed_length and typed, two window modes,
length, joined, raw shader text and all four record readers. It checks
refusals, untouched bytes, reader positions, exact decoded bits and
re-encoding. The shader template generator compares literal acceptance
and WGSL against Rust and the emitted K against constructed source.
The deepest template nests 1,024 pairs. The adapter tests include a
4,295,032,832-byte logical join length using repeated references, split
UTF-8, exponents, hex literals and checked overflow in both profiles.
A maximum-offset regression initially failed on all three arms. Testing
the distance from the end now avoids adding two to 0xfffffffe.

There are no serde derives, runtime service calls or vendored base files.
The game-data snapshot stays local. All six coverage rows remain at
rung 3. General Rust macro expansion and const evaluation remain outside
the partial shader row's delivered scope.

### Implementation sweeps on this pin

Only the edited sources were sampled again. The earlier tables retain
the pins for the other files. The shared module used oracle/shared.sh
with local-test, the other files used oracle/accept.sh. The clean archive
passed 45 Wasm tests, four checked overflows, all five streams and both
signed-zero configurations.

| Implementation | Seeded | Initially refused | Caught by new test | Equivalent |
|---|---:|---:|---:|---:|
| shader_fns.lsrk | 40 | 39 | 0 | 1 |
| windows.lsrk | 40 | 38 | 2 | 0 |
| shared/lerp.lsrk | 40 | 40 | 0 | 0 |

The u32 conversion at line 9 is already explained in mutation-survivors.tsv.
Both window edits let the token counter grow beyond four. In a combined
recheck the 22 controls passed and both edits failed on all three arms.
test_gm_guard_digit_saturation checks the state on both sides of the cut.
A second full sample of windows.lsrk with that guard rejected 40/40.
There were no timeouts. In the earlier shader_fns.lsrk sample, forcing
the right-operand choice off survived on arm64. The acceptance gate now
runs both convention settings. The literal-end guard also covers missing
lookahead, hex e followed by minus, a sign without an exponent and
punctuation after e. These changes preceded the recorded shader sample.

### Round 3 result

On macOS arm64 with rustc 1.100.1 and compiler 3214567e, the full
check exited 0. The [receipt](evidence.json) records 134 concrete cases
over 114 K bindings, 134 rejected Rust substitutions and all three
direct X1 bypasses. The controls cover individual calls on the selected
inputs. The full uninstrumented build passed math 18 debug, 14 release,
one explicit exhaustive release and 130 audio tests. Six additional
tests passed on stock Rust and in both adapter profiles.

All 6,350 replays, 129 suite checks, 22 guards, two target configurations
and three import tests passed on the three arms. The three import tests
also passed on Wasm with 103,512 packets. Native and Wasm each matched
103,512 packets and one million scalar rows. The native generator ran
one million inputs per entry. All 101 named mutations were rejected.
All 2^32 native square roots matched software libm.

### Subsequent ownership pass on 3214567e

The [current receipt](evidence.json) supersedes the round 3 counts.
The shader adapter now uses one K batch for five constant outputs, and
K owns join boundaries and cumulative offsets. The three Pose child
callbacks have individual controls. There are 137 cases over 109
bindings. All 137 Rust substitutions and the separate X1 build failed
as intended. The new assembly sample rejected 38 of 40 edits. Both
equivalent local buffer sizes are listed in mutation-survivors.tsv.
The [sweep record](oracle/sweeps.json) contains the measured results
and input hashes. See [the ownership study](research.md#moving-shader-assembly-and-cursors-to-k-on-3214567e)
for the pre-edit comparison, guard inputs and remaining compiler limit.
