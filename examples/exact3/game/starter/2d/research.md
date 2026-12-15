# Marker, view and host calls

The oracle records per-tick positions, targets, transform bits and message counts from actual simulations. It covers tap, hold, advance, idle, reversal, saturation and seeded inputs. The view vectors include the camera and all twelve shape commands at four sizes. The integration suite exercises the real scenario runner, save/load and seeded wrong pins. There is no downstream Rust package. Keep rung 2 despite the passing eight tests, drive pins, schema and native held run.

A nested cast of a negative layer passed native checks and trapped under Pilot. Binding the layer as i32 first fixed the mismatch. The shape row uses raw u32 words because imported records cannot contain slices or f32. The core, render, web, scenario and 2D snapshots are vendored unchanged. Local st_view, st_register, st_list, st_binding, st_producers, st_window, st_drive and st_schema specify the game’s calls into those engines and the native runtime. Rust still supplies the world, typed macro registration, ABI conversions, name tokens, shapes renderer, serialization, web exports, scenario and window driver. World storage owns published components. No allocation or saved handle survives a K call.

The baseline steps 16,000 ticks in 200 alternating held runs. Both arms use the same engine and return the world hash. The seven pairs include game-to-engine calls and process-wide peak RSS. Neither GPU drawing nor a browser is timed.

## Recorded checks

The compiled K passed 18 three-arm tests and the suite refused 28 seeded mutations. Lean approved 62 sites and left 6 residual. The reference and adapter each passed the same 8 tests with no Rust dependent available. The runner compares names as well as counts and invalidates restored library timestamps to exclude cached harvest tests.

The release WebGame Wasm comparison in Node checks SHA-256 of the returned world hash and encoded frame at ticks 0, 1 and 60. The native comparison checks both pins on the written, loaded and restarted drive, the encoded drive, the schema output and the 60-tick held hash. No interactive window or browser ran.

Across seven alternating release pairs, Rust took a median 4,624,459 ns and K through the adapter took 4,582,167 ns. Median peak RSS was 9,355,264 bytes for Rust and 9,289,728 bytes for K. The paired digests matched. See bench.json for individual measurements.

## Compiler update 2 and mutation audit

The automatic sweep refused 39 faults. At the only changed boundary for the survivor, height already equals the positive minimum, so both paths return the bits of 4.0. The argument is in mutation-survivors.tsv. The unmodified game/dev live reload test runs the actual binary under Bun in both trees. It steps with the right action held, carries the state into a replacement process, compares the one-tick witness, goes back and restarts. This is a separate end-to-end check. The pinned workspace has no Rust reverse dependency.
