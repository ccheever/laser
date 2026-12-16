# Bake audit response

## F-3 · Rust comparison

The review machine lacked Metal. I repeated the harvest and integration on x86-64 Linux. The adapter matched the original vectors. Each Cargo arm including GPU census passed 41 tests, ignored 13 and failed the same four Vulkan tests. The check compares the failure names, counts and exit status and retains the output in evidence.json. Missing spirv-val 2025.1 still blocks those tests. The test row stays partial at rung 1. The source stays partial at rung 2 because Rust still supplies world and renderer callbacks, WGSL reflection, manifest decoding, parts of layout tracking and backend compilation.

The reviewer saw no wrong answer and refused B1 through B4. The retained vectors cover the final verification row, duplicate keys, group separation and the capture end boundary. The runtime lookup bypass breaks the compute and mixed module test. F-1 and F-2 concern Android.

## Size and text checks

The new count test first failed because the K signature could not represent 2³². BakeReport now passes all three usize counts through u64, without a narrowing unwrap. The test checks the full decimal range, exact space and one byte short. A further 8,192 metadata payloads compare against Rust across all four targets. These include embedded NUL, Unicode, both digests and large counts. They exercise manifest text assembly along with the million name parses, million table decodes and 1,024 catalog insertions.

K now specifies catalog loan growth in wide arithmetic capped at u32::MAX. This does not establish support for a catalog larger than one addressable K slice. A full catalog that cannot grow returns an explicit error. The report, chunk and growth implementations received new sweeps.

The adapter lends long target names and world strings to K in pieces. The check compares original and adapted parse errors, baked metadata and renderer-none files for lengths 4,096 through 16,384, including a split UTF-8 scalar and embedded NUL. The byte comparison is recorded as large_fields_sha256.

## Reproduction and controls

Run `./check.sh` in the pinned environment with RUST_TREE pointing to Exact3. The check passed 44 tests on each K arm and wasm32. `./check.sh k-only` uses the committed inputs without a Rust tree.

The installed source check refused 23 of 23 separately compiled bypasses. Thirteen used the original body. For three incompatible bodies and seven new adapter methods the compiled bypass stops at the entry. This check compares the installed method list and body digests. It cannot alone establish that an output reaches its caller.

The lane recorded 268 refusals in 271 sampled changes. See mutation-survivors.tsv for equivalences. The check verifies the compiler, source lines and the SHA-256 manifest covering K, vendored inputs, the sweep script, vectors, tests and result tables. Observations on unchanged implementations were retained under the same compiler pin. The manifest records the current checkout and cannot retroactively attest to the earlier runs.

The game/data copies match the revision in vendor/data/SNAPSHOT. The two base files match snapshot 007 at this checkout. The check discovers the newest numbered snapshot and compares bytes.
