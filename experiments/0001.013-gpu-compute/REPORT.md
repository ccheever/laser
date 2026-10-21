# GPU computation experiments — 2026-10-21

[observed] A C++/Metal demonstrator ran on the local M5 and Studio B's M5
Ultra. Across two final runs per machine, all **6,480 measured pipeline
executions** matched the reference output. The numerical and resource tests
also exposed a concrete limit: safe Metal math returned zero where the CPU
retained a subnormal result. These are experiments supporting
[LLP 0001.013](../../llp/0001.013-gpu-parallel-computation.rfc.md), not a Laser
compiler implementation or a production application benchmark.

[inferred] The useful direction is explicit placement and completion, a strong
CPU alternative, and separate arithmetic contracts. This experiment supports
neither universal GPU offload nor treating strict CPU arithmetic as automatically
portable to a GPU.

## What ran

[observed] The [plan](PLAN.md) fixed the workload and correctness criteria
before timings. A generated RGBA8 image is downsampled by a 2x2 box average,
color transformed with integer coefficients, and alpha composited over a
constant background. Output widths/heights range from 16x16 to 1920x1080;
input dimensions are twice each output dimension. This is a synthetic media
pipeline, not an extracted Exact2 or FFmpeg workload.

| Machine | CPU / GPU | Memory | Recorded conditions |
|---|---|---|---|
| Local MacBook Air | M5, 10 CPU / 10 GPU cores | 32 GiB unified | Thermal state 1 (fair); load around 6 at the first final run |
| Studio B | M5 Ultra, 36 CPU / 80 GPU cores | 256 GiB unified | Thermal state 0 (nominal); load around 8 at the first final run |

[observed] Both used macOS 27, SDK 27, and Apple Clang 21. Studio A was offline
when inspected. The checked Hetzner host reported an ASPEED display adapter and
no `nvidia-smi`, so GPU execution used the two Macs. No machines were provisioned
and no packages or system services were installed.

[observed] The final protocol measured nine strategies, six sizes, 30 samples
per strategy/size, and five preceding warmups, with deterministic shuffled
strategy order in each round. The CPU competitors were compiler-vectorized
fused loops on one, four, and all reported CPU cores. Both
[local](raw/local-final/cpu-build.log) and
[Studio](raw/studio-b-final/cpu-build.log) compiler diagnostics confirm
four-lane vectorization of the hot pixel loop. The all-core control was added
after the initial exploratory run to avoid understating CPU performance.
That run and its [matching source](raw/local-1/source/main.mm) remain retained.

[observed] Eight independent Python fixtures checked all nine strategies
(72 comparisons per final run). Larger outputs were compared in full to a
separate C++ reference outside each timed interval. All arms use the same
prepared input and exact integer result contract. Allocation and fixture
generation are excluded from warm timing; host encoding, submission, declared
copies, and completion waiting are included. CPU output consumption and GPU
host-output arms end at completed CPU-addressable output. Device-resident arms
have a different boundary and are reported separately.

[observed] Evidence includes commands, child PIDs, source/fixture SHA-256
hashes, executable hashes, compiler versions, raw observations, and return
codes. The summarizer checks identical core sources/fixtures across machines,
raw hashes, every sample index, and successful completion; it retains all
samples. It reports nearest-rank p95 and per-run medians without pooling away
between-run variation.

## A. Whole-pipeline performance

[observed] The table gives the range of the two runs' median times in
microseconds. CPU is the fastest of the three measured CPU controls at each
size. GPU is the fused shared-buffer strategy, with host-visible completed
output. This shared-memory path is essential on these machines; comparing
only an unnecessarily copying GPU implementation would distort the result.
Full per-arm median/p95 data are in [summary.csv](summary.csv).

| Output size | M5 CPU, µs | M5 GPU, µs | M5 Ultra CPU, µs | M5 Ultra GPU, µs |
|---|---:|---:|---:|---:|
| 64x64 | 5.46–6.04 | 251.13–254.08 | 5.96–5.96 | 156.29–156.40 |
| 320x180 | 53.96–61.79 | 271.69–288.21 | 33.40–33.83 | 142.88–150.67 |
| 640x360 | 141.25–151.19 | 274.46–278.40 | 85.50–85.92 | 146.73–147.06 |
| 960x540 | 222.37–244.06 | 307.85–355.10 | 170.21–171.88 | 157.02–164.35 |
| 1920x1080 | 785.56–852.85 | 758.15–853.21 | 282.90–285.40 | 187.06–187.69 |

