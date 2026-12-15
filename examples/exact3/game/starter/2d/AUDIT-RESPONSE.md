# Starter 2D audit response

## Finding 6 — saved marker arithmetic

I added test_st_release_subtract and test_st_release_add before changing K. Both failed on all three arms, with 20 of 22 tests passing. I marked src/lib.rs partial during the fix.

| Saved at and target | Action | Checked behavior | Unchecked result |
|---|---|---|---|
| i32::MIN and 0 | Stride 4, no action | Subtraction overflow | (2147483644, 0) |
| 0 and i32::MAX | Stride 1, right pressed | Addition overflow | (-4, -160) |

The first Rust release probe in the pinned game workspace failed both wrapping expectations. Its Cargo.toml explicitly enables overflow checks in release. The reviewer used a standalone release consumer, whose default is unchecked. The adapter now respects the compiled arithmetic policy independently of debug assertions.

K detects an overflow before writing. For a refusal the adapter raises the corresponding Rust operation on fixed operands in the same compilation unit. In checked builds this produces the original panic text. In unchecked builds execution reaches st_tick_release. K wraps the requested target, the distance and the final position separately before publishing the marker and translation. The adapter never computes a marker value.

## Checks and coverage

- oracle/profiles.rs installs both saved components in a real simulation and calls TheGame::tick. The original library and the adapter each pass both cases in debug, workspace release and release with overflow checks disabled for this package. The tests check the panic message or the resulting position, target and translation bits. See saved_markers in evidence.json.
- The three-arm suite and direct Wasm test replay the two wrapping inputs. Checked cases retain separate precedence and no-write tests. Bypassing the K tick fails four unmodified tests. All 40 kmutate changes were refused.
- The five rows remain at rung 2. The library returns to complete after the profile comparisons. No Rust package depends on this crate at the reference pin. The separate Bun consumer test exercises reload. The engine supplies the saved-component schema, host and window operations. The adapter has no serde derive.

Run `./check.sh` with the pinned offline dependencies, including ab_glyph 0.2.32, which the Linux auditor lacked. The standalone `./check.sh k-only` needs no Exact3 tree. It can use rustc’s bundled wasm-ld. This rerun used compiler `9d7587d8ff26367b49c573e7b913cfbdd79e2d64` on macOS arm64.

## Rerun after merging `origin/port/exact3` at `49a000de2`

The vendored `2d`, `core`, `render-core`, `scenario` and `web` files were refreshed to equal their upstream copies. The whole check and the K-only check were rerun, and the vectors, K hash and test counts were unchanged. During the rerun, the game/dev reload step failed for a reason outside the port. Bun prints a shorter report, without passing test names, when the environment marks an agent harness (`CLAUDECODE=1`). The driver confirms that its filter selected the real case by finding `exact-game-starter-2d` in Bun's report, so this check failed while Bun reported `1 pass`. `oracle/reference.py` now clears `CLAUDECODE`, `AGENT` and `REPL_ID` for that one Bun run, and the guard is unchanged.
