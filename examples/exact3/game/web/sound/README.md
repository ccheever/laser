# game/web/sound in Laser K

One Sound per successful creation. The web session owns its reader identity, confirmation and checkpoint. Sound owns the current delivery batch, history, counters and ledger. Borrowed pointers expire on mutation.

## Interface

| Rust item | K counterpart or boundary | State and effects |
|---|---|---|
| Sound | game/sound/encoder.lsrk, stream.lsrk | Producer dependency owns deliveries. |
| take_from, sound_take | gwn_take | K orders reader acquisition, delivery and completion. Session retains a refusal. |
| sound_calls!, export!, rollback! | gwn_* | Rust expands the downstream symbol declarations. |
| sound_new | gwn_admit | K requires a visible world before allocation. |
| sound_sounds, sound_open, sound_close | snd_copy, snd_open, snd_close | Sound lends output and session state. |
| sound_output, sound_output_len | gwn_abi_len, gwn_length | Sound lends batch bytes. |
| sound_count | gwn_count | K checks the index and selects the sentinel. |
| sound_keys, sound_keys_len | gwn_ledger, gwn_words | Ledger owns key storage. |
| sound_hold, sound_rewind, sound_confirm | gwn_hold, gwn_rewind, gwn_confirm | Session performs checkpoint, restoration or delivery. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.

## Audit trail

Use the pinned rustc and export K_PIN and EXACT3_PIN. Cargo runs offline and locked. The default check writes evidence.json under `$CARGO_TARGET_DIR/tiny/sound`. Use `./check.sh build` for the main K library without a Rust tree. The benchmark writes bench.txt in the same target directory. Round zero warms up. The rotating controls and K run share one RSS peak.

7 K cases passed on each of optimized native, ASan/UBSan, Pilot and Wasm (7 vectors). Lean approved 16 of 53 sites, leaving 37 residual checks. The check rejected 9 directed Wasm edits.

The native sensitivity check verified 8 controls in oracle/entries.txt. Each generated control binary selects a single change per process. Perturbing the K result must change the comparison. The Rust substitute must restore agreement. This measures the listed local sites and excludes upstream implementation calls.

The separate seed 1 sweeps rejected 8 of 8 mutations. See AUDIT-RESPONSE.md for the verified inputs and test categories. The shared driver is in game/web/store/oracle. To repeat the main sweep, export TINY_DRIVER as the absolute path of that run.py. Use `kmutate sound.lsrk --root . --fast './check.sh mutant' --run './check.sh replay' --max 8 --seed 1 --jobs 1`.

Scaffolding includes 65 local Rust adapter lines, 108 other harness and benchmark lines, 677 K test and vector lines, and 4 shell lines. The shared harness adds 527 lines counted once under game/web/store. These and generated bindings are excluded from implementation counts.
