# TC0 commands and pins

[observed] All commands below run from the repository root. The initial environment
inspection started at 2026-10-28 05:45:41 UTC; the lane deadline is 08:45:41 UTC.
No Rust or compiler source was changed. Network use was limited to MLX/pip
and discovering/fetching the pinned llama.cpp release. No commit or push was made.

[observed] Pins: macOS 27.0.1 / 26A434, SDK MacOSX27.0, runtime MSL 4.0
with safe math, metalfe 32023.921.6, Apple clang 21.0.0
(the exact output, executable paths and header/source SHA-256 hashes are in
[environment.json](results/environment.json)). Python 3.9.6, Node v26.11.1.
MLX and mlx-metal are both **0.29.3**. llama.cpp is **b7999**,
commit **0c1f39a9ae68d502bc73b2901e6985ae9f4557a1**, clean checkout.
This is the arm version selected for this experiment, not a claim of latest upstream.

[observed] Reproduction, including the only authorized network steps:

```sh
sh bench/tile/setup.sh > bench/tile/results/setup.log 2>&1
python3 bench/tile/run_suite.py --build --measure > bench/tile/results/suite.log 2> bench/tile/results/suite.stderr
python3 bench/tile/repeat_upstream.py > bench/tile/results/upstream-repetitions.log 2> bench/tile/results/upstream-repetitions.stderr
python3 bench/tile/summarize.py > bench/tile/results/summarize.log 2> bench/tile/results/summarize.stderr
python3 bench/tile/pin_environment.py
```

[observed] `setup.sh` spells out the venv install and pinned clone, including
an exact commit assertion. `.venv/`, `third_party/` and `.build/` are ignored
only inside bench/tile. No dependency was added to the Rust workspace.
For the initial install the actual command was
`bench/tile/.venv/bin/python -m pip install mlx`; it selected the pinned 0.29.3
wheels under Python 3.9. The log and freeze are retained. Future reproduction
installs those exact versions. An initial `git clone --depth 1 --branch b7000`
failed because that tag does not exist; `git ls-remote --tags --refs` restricted
to `b7*` resolved available release tags, then the clone used b7999.
Those are the only additional network requests made by this lane.

[observed] CMake and Ninja were absent. `build_llama.py` builds the pinned
GGML CPU and Metal backend libraries and the actual upstream test executable
with xcrun clang/clang++, then links our device-timing equivalent harness.
The source lists mirror the pin's CMakeLists.txt; no alternate build tool was
installed. All compiler/linker argv, including CPU flags and framework links,
are retained in [llama-build-commands.json](results/llama-build-commands.json).
The CPU reference backend uses Accelerate and the apple-m1 compiler baseline;
GPU kernels compile at runtime through the system Metal compiler.

[observed] The checkout remains unchanged. It is physically stored at
`third_party/raw/llama.cpp`, with relative symlink `third_party/llama.cpp -> raw/llama.cpp`.
This keeps frozen upstream Doxygen references inside ref-check's existing raw-data
exclusion, while preserving all recorded build paths. The first `npm run check`
failed with 230 such false references; that output is retained in
[npm-check-initial.log](results/npm-check-initial.log). The local commands were:

```sh
mkdir -p bench/tile/third_party/raw
mv bench/tile/third_party/llama.cpp bench/tile/third_party/raw/llama.cpp
ln -s raw/llama.cpp bench/tile/third_party/llama.cpp
```

[observed] A generated copy of
`tests/test-backend-ops.cpp` under `.build/llama/` adds the four requested
Q4_0 shapes for f32 and f16 inputs, with batch/repeat factors 1, and uses the
same case list in correctness mode. Upstream operation implementations,
precision settings, graph construction, perf warmup and one-second averaging
loop remain unchanged. The generated copy is reproducible from build_llama.py.

[observed] Every final build, probe and timing invocation's exact argv, UTC,
exit code, elapsed wall time, output paths, and before/after load averages are in
[run-commands.jsonl](results/run-commands.jsonl). The independent 4 GiB stream check
runs before the three timing epochs.
Every one of the 25 independent upstream perf invocations has the same metadata
in [upstream-commands.jsonl](results/upstream-commands.jsonl).
The environment commands are in [environment-commands.json](results/environment-commands.json).
Earlier exploratory timings were superseded by the retained epochs after
warmup was extended to 250 ms and full-significand synthetic inputs/scales were adopted; BAR uses only the named raw files in summary.json.

[observed] The upstream f32 commands, with their full parameter filter, were:

```sh
bench/tile/.build/llama/test-backend-ops test -o MUL_MAT -b MTL0 -p 'type_a=q4_0,type_b=f32,m=(2048|512|8192),n=1,k=(2048|8192),bs=\[1,1\],nr=\[1,1\],per=\[0,1,2,3\],k_v=0,o=1'
bench/tile/.build/llama/test-backend-ops perf -o MUL_MAT -b MTL0 -p 'type_a=q4_0,type_b=f32,m=(2048|512|8192),n=1,k=(2048|8192),bs=\[1,1\],nr=\[1,1\],per=\[0,1,2,3\],k_v=0,o=1'
```

[observed] Native f16 uses the same perf command with `type_b=f16` and exits
with SIGSEGV after the missing-kernel diagnostic. `run_suite.py` expects -11
for that one negative probe and disables core dumps for its child processes.
The successful equivalent decode commands are:

```sh
bench/tile/.build/llama/llama-bench f32
bench/tile/.build/llama/llama-bench f16-converted
```

[observed] Repository verification, after adding the requested new files to the index:

```sh
git add bench/tile
npm run check > bench/tile/results/npm-check.log 2>&1
```

[observed] Cargo was not run because this lane touched no Rust files.
