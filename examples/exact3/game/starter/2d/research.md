# Marker, view and host calls

The oracle records per-tick positions, targets, transform bits and message counts from actual simulations. It covers tap, hold, advance, idle, reversal, saturation and seeded inputs. The view vectors include the camera and all twelve shape commands at four sizes. The integration suite exercises the real scenario runner, save/load and seeded wrong pins. There is no downstream Rust package. Keep rung 2 despite the passing eight tests, drive pins, schema and native held run.

A nested cast of a negative layer passed native checks and trapped under Pilot. Binding the layer as i32 first fixed the mismatch. The shape row uses raw u32 words because imported records cannot contain slices or f32. The core, render, web, scenario and 2D snapshots are vendored unchanged. Local st_view, st_register, st_list, st_binding, st_producers, st_window, st_drive and st_schema specify the game’s calls into those engines and the native runtime. Rust still supplies the world, typed macro registration, ABI conversions, name tokens, shapes renderer, serialization, web exports, scenario and window driver. World storage owns published components. No allocation or saved handle survives a K call.

The baseline steps 16,000 ticks in 200 alternating held runs. Both arms use the same engine and return the world hash. The seven pairs include game-to-engine calls and process-wide peak RSS. Neither GPU drawing nor a browser is timed.

## Recorded checks

The archived source at `93248e5dd` passed 20 three-arm tests both with the committed vectors alone and after a byte comparison with a fresh Rust harvest. The replay caught 34 targeted mutations. Lean approved 63 sites and left 6 residual. The original and adapted builds passed the same 8 Rust tests with no Rust dependent available. The driver compares test names as well as counts and refreshes the library timestamp after restoring the workspace to prevent reuse of a harvest binary.

The release WebGame Wasm comparison in Node checks SHA-256 of the returned world hash and encoded frame at ticks 0, 1 and 60. The native comparison checks both pins on the written, loaded and restarted drive, the encoded drive, the schema output and the 60-tick held hash. No interactive window or browser ran.

Across seven alternating release pairs, Rust took a median 4,642,834 ns and K through the adapter took 4,631,708 ns. Median peak RSS was 9,289,728 bytes for Rust and 9,322,496 bytes for K. Every paired digest matched. See bench.json for individual measurements.

## Compiler update 2 and mutation audit

The current sweep rejected all 40 changes. In an earlier sample the camera comparison changed only when the height already equaled the minimum. Both paths returned the positive 4.0 bits. The unmodified game/dev live reload test runs the actual binary under Bun in both trees. It steps with the right action held, carries the state into a replacement process, compares the one-tick witness, goes back and restarts. This is a separate end-to-end check. The pinned workspace has no downstream Rust package.

Malformed saved markers can overflow the addition before the target clamp or the subsequent subtraction. K returns a separate code for each, before writing. The adapter restores the panic and message. Tests also distinguish insufficient output space from those arithmetic errors.

The full run used rustc 1.100.1 (20ddd0171 2026-11-25) and compiler `378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe` on macOS arm64. Linux x86-64 remains unverified. The standalone run omitted both Rust tree variables and the Rust revision. Its K and vector hashes in oracle/k-only.json match the full check in evidence.json.
