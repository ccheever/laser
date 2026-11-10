# Studio A setup and synthetic sanity — all timings unofficial

[observed] Work started 2026-11-10 06:55 UTC (2026-11-09 Pacific), on branch
`b0-tile-real`. Only this machine was used. Downloads, virtual environment,
third-party checkout, Cargo target, compiled harnesses, and binary buffers live
under `~/projects/laser-lanes/_src/b0/`. No compiler source changed.

[observed] Governing context: root LLP 0000; empty `llp/foundation/`;
`llp/current/0010` → LLP 0010 §5.7.5–7 (in-flight), §12; tile BAR, SHAPES,
COMMANDS, TILE-LAYER, TILE-PREFILL, TILE-TUNE, both TC6 crate reports, SEMANTICS,
and `issues/20261028-tile-decode-layer-end-to-end.md`.
The implemented envelope/refusal policy binds; the real-model bar remains open.
The requested reports and loader stay within the assigned experiment; no new
LLP, tracker, gate, or process machinery was added. Orient hand-off: none.

[observed] Local inventory and SHA-256 identities are in
[environment-local.json](results/environment-local.json), including SDK headers,
compiler sources, compiled exporters and baseline executables. The unchanged
pin script's failed invocation is retained in
[pin-environment.log.stderr](results/pin-environment.log.stderr).

| Pin | Studio A observation / deviation |
|---|---|
| Hardware | M5 Ultra, 80 GPU cores, 256 GB; machine model Mac17,15 |
| macOS | 27.0.1, 26A434, matches original |
| SDK | MacOSX27.2.sdk; original was 27.0 |
| Clang | Apple 21.0.0, clang-2100.4.1.1 |
| Metal | Runtime MSL 4.0 safe/precise compilation succeeds; standalone `xcrun metal` absent |
| metalfe | Cannot reproduce/pin original 32023.921.6: optional Metal Toolchain absent |
| Rust | 1.97.0 (2d8144b78); decode report used 1.99.1 |
| Python / Node | Python 3.9.6 venv; Node 24.21.0 |
| MLX / mlx-metal | 0.29.3 / 0.29.3 wheels, exact original pins |
| llama.cpp | b7999, clean `0c1f39a9ae68d502bc73b2901e6985ae9f4557a1` |

[observed] MLX uses pinned binary wheels, as COMMANDS/setup.sh prescribe;
MLX itself was not source-compiled. The host driver, tile crate/exporters, GGML
CPU/Metal sources, and synthetic/real harness executables were rebuilt locally.
The direct four-job clang build uses the original source lists/flags, despite
CMake being available here. [Build argv](results/llama-build-commands.json).
No system-wide installs or Xcode component download occurred.

[observed] Additional venv-only loader tools are numpy 2.0.2, tokenizers 0.22.2,
safetensors 0.7.0, PyYAML 6.0.3, tqdm 4.70.1, requests 2.32.5; transitive pins
are retained in environment-local.json. The GGUF reader is the pinned llama.cpp
`gguf-py` source, imported directly, rather than an independently versioned wheel.

[observed] Existing harness sources are copied to `_src/b0/bench/tile/` so their
hard-coded relative paths do not write outside this lane. Only prefill_build's
Cargo manifest path and pin_environment's Git cwd are adapted. Original and
staged hashes are in [staged-source-hashes.json](results/staged-source-hashes.json).
The model graph, numerical tolerances, schedules and timer code are unchanged.
The real GGML graph adds external loading, base-500000/stored-factor RoPE and
output capture; see [build_real.py](build_real.py). All other artifacts stay
outside git; results here are text only.

[observed] Initial setup commands, from the worktree root (define `src` below):