[inferred] Small work belongs on the CPU for this latency-oriented workload.
At 1920x1080 output, the M5 is effectively tied; its measured CPU/GPU ratios
were 1.04 and 1.00, with broad tails. Studio B's GPU was consistently about
1.5 times faster in median latency. Its smaller 960x540 advantage was only
1.05–1.08 times. These observations do not establish universal dispatch
thresholds, and an 80-core GPU does not imply an 80-fold application speedup.

[observed] At 1920x1080, explicit private-buffer upload/readback made the fused
M5 GPU take 1.66–1.81 ms, slower than the best CPU. The matching Studio path
took 0.245–0.246 ms, versus 0.187–0.188 ms through shared buffers. These blits
copy within unified memory; they are not measurements of discrete-GPU PCIe
transfer bandwidth.

### Residency and fusion, measured separately

[observed] The following are first-final-run medians at 1920x1080 output.
The repeat confirmed the same ordering. Private host-output routes include
the initial upload and final readback. Retaining intermediates changes three
submissions to one and reduces explicit copying from 74,649,600 to 41,472,000
bytes per operation. Shared buffers use no explicit blits, but the processors
still read and write memory.

| Strategy | M5 wall time, µs | M5 Ultra wall time, µs | Boundary |
|---|---:|---:|---|
| Readback/re-upload between all three stages | 3,124.52 | 572.83 | Host input → host output |
| Three stages, intermediates retained privately | 1,949.29 | 265.06 | Host input → host output |
| Fused, private input/output with copies | 1,661.21 | 246.33 | Host input → host output |
| Fused shared buffers | 758.15 | 187.06 | Host input → host output |
| Three stages, already-resident private buffers | 1,042.50 | 196.56 | Device input → device completion |
| Fused, already-resident private buffers | 795.96 | 171.77 | Device input → device completion |

[inferred] Retaining intermediates reduced median end-to-end time by a factor
of 1.60–1.61 on the M5 and 2.16–2.22 on Studio B relative to the repeated
readback control. That comparison combines fewer bytes and fewer host waits;
it does not isolate either cause alone.

[observed] In the resident comparison, Studio's command-buffer GPU durations
fell from about 49–51 µs for three stages to 25–27 µs fused. Host-observed
latency improved only from about 196 µs to 172–173 µs. On the M5, resident
fusion reduced GPU duration from 754–825 µs to 522–527 µs. The GPU durations
come from Metal command-buffer timestamps, not per-kernel profiler counters.

[inferred] Preserve pipeline structure and allow fusion, but measure the
consumer's complete critical path. On Studio B much of this short operation's
latency lies outside GPU execution. A bounded queue processing multiple frames
without a host wait after each frame is a useful next experiment; this suite
does not measure that throughput or presentation latency.

[observed] Tail latency prevents stronger claims. At the largest size,
Studio's shared GPU p95 was 0.299–0.315 ms and the best CPU's was
0.307–0.313 ms; the median advantage was not a similarly large p95 advantage.
The private-copy route had p95 near 0.89–0.93 ms. M5 tails were broader still.
Each complete final process ran for roughly one to two seconds on a shared
machine. These runs establish repeatable short-run behavior, not sustained
thermal performance, isolated scheduling, or a product deadline guarantee.

## B. Numerical and failure behavior

[observed] Each final run compared 18 finite sum fixtures through both ordered
and fixed-tree routes: **36 CPU/GPU agreements**, including empty input and
counts 255, 256, 257, and 1003. Five fixtures distinguished the ordered fold
from the specified tree. For `[1e20, 1, -1e20, 1]` in float32, both CPU and GPU
returned **1 for the ordered fold and 2 for this tree**. Agreement within a
declared tree does not permit silently replacing an ordered fold.

[observed] The exceptional-value probe returned CPU bits `0x00000002` and GPU
bits `0x00000000` for the sum of two minimum positive float32 subnormals, on
both machines and both final runs. Metal used `MTLMathModeSafe` and precise
floating-point functions; CPU reassociation and contraction were disabled.
The NaN, infinity, and signed-zero probes matched their CPU cases. These four
probes are observations, not a complete numerical conformance suite.

[inferred] A Laser target cannot claim the proposed strict arithmetic contract
from those compiler options alone. It needs operation-specific supported
semantics, emulation where justified, explicit numerical variation, or rejection.
This result strengthens the RFC's existing arithmetic warning rather than
relaxing the language's default silently.

