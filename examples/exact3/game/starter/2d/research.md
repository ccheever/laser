# Marker, view and host calls

The oracle records per-tick positions, targets, transform bits and message counts from actual simulations. It covers tap, hold, advance, idle, reversal, saturation and seeded inputs. The view vectors include the camera and all twelve shape commands at four sizes. The integration suite exercises the real scenario runner, save/load and seeded wrong pins. There is no downstream Rust package. Keep rung 2 despite the passing eight tests, drive pins, schema and native held run.

A nested cast of a negative layer passed native checks and trapped under Pilot. Binding the layer as i32 first fixed the mismatch. The shape row uses raw u32 words because imported records cannot contain slices or f32. The core, render, web, scenario and 2D snapshots are vendored unchanged. Local st_view, st_register, st_list, st_binding, st_producers, st_window, st_drive and st_schema specify the game’s calls into those engines and the native runtime. Rust still supplies the world, typed macro registration, ABI conversions, name tokens, shapes renderer, serialization, web exports, scenario and window driver. World storage owns published components. No allocation or saved handle survives a K call.

The baseline steps 16,000 ticks in 200 alternating held runs. Both arms use the same engine and return the world hash. The seven pairs include game-to-engine calls and process-wide peak RSS. Neither GPU drawing nor a browser is timed.

## Recorded checks

The archive passed 22 three-arm tests both without Rust and after a fresh Rust harvest. All 39 targeted mutations failed replay. Lean approved 63 sites and left 8 residual. The original and adapted builds passed the same 8 Rust tests with no Rust dependent available, plus both malformed saved-marker cases (`saved_addition` and `saved_subtraction`) under debug, workspace release and release with `overflow-checks=false`. Bypassing `st_tick` in a disposable overlay caused 4 test failures. The driver verifies test names and counts.

The release WebGame Wasm comparison in Node checks SHA-256 of the returned world hash and encoded frame at ticks 0, 1 and 60, and the standalone Wasm smoke test checks `st_tick_release` wrapping for both audit cases. The native comparison checks both pins on the written, loaded and restarted drive, the encoded drive, the schema output, the 60-tick held hash and the unmodified game/dev Bun live reload test. No interactive window or browser ran.

Across seven alternating release pairs on compiler 335a4d45 (update 6), Rust took a median 4,824,750 ns and K through the adapter took 4,830,750 ns. The per-pair K/Rust ratio ranged from 0.78 to 1.12. That range crosses parity, so the comparison is inconclusive. Median peak RSS was 9,289,728 bytes for Rust and 9,273,344 bytes for K. Every paired digest matched. The host load average was about 34. The update 4 run gave 4,227,584 and 4,475,125 ns. See bench.json for individual measurements.

## Mutation audit and compiler update 4

The fresh 40-fault `kmutate` sweep rejected all 40 changes. Both malformed saved-marker overflow cases (`(i32::MIN, 0)` with stride 4 and `(0, i32::MAX)` with stride 1 and right pressed) now have dedicated K replay vectors (`test_st_release_subtract` and `test_st_release_add`), direct Wasm assertions, targeted mutations and three-profile Rust integration checks (`saved_markers` in evidence.json).

The driver searches the active Rust toolchain for wasm-ld when it is absent from PATH. The full run used rustc 1.100.1 (20ddd0171 2026-11-25) and compiler `9d7587d8ff26367b49c573e7b913cfbdd79e2d64` on macOS arm64. This revision has not been rerun on Linux. The standalone run omitted both Rust tree variables and the Rust revision. Its K and vector hashes in oracle/k-only.json match the full check in evidence.json.
