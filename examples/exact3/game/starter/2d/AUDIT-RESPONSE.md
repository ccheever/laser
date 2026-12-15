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

## Second audit (VERIFIED WITH GAPS, 2026-12-15)

### Finding 1 — unchecked retry missed the left underflow

The auditor's S1 changed `checked and (requested<low or requested>high)` in `game.lsrk` to `requested<low or (checked and requested>high)`, and the full check accepted it. In unchecked release, a save at `(at=0, target=i32::MIN)` with a left press must move to `(4,160)`. S1 instead refuses with code 16 and writes nothing.

Clean K already matched Rust on these inputs, so there was no wrong answer to fix. The gap was in the tests. The new vectors below pass on clean K and fail under S1 in the three-arm replay, and S1 is now a targeted mutation.

- **`oracle/guard.lsrk`** (included verbatim in `oracle/vectors.lsrk`):
  - `test_st_release_left`: the auditor's case, `(0, MIN, stride 1, left) → (4, 160, 0x3d800000)`, plus `(−7, MIN+254, stride 255, left)` and `(MIN, MIN, stride 255, left)`.
  - `test_st_checked_left`: the same saves under the checked entry, which returns 16 with no write. This keeps a vector on each side of the guard.
  - `test_st_left_edge`: the first target that does not overflow, `(0, MIN+255, stride 255, left)`, checked in both modes.
  - `test_st_release_idle`: subtraction from `i32::MAX` and the `MIN+159` edge with no press.
  - `test_st_view_eleven`: an 11-word view row is refused untouched; slot 11 is written.
- **`oracle/mutations.json`** (41 entries) now includes S1 and `row.len<12` → `row.len<11`. Replay refuses both.
- **`oracle/profiles.rs`** installs saved markers in a real simulation through `TheGame::tick`. It adds `saved_left_addition`, `saved_idle_subtraction` and `saved_edges` in debug, workspace release and release without overflow checks. It checks the Rust panic text where Rust panics and the position, target and translation bits where it wraps.
- **`oracle/wasm.mjs`** replays the same release cases, with the left flag, through the release Wasm module.

A Rust retry body passed undetected before, because `skip_k` replaced only the first `st_tick`. `oracle/sites.tsv` now lists both `st_tick_release` rows (`ret` and `out`) with the runner `@profiles wrap`. Poisoning either fails the saved-marker profile tests in the overflow-unchecked release build. A retry body written in Rust removes the `st_tick_release` site, and the check stops.

### Finding 2 — the bypass check guarded one location

The full check now runs `oracle/sites.py` after `skip_k`. It lists every K call in the installed adapter, its example programs and `main.rs`. That list must equal `oracle/sites.tsv` (18 sites, 21 rows). A call rewritten in Rust drops out of the list and the check stops. Each row then routes that single occurrence through a generated wrapper that still calls K. The wrapper corrupts the result: `ret` flips one bit of the return value, and `out` inverts every bit of every slice K may write. The row's runner must then report a failure. Besides `@suite`, `oracle/hooks.py` adds three runners:

- **`@profiles`:** the saved-marker tests above.
- **`@webgame`:** a new test (`oracle/webgame.rs`) that `<TheGame as WebGame>::identity()` equals the saved identity, run on both arms.
- **`@programs`:** the shipped `drive` and `schema` examples and the native binary with a scripted held-key run, a report and an encoded frame stream. Every output must equal unmodified Rust's.

All 21 rows fail. See `k_sites` in `evidence.json`.

### Mutation sweep

`kmutate game.lsrk --root . --run 'python3 -B oracle/replay.py' --max 2000 --seed 1` seeded 333 faults, and 4 survived (`oracle/kmutate-game.tsv`). Against the new vectors (`oracle/kmutate-game-recheck.tsv`), `test_st_view_eleven` refuses the row-length survivor on line 83. The 3 clamp survivors on lines 25, 26 and 76 are equivalent and recorded in `mutation-survivors.tsv`.

### Rerun on compiler update 6

After merging `origin/port/exact3` (335a4d45), the vendored `2d` copies were refreshed to upstream. None is joined. The full check passed on `335a4d4504eec71fe52b2eec6c4cfcbad0c7b039`:

- 27/27 three-arm vectors;
- 41/41 targeted mutations refused;
- 8/8 crate tests in each build;
- 5 saved-marker profile tests in each of three profiles on both arms;
- the WebGame identity on both arms;
- matching program outputs (drive pins, schema, held keys, report, frames);
- native reload;
- `skip_k` failing four tests;
- 21/21 poisoned sites refused;
- the web build.

The K hash is unchanged at `71b4afb1…`. The five rows stay at rung 2, because no Rust package depends on this crate at the reference pin.