[observed] Each run also passed **28 guarded indexed-read/add cases**: invalid
indices, unsigned overflow, multiple failures, empty input, and tail lengths.
An atomic minimum selected the lowest failing logical element. The host
wrapper withheld all output whenever that record indicated failure. A kernel
with the overflow check removed exposed a wrapped result and was detected;
a wrong color coefficient also failed the independent image comparison.

[inferred] This supports experimenting with explicit private-output failure
boundaries. It does not measure their full performance cost, implement Laser
traps, establish arbitrary race freedom, or show that in-place partial writes
can be undone. Tests cover the submitted kernels and wrapper only.

## C. Lifetime across logical close

[observed] A real Metal submission waited on a shared event while the wrapper
closed its application handle. Further handle use was refused, the operation
lease remained, and releasing the event allowed the expected output to
complete. The wrapper then released its operation lease and rejected a stale
generation after reuse. An intentionally premature-release model violated the
pending-work invariant and was detected without submitting freed memory.

[observed] Metal command buffers also reported retained resource references.
This is part of the trusted host API used by the test. The test observes
release of the wrapper's strong lease, not physical GPU memory recycling;
it does not implement a Laser lifetime checker or exercise device loss.

<a id="consequences-for-fire"></a>

## Consequences for Laser

[inferred] Keep the following candidates in the design, subject to actual
compiler and product experiments:

1. First-class placement/access/completion contracts, with shared memory a
   supported route rather than an assumption that every GPU call copies.
2. CPU strategies and explicit dispatch policies; inspect actual selected
   paths and include multicore CPU controls in performance evidence.
3. A structured representation that can retain intermediates and fuse stages.
4. Separate ordered, fixed-tree, and explicitly approximate numerical APIs;
   capabilities must describe arithmetic support, not only scalar type names.
5. Private outputs and completion-owned buffers as a tractable initial safe
   boundary, while leaving in-place failure and device loss unresolved.

[inferred] The next useful step is one actual consumer pipeline with its
existing buffers and asynchronous presentation or readback boundary. Preserve
its numerical and lifecycle contract and compare against its incumbent. A
discrete-GPU run would separately test the transfer assumptions. Eligibility
checking, nested parallelism, foreign-kernel trust, and GPU compilation costs
inside Laser cannot be established until the relevant implementation exists.

### Consumer follow-up

[observed] The [Exact SVG filter follow-up](consumer/REPORT.md) now exercises
an actual production encoder with bounded asynchronous queues, CPU controls,
arrival-rate and contention cases, and downstream-reader retirement. Its
248 conditions extend the evidence beyond this initial synthetic pipeline;
the complete application producer and presentation boundary remain unmeasured.
The follow-up records its own sources, protocol, raw results and limitations.

## Reproduce and inspect

From this experiment directory on a Mac with the Metal SDK:

```sh
python3 run.py --run-id reproduction --rounds 30
python3 summarize.py local-final local-repeat studio-b-final studio-b-repeat
```

The run id must be new; existing evidence is never overwritten. To summarize
the new run by itself, use `python3 summarize.py reproduction`. Reproduction
builds into ignored `build/`. The complete executable, kernels, and fixtures
are small and require no downloaded dependencies. Studio B's retained lane is
`/Users/ccheever/projects/fire-experiments/lanes/0001.013-gpu-20261021`.

- [Local first final metadata](raw/local-final/metadata.json) and [observations](raw/local-final/observations.jsonl)
- [Local repeat metadata](raw/local-repeat/metadata.json) and [observations](raw/local-repeat/observations.jsonl)
- [Studio B first final metadata](raw/studio-b-final/metadata.json) and [observations](raw/studio-b-final/observations.jsonl)
- [Studio B repeat metadata](raw/studio-b-repeat/metadata.json) and [observations](raw/studio-b-repeat/observations.jsonl)
- [Complete summary](summary.json), [CSV](summary.csv), and [independent fixtures](fixtures.json)
- [Initial exploratory run](raw/local-1/metadata.json) and [preflight](raw/preflight-1/metadata.json)

The original preflight and exploratory run share the source retained under
`raw/local-1/source/`. Final measured core sources remain at this directory's
root and match the recorded hashes. The summary script was added after the
initial final run and is not part of the timed executable.

[observed] API interpretation used Apple's documentation for
[storage modes](https://developer.apple.com/documentation/metal/choosing-a-resource-storage-mode-for-apple-gpus),
[compile options](https://developer.apple.com/documentation/metal/mtlcompileoptions),
and [GPU timing](https://developer.apple.com/documentation/metal/mtlcommandbuffer/gpustarttime).
Performance and correctness statements above are supported by the linked
local evidence, not extrapolated from the documentation.
