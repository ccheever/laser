# Starter 3D audit response

## F-3 · Rust comparison

The review machine lacked Metal. I reran the original harvest, the nine game tests and the drive, schema and held launchers on x86-64 Linux. The original and adapted results agree. Skipping the K turn fails four original scenarios. The starter has no separate dependent. The generic scenario drive, engine registries, world, rendering and native and web calls remain Rust. The highest row is rung 2.

The reviewer found no wrong result. T1 through T4 were refused by the existing axis, arrival, motion and stride checks. F-1 and F-2 concern Android.

## Math copy and floating point

The vendored shader_fns.lsrk now matches game/math. The join follows the math port in selecting the target's signed-zero tie rule. An optimized Rust probe checks all four signed-zero pairs for min and max. The generated float test compares both components of gm_sin_cos and the result of gm_powf with the original game math using the workspace's libm 0.2.16. It covers 8,192 cases including infinities, subnormals, both zeros and arbitrary float bits. NaNs compare by class and all other results by bits. The draw contract probe now runs for draw.lsrk as well as in the main replay. Cursor 57 ends the sequence and 58 must be refused. Relaxing the bound to 58 failed the replay in a scratch copy. The draw sweep was repeated with this test enabled. The 512 generated turns and the original draw comparisons still run. The data helpers remain the copies distributed with the math dependency.

## Reproduction and controls

Run `./check.sh` in the pinned environment with RUST_TREE pointing to Exact3. The check passed 61 tests on each K arm and wasm32. `./check.sh k-only` uses the committed inputs without a Rust tree.

The installed source check refused 14 of 14 separately compiled bypasses. All 14 used the original Rust body. This check compares the installed method list and body digests. It cannot alone establish that an output reaches its caller.

The lane recorded 290 refusals in 302 sampled changes. See mutation-survivors.tsv for equivalences. The check verifies the compiler, source lines and the SHA-256 manifest covering K, vendored inputs, the sweep script, vectors, tests and result tables. Observations on unchanged implementations were retained under the same compiler pin. The manifest records the current checkout and cannot retroactively attest to the earlier runs.