```sh
src="$HOME/projects/laser-lanes/_src/b0"
python3 -m venv "$src/bench/tile/.venv"
"$src/bench/tile/.venv/bin/python" -m pip install mlx==0.29.3 mlx-metal==0.29.3 numpy==2.0.2 tokenizers==0.22.2 safetensors==0.7.0 PyYAML==6.0.3 tqdm==4.70.1 requests==2.32.5
git clone --depth 1 --branch b7999 https://github.com/ggml-org/llama.cpp.git "$src/llama.cpp"
# bootstrap copies sources, checks the pin, builds host/exporters and GGML.
python3 bench/tile/real/bootstrap.py
python3 bench/tile/real/fetch_weights.py
python3 bench/tile/real/sanity.py decode
python3 bench/tile/real/sanity.py prefill
"$src/bench/tile/.venv/bin/python" bench/tile/real/load_layer.py
python3 bench/tile/real/build_real.py
python3 bench/tile/real/run_real.py
"$src/bench/tile/.venv/bin/python" bench/tile/real/format_check.py
"$src/bench/tile/.venv/bin/python" bench/tile/real/agreement.py
python3 bench/tile/real/summarize.py
```

[observed] Public immutable weight revisions, every downloaded hash, LFS hash
verification, source URLs and license identifiers are in
[weights.json](results/weights.json). Both sources declare `llama3.2`:
the [Meta Llama 3.2 Community License](https://github.com/meta-llama/llama-models/blob/main/models/llama3_2/LICENSE)
and its Acceptable Use Policy; license text is also retained in downloaded
model cards. These are community quantizations; no Meta-gated download was needed.

| File under `_src/b0/models/` | Source revision | SHA-256 |
|---|---|---|
| `gguf/Llama-3.2-1B-Instruct-Q4_0.gguf` (773,025,920 B) | bartowski `067b946cf014b7c697f3654f621d577a3e3afd1c` | `fa0390e7c043f89ae1847bd6682d748041a99d4ef3de0e0b27d33b6af97a8be8` |
| `mlx/model.safetensors` (695,283,921 B) | mlx-community `08231374eeacb049a0eade7922910865b8fce912` | `35e396644bca888eec399f9c0f843ec7fa78b8f8c5e06841661be62b4edf96dd` |

[observed] Eight epochs × 25 device samples per arm, all retained. The three
arms rotate order and reverse in the second half. Each epoch acquires the
existing `~/projects/laser-lanes/.gpu-timing.lock` by atomic mkdir, releases by
rmdir, and has the existing 540-second budget. No existing lock was recovered.
Every run's `*.command.json` contains exact argv, exit, PID, before/after uptime,
load and executable-only process snapshots. Epoch JSON records lock durations.
Warmup is at least five runs and 250 ms per arm; weights/buffers are resident.
Decode uses the unchanged six-dispatch plan; selected prefill uses unfused
q4 conversion + MPP, flash attention, 64×32/BK64 and matched staged-SIMD
conditioning. Conditioner samples are retained separately and excluded from
layer summaries by their explicit `prefill_conditioning` kind.

| Synthetic layer | Arm | Studio A median µs (p10–p90) | Studio B median µs |
|---|---|---:|---:|
| Decode | Tile | 60.54 (59.87–74.46) | 137.06 |
| Decode | MLX | 77.75 (76.00–111.79) | 161.21 |
| Decode | llama.cpp | 93.33 (92.50–130.25) | 198.69 |
| Prefill M=512 | Tile | 1297.92 (1289.46–1310.12) | 1314.46 |
| Prefill M=512 | MLX | 2305.87 (2295.25–2337.63) | 2308.19 |
| Prefill M=512 | llama.cpp | 2703.29 (2658.37–2739.75) | 2692.46 |

[observed] All synthetic baseline and post-epoch tile agreement checks pass.
Raw runs: [decode](results/sanity-decode/), [prefill](results/sanity-prefill/),
[summary](results/timing-summary.json). All intervals use existing command-buffer
GPU clocks/hook spans; CPU setup, compilation and checking are excluded.
Epoch holds were at most 8.68 s (decode), 7.79 s (prefill), and 2.25 s
(real). Before/after one-minute loads spanned 3.82–4.34, 3.43–3.82,
and 2.46–2.83 respectively. Runs share the machine with CPU-heavy lanes;
load is not GPU utilization.

[inferred] Decode is in a much faster regime than Studio B's reported medians;
this run does not identify whether SDK, device state or another cause explains
it. Within this series tile epoch medians span 59.96–74.54 µs and MLX
75.63–112.00 µs. No epochs are discarded, and no quiet-machine claim is made.
