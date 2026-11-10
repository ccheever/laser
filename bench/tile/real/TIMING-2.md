# Two decode memory regimes — 2026-11-09 Pacific

[observed] `run2.py` uses the existing atomic-mkdir timing lock and its
540-second epoch budget. Every timed invocation and retained capture/smoke
run has before/after uptime, load, PID, status and executable-only process
snapshots from `protocol.run`. These measurements are unofficial on shared
Studio A. Setup/smoke files are separate from `results/b1/timing/`.

[observed] Each of sixteen epochs **per regime** has three cyclic arm-order
blocks: ABC/BCA/CAB, reversed on alternate epochs. Every arm occupies every
position exactly once within each epoch; all six permutations occur eight
times per regime. Regime order also reverses on alternate epochs. No epoch
is discarded. Each invocation warms for at least five runs and 250 ms.

[observed] There are 28 samples per invocation instead of b0's 25: two complete
passes over fourteen layers make each layer's contribution equal within every
block and epoch. That gives 16*3*28=1344 samples per arm per regime. Repeated
uses layer 2 throughout. Rotating executes layers 2,3,...,15 twice, **one layer
per sample**, with its own true input, gains, weights and cache. Warmup ends
at a complete rotation boundary, so the first timed sample follows layer 15.

[observed] All fourteen weight sets are allocated before warmup and remain
resident. Tile uses 14*34,209,792=478,937,088 projection-weight bytes; GGML
uses the same Q4_0 payload. MLX's lossless affine g32 layout uses
14*38,010,880=532,152,320 bytes, including fp16 scale and bias. These exclude
norm gains, K/V and intermediate buffers. No weight upload, model loading,
allocation, shader compilation, CPU reference or validation enters a device
sample. No synthetic cache-flush buffer substitutes for distinct real layers.

[observed] `build_rotate2.py` changes the benchmark host's resident-buffer
selection only. It checks that every layer's six compiler-emitted shaders
match byte for byte and uses the unchanged checked exports. The tile source
comes from the existing host driver, with one buffer bank selected per run;
GGML builds the existing graph separately for each bank on one backend.
The MLX arm calls the pinned `decode_mlx.make_layer(True)` for each bank.
All graphs retain the same stage/cache validation and tolerances. Tile's
unchanged input-only envelope is invoked after every epoch and still refuses.

[observed] Tile uses one command buffer and six dispatches. GGML/MLX use the
existing commit timestamp hook, reporting the first-to-last positive-duration
command-buffer device span; counts, summed durations and host latency are
retained separately. Only the layer is timed: final norm/head/sampling are
excluded in both regimes for all arms. Tile/GGML use fp32 activations and
Q4_0 weights; MLX uses fp16 activations and affine Q4 g32 weights. All use fp16
KV. The precisions are deliberately stated on `REPORT-2.md`'s timing table.

[inferred] Rotation is the requested cold-weight proxy: it removes immediate
reuse of a single 36 MB layer. It does not measure cache misses or establish
that every load reaches DRAM. Different layers also have different activation
values. The result is a memory-regime diagnostic, not full-model throughput.

[observed] Reproduce offline from the worktree root, reusing b0's pins:

```sh
python3 bench/tile/real/capture2.py
src="$HOME/projects/laser-lanes/_src/b0"
"$src/bench/tile/.venv/bin/python" bench/tile/real/load_layer2.py
python3 bench/tile/real/build2.py --export 2 3 4 5 6 7 8 9 10 11 12 13 14 15
"$src/bench/tile/.venv/bin/python" bench/tile/real/check2.py
python3 bench/tile/real/build_rotate2.py
python3 bench/tile/real/run2.py
python3 bench/tile/real/summarize2.py
```

[observed] `capture2.py` requires the locally built pinned library. Its build:
`cmake -S ~/projects/laser-lanes/_src/b0/llama.cpp -B ~/projects/laser-lanes/_src/b1/llama-build -DLLAMA_BUILD_TESTS=OFF -DLLAMA_BUILD_EXAMPLES=OFF -DLLAMA_BUILD_TOOLS=OFF -DLLAMA_CURL=OFF -DGGML_METAL_EMBED_LIBRARY=OFF`, then
`cmake --build ~/projects/laser-lanes/_src/b1/llama-build --target llama -j 6`.
No network was used. Generated host sources and artifact hashes are retained
under `results/b1/`; no binaries or weights are committed. `run2.py` refuses
to overwrite an existing timing invocation; choose a fresh results directory
for a new series rather than replacing this evidence.

[observed] An initial capture setup attempt failed before decode because the
runtime Metal compiler could not resolve `ggml-common.h`. `capture2.py` expands
the two pinned local header includes into the staged shader resource; no
shader arithmetic is changed. The successful capture is retained. Raw tool
logs preserve their original whitespace, including trailing spaces.
