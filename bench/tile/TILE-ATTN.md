# TC4 split-KV decode attention

[observed] Attention schedule search now uses `laser tile tune`, including
both checked dispatches in each sample. [TILE-TUNE.md](TILE-TUNE.md) records
the 24-candidate context-1024 search. `tile_attn_run.py` remains the paired
handwritten baseline comparison below, not a separate schedule selector.

All timings below are **unofficial (Studio B, shared)**, measured 2026-10-28.
This delivers LLP 0010 §5.7.6 TC4 item 3 as a named tile primitive, with the
reference, checked schedule, and numerical contract in
[`SEMANTICS.md`](../../crates/laser-tile/SEMANTICS.md#tc4-named-decode-attention).

## Implementation and correctness

[observed] `attend_decode q,kc,vc,L,SPLITS` implements batch-one grouped-query
attention with 32 query heads, 8 KV heads, dimension 64, fp32 Q/output and fp16
KV caches. Its CPU meaning is ascending-dimension fp32 FMA, full-context stable
softmax, and ascending-token fp32 FMA of normalized weights. Split counts do
not alter that reference. The Rust reference matches the original
[`decode_reference.h`](decode_reference.h) bit-for-bit on all 6,144 output
coordinates in the three 1024-token fixtures. The exported fixture uses the
same xorshift seed, fp16 rounding, and uniform/peaked/signed construction as
the original corpus (seed resets per case). The sharp peak is token `317 % L`.

[observed] Lowering keeps online `(maximum,denominator,weighted-values)` carries
per SIMD group, publishes checked local records, and merges them into one
66-float record per `(query head,split)`. A second dispatch merges those records
in ascending split order. Empty splits have explicit zero-weight handling.
Both stages pass TC3, including complete collective participant/footprint checks
and unique record ownership. The host checks the record producer/consumer
relationship, then runs both dispatches in one command buffer with a buffer
dependency barrier. At 8 splits/256 threads, local scratch is 2,112 bytes and
global records are exactly 67,584 bytes. There is no cross-threadgroup barrier.

[observed] The opt-in corpus ran **288 schedules**, checking **589,824 output
coordinates**: three corpora × L={1,7,1024,4096} × splits={1,4,8,16,32,64} ×
threads={32,64,128,256}. All passed. The maximum absolute errors across split
and thread choices were:

| Context | Uniform | One sharp peak | Signed large logits |
|---:|---:|---:|---:|
| 1 | 0 | 0 | 0 |
| 7 | 4.47035e-8 | 0 | 3.57628e-7 |
| 1024 | 0 | 0 | 2.20537e-6 |
| 4096 | 0 | 0 | 4.70877e-6 |

[observed] An additional **18 device schedules** exercise ragged partitions:
signed corpus, lengths 7/1024/4096, splits 3/7/31, threads 32/256. All passed.
The 1024-token signed case also corrupts device coordinate 107 by adding 0.125;
the attention comparator rejects it with `E_AGREEMENT`. Matching nonfinite
outputs are rejected too. CPU negative tests reject two splits writing one
record, missing local synchronization, incomplete collective participants,
out-of-bounds records, mismatched producer/consumer storage, and a missing
record producer. The automatic matmul envelope explicitly rejects attention.

[observed] The same opt-in run passed the existing device numeric/conversion,
q4, reduction, matmul, and carry tests. Evidence:
[device tests](results/tc-attn/final/device-tests.log),
[ragged cases](results/tc-attn/final/ragged-device-tests.log),
[C++/Rust reference comparison](results/tc-attn/final/reference-validation.jsonl).
Legacy device-test stderr includes incidental GPU timestamps from correctness
launches without the timing lock; those are excluded from all timing results
here. The envelope's transcendental and rounding argument remains [inferred]; passing
a finite corpus does not establish a universal exp bound or a refinement proof.

## Timing at context 1024

[observed] Apple M5 Ultra, macOS 27.0.1 (26A434), Metal Shading Language 4.0
for **both** arms, safe math and precise floating functions. The generated arm
uses the exact checked source from `attention::emit_plan`; the comparison arm
uses the unchanged `attn_split`/`attn_combine` in `decode_kernels.metal`.
Both use 8 splits and 256 threads for split, the same signed-logit input, and
two dependent dispatches in one serial encoder and command buffer. Generated
combine uses 32 groups of 64 threads; the original uses 16 groups of 128.
The generated split specializes loop bounds and uses interleaved 66-float
SIMD scratch records; the original keeps separate maxima/denominator/value
arrays. Both have the same 2,112-byte static threadgroup footprint.

[observed] Five counterbalanced epochs alternate generated/handwritten order,
with a separate process per measured arm. Each process validates both arms on
all three corpora before timing; each measured arm is checked again afterward.
Every epoch held `~/projects/laser-lanes/.gpu-timing.lock`, acquired with atomic
`mkdir` (15-second retry interval) and released with `rmdir`. Each epoch ran two processes of at most 0.379 seconds each, well
within the ten-minute limit. The runner limits each subprocess to
240 seconds and releases the lock on errors. Each arm warms for at least
250 ms and five iterations, then retains 25 samples: **125 samples per arm**.

[observed] Device time is command-buffer `GPUStartTime` to `GPUEndTime`; host
time includes encoding, commit and wait. Shader/host compilation, allocation,
fixture creation, and correctness checks are excluded. Medians and p10/p90
below pool the 125 samples, without combining the earlier MSL 3.1 exploration.

| Arm | Device median µs | p10–p90 µs | Host median µs | Five device epoch medians µs |
|---|---:|---:|---:|---|
| Emitted, checked | 22.750 | 22.625–22.958 | 177.791 | 22.833, 22.750, 22.750, 22.667, 22.792 |
| Hand-written split-KV | 31.083 | 30.750–31.375 | 188.125 | 31.125, 31.000, 31.167, 31.250, 30.875 |

[observed] This local comparison is **1.366×** by device median, or **26.81%
lower device latency**, for the emitted pair. All post-timing outputs passed
the same predeclared per-head attention envelope. The one-minute load was
10.402 throughout the short final epoch sequence. Process snapshots recorded
Metal compiler/video decoder services and a `tc-gemv` CLI test process.
Snapshots cannot rule out short GPU jobs between samples, and the timing lock
does not exclude other lanes' correctness work. These are shared-machine
measurements, not a quiet-machine or end-to-end model result. No cause for the
kernel timing difference is established by hardware counters.

[observed] Raw samples, load/process/argv/hash journal, and pooled statistics:
[final results](results/tc-attn/final/summary.json),
[journal](results/tc-attn/final/commands.jsonl). Earlier files directly under
`results/tc-attn/` are exploratory evidence with generated MSL 3.1; the final
comparison and corpus use MSL 4.0. The benchmark reads sources exported by the
checked Rust API, rather than reconstructing a lookalike kernel.

## Reproduce offline

```sh
cargo build -p laser-cli --release --offline
python3 bench/tile/tune_shapes.py --family attention --output bench/tile/results/tc-tune/attention-reproduction
LASER_TILE_DEVICE=1 cargo test -p laser-tile device_attention -- --nocapture --test-threads=1
python3 bench/tile/tile_attn_run.py --output-dir bench/tile/results/tc-attn/reproduction --build --validate --time --epochs 5
cargo run -p laser-cli --bin laser -- tile run crates/laser-tile/examples/attend_decode.tile --param L=1024 --param SPLITS=8 --param D=64 --threads 256 --device --human
```

[observed] The runner compiles only local Rust and Objective-C++ sources with
the installed system toolchain; it performs no network operation. CPU-only
`cargo test -p laser-tile` skips GPU work unless `LASER_TILE_DEVICE=1` is set.
Benchmark timing itself acquires the shared lock. `laser tile emit` prints both
checked entries in one translation unit; library callers use `AttentionPlan`
and `attention::run_device` for the exact two-dispatch host sequence.

[inferred] Open work is Lean attention semantics/refinement, a toolchain-level
exp accuracy guarantee, graph fusion beyond this primitive, contexts above
4096/other model shapes, and full-model token agreement. The measured kernel
comparison does not establish the end-to-end gate in LLP 0010 §5.7.5.
