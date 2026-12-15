# Response to the independent game/math audit

The audit used Linux x86-64 at c1d03708. The follow-up uses macOS
arm64, Rust 1.100.1 and Laser dc92ac9b. [Evidence](evidence.json)
records the exact pins, host and commands. The coordinator decides
whether any row advances beyond rung 3.

## F1 — opposite zeros in min and max

Kept K's deterministic first-operand tie rule. The Rust result can be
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

## Follow-up result

The full check exited 0. The 6,349 replay checks, 128 suite checks and
all 97 mutation rejections are recorded in evidence.json. Both targets
matched the 103,512 full packets and one million additional scalar rows.
The original Rust tests passed through K (18 debug, 14 release and one
explicit exhaustive release), along with three additional adapter checks
per profile and 130 audio tests. The independent rerun remains with the
coordinator.
