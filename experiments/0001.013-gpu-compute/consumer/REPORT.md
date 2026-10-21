# Exact SVG filter pipeline: asynchronous GPU experiment

[observed] Two in-flight frames were a useful starting point for this consumer
slice. Additional queued work often increased latency and storage after
throughput had largely saturated. This is evidence from Exact's existing
production filter code, not a Laser compiler or a new GPU implementation.

[observed] Four completed runs on the local M5 and Studio B's M5 Ultra cover
**248 conditions, 2,828,350 completed frames, and 70,092 superseded updates**.
Every recorded frame's accounting and timestamp order validates. The two final
preflights passed **960 byte-for-byte queued-versus-serial GPU comparisons**,
plus actual-device cancellation, close, and downstream-reader tests. Timing
runs check their final surface again; they do **not** read back every frame.

## What was actually exercised

[observed] The source is Exact commit
[`814f12e7250af76f86d828c44b5c208cdd4ba292`](https://github.com/ccheever/exact2/tree/814f12e7250af76f86d828c44b5c208cdd4ba292).
The unmodified [`SvgFilterMetal`](https://github.com/ccheever/exact2/blob/814f12e7250af76f86d828c44b5c208cdd4ba292/host/apple/Sources/ExactKit/SvgFilterMetal.swift)
encoder and its Metal shader run the existing test's four-stage chain: blur,
drop shadow, saturation, and a hue matrix. The production
[`SvgFilterLive`](https://github.com/ccheever/exact2/blob/814f12e7250af76f86d828c44b5c208cdd4ba292/host/apple/Sources/ExactKit/SvgFilterLive.swift)
already permits two GPU pictures in flight and keeps the latest pending input.
The experiment varies that policy in a separate harness; Exact was not edited.

[observed] Controls include the unmodified Rust rasterizer compiled at `-O`,
with one, four, or eight independent frames in flight; the production Core
Image GPU graph; and that graph rendered by a Core Image context configured
with [`useSoftwareRenderer: true`](https://developer.apple.com/documentation/coreimage/cicontextoption/usesoftwarerenderer).
The software renderer was the strongest tested CPU control at 1600×1200.
Rust inter-frame concurrency is capped at eight, including on the 36-core
Studio; these controls do not establish the best possible multicore algorithm.

[observed] There are two different observation boundaries:

| Boundary | Included in warm timing | Excluded |
|---|---|---|
| Prepared CPU RGBA → completed BGRA IOSurface | CPU copy/filter/output conversion, or GPU source upload/encode/submit/completion | Scene drawing, reusable pool allocation, initial pipeline setup, display |
| Resident texture → completed IOSurface | Production Metal filtering, submission and completion | Initial texture population, live CARenderer producer, CPU readback, display |

[observed] The live consumer uses the second kind of boundary, but this harness
feeds four preloaded image fixtures rather than its complete scene renderer.
The same four inputs repeat, with different positions/colors, at 240×180,
800×600, and 1600×1200. This is an extracted consumer pipeline, not a complete
application frame, arbitrary image distribution, or display-latency benchmark.
No resident-path number below is presented as a CPU-to-GPU speedup.

[observed] Each final run shuffles the same 62 conditions. Short conditions
run for three seconds plus drain. Extended conditions request twenty seconds
or stop at 100,000 accepted frames: M5 ran twenty seconds; Studio B reached the
cap in 10.21–10.48 seconds. Those are the actual extended durations, not twenty
seconds of Studio measurements. Hardware and toolchains are recorded in each
run's metadata. M5 reported thermal state `fair`; Studio B reported `nominal`.
Both machines were shared, and these durations do not establish thermal equilibrium.

## Queue depth and useful throughput

[observed] The following are ranges across the two three-second runs at
1600×1200, with a producer that blocks when the queue is full. Latency starts
at admission and ends in the completion callback. Quantiles are nearest-rank
sample quantiles; ranges are repeat ranges, not confidence intervals.

| Machine / resident depth | Completed frames/s | Admission → ready p95, ms |
|---|---:|---:|
| M5 / 1 | 524–619 | 2.61–2.81 |
| M5 / 2 | 746–912 | 3.04–4.49 |
| M5 / 4 | 885–902 | 5.99–6.10 |
| M5 / 8 | 879–902 | 10.91–12.79 |
| M5 Ultra / 1 | 3,425–3,492 | 0.297–0.299 |
| M5 Ultra / 2 | 9,475–9,550 | 0.212–0.213 |
| M5 Ultra / 4 | 9,738–9,757 | 0.412–0.413 |
| M5 Ultra / 8 | 9,713–9,714 | 0.827–0.832 |

[observed] On Studio B, depth two was within 3% of depth eight's throughput,
with about one quarter of its p95 latency. The M5's shorter runs varied more.
In its twenty-second runs, depth two delivered 834–858 frames/s versus
845–884 at depth four, while p95 increased from 3.03–3.13 ms to 5.90–6.12 ms.
These measurements support testing a small queue; they do not prove that two
is optimal for every workload or even every arrival pattern of this one.

[observed] Matched **CPU-input** results at 1600×1200:

| Strategy | M5 frames/s | M5 Ultra frames/s |
|---|---:|---:|
| Rust CPU, one frame | 7.7–8.0 | 13.0–13.1 |
| Rust CPU, four frames | 18.7–20.6 | 48.1–48.7 |
| Rust CPU, eight frames | 20.1–23.1 | 83.3–84.7 |
| Core Image software, one frame | 98–101 | 169–170 |
| Core Image GPU, two frames | 358–377 | 742–752 |
| Production Metal, two frames | 635–695 | 2,639–2,647 |
| Production Metal, eight frames | 602–654 | 2,291–2,325 |

[inferred] At this boundary, the depth-two Metal route delivered about
6.5–6.9 times the software Core Image throughput on the M5 and 15.5–15.7 times
on Studio B. This is the existing product implementation's advantage over
the tested CPU control under its rendering relation. It is not a projected
Laser speedup. Omitting the optimized software control would exaggerate it.
Deeper queues did not monotonically improve host-input throughput.

## Arrival rate, overload, and rendering contention

[observed] The open-loop harness offers inputs at fixed scheduled times,
admits at most the configured depth, and retains only one latest pending
update. Replaced pending updates count as superseded, not completed. Every
condition checks `offered = completed + superseded` after drain. This policy
is appropriate to this visual-update experiment, not lossless arbitrary jobs.

[observed] At 120 offered updates/s, depth-two resident runs completed all
360 offered updates in each three-second condition on both machines, with
and without the separate rendering queue. M5 arrival-to-ready p95 ranged
3.49–4.24 ms; two of its four conditions each had one frame above 8.33 ms.
The measured slice therefore does not establish a whole-frame deadline.

[observed] Under 2,000 offered updates/s and rendering contention, each run
offered 6,000 updates:

| Machine / resident depth | Completed frames/s, including drain | Arrival → ready p95, ms | Superseded updates |
|---|---:|---:|---:|
| M5 / 1 | 339–367 | 4.06–4.56 | 4,898–4,983 |
| M5 / 2 | 433–440 | 6.52–7.58 | 4,677–4,699 |
| M5 / 4 | 393–433 | 13.58–15.49 | 4,697–4,817 |
| M5 Ultra / 1 | 1,976–1,978 | 0.810–0.812 | 66–71 |
| M5 Ultra / 2 | 1,997–1,999 | 0.530–0.538 | 3–9 |
| M5 Ultra / 4 | 1,996–1,998 | 0.526–0.550 | 6–11 |

[observed] Contention is a synthetic offscreen render workload on a separate
queue: sixteen fullscreen blended draws, each with fragment work, into one
1024×1024 texture, with at most one such command buffer outstanding. Its
completion counts and GPU durations are retained. It is not a game trace.

[observed] Cadence matters: Studio's depth-two resident p95 was about 0.212 ms
under continuous demand, but 1.48–1.52 ms at 120 Hz without contention and
0.524–0.534 ms with the rendering load. Clocks/power states were not measured,
so the experiment cannot attribute that reversal to a particular mechanism
or claim that adding load generally improves latency. An always-busy timing
cannot stand in for intermittent interactive use.

## Memory and retirement

[observed] The harness reserves a fixed slot pool and refuses slot reuse
until its owner releases it. Resident depth two versus eight at 1600×1200
increased tracked slot/input payload from 102.5 MiB to 234.4 MiB. Process
high-water RSS in the short runs rose from about 162 MiB to 207 MiB on both
machines. Rust eight-frame controls reached about 1.5–2.1 GiB RSS.

[observed] These are different memory measures. Tracked payload includes
the harness's CPU scratch, upload textures, IOSurface row storage, prepared
input bytes, and resident textures, including some unused per-arm slot fields.
It excludes framework image storage and filter scratch. RSS includes setup,
oracles, and timing records and is not total GPU allocation. The raw results
also record Metal's allocated bytes. Neither tracked payload nor RSS is a
proof of a complete backing-memory bound or a prediction of Exact's pool size.

[observed] On each machine, real Metal work was held behind a shared event.
Cancellation invalidated the publication generation while four operation
leases remained live; all four late results were suppressed after drain. A
fresh generation could run afterward. Closing that owner refused new work
and suppressed its final pending result without releasing its lease early.

[observed] A second queue then read an IOSurface after its producing command
buffer had completed. Holding that reader behind another real event kept the
surface unavailable for reuse. After signaling, the readback matched the
original bytes exactly. **Producer completion is not retirement of every
consumer of its output.** Shared memory and a completed filter do not remove
a downstream reader's ownership obligation.

[observed] Wrong frame identity and wrong coefficients were detected by exact
output comparisons. The premature-release check is a predicate/model control;
the harness never frees memory still used by a GPU. Metal's own resource
retention remains part of the trusted adapter. No Laser checker, physical
allocation-reuse proof, device-loss recovery, or actual Core Animation display
retirement was tested.

## Numerical eligibility

[observed] Each final preflight compared twenty shape/input cases per route
against the existing Core Image oracle, using the incumbent test's mean
absolute channel difference below 1.5/255. Metal and the resident Metal route
passed all twenty on both machines; their largest mean difference was 1.3914.
Both Core Image routes matched the oracle bytes in those cases. Queued Metal
also matched serial Metal exactly across 480 comparisons per machine.

[observed] The Rust path passed sixteen of twenty cases. All four 17×13
cases failed the declared relation, reaching mean difference 3.8009/255;
all three timed sizes passed. The Rust and GPU implementations use different
blur strategies and intermediate representations. The measured difference
does not diagnose a product defect, because this experiment has not established
the application's contract for these tiny shapes. It does refute assuming
that this CPU route is automatically a conforming fallback under the chosen
relation for every supported size. No tolerance was widened to hide it.

[inferred] Preserve a distinction between strict Laser numerical semantics and
a library's explicit rendering relation. Test small regions and boundaries as
well as representative large images before claiming fallback equivalence.

<a id="consequences-for-fire"></a>

## Consequences for Laser

[inferred] Carry these implications into the existing drafts:

1. Queue capacity and admission policy belong in an inspectable execution
   plan. Lossless backpressure, refusal, and latest-update coalescing have
   different observable meanings; a faster result cannot silently choose one.
2. Track publication, producer completion, and the last consumer's retirement
   separately. Cancelling delivery does not free submitted storage.
3. Record offered/completed/superseded work, arrival-to-ready tails, cadence,
   contention and backing-memory evidence alongside throughput. A deeper queue
   can make throughput look good while making results older.
4. Begin a future Laser consumer adapter over existing GPU libraries and native
   encoders. This experiment found an already-useful implementation; it does
   not justify rebuilding Metal or MPS before Laser can express the boundary.

[inferred] The next implementation experiment should test that adapter's
typed buffer/lease, completion, cancellation and admission contracts. A full
application presentation experiment is still needed before changing Exact's
queue policy or promising a frame deadline. A new kernel backend remains a
separate, workload-led decision.

## Reproduce and audit

[observed] [PLAN.md](PLAN.md) predates final timings. [prepare.py](prepare.py)
exports twelve files from the pinned Exact commit, verifies hashes, and compiles
the original Swift/Metal and Rust sources. Studio used the same locally built
ARM64 Rust library (`apple-m1` target), with its hash and build command retained;
it required no Rust installation. Swift and Metal were built on each machine.

```sh
cd experiments/0001.013-gpu-compute/consumer
python3 prepare.py --exact /Users/ccheever/projects/exact2
python3 run.py --run-id reproduction-preflight --mode preflight
python3 run.py --run-id reproduction-final-1 --seed 13021
python3 run.py --run-id reproduction-final-2 --seed 23021
```

[observed] [summary.csv](summary.csv) and [summary.json](summary.json) contain
all condition metrics. [summarize.py](summarize.py) validates the four retained
final runs' hashes, source equality, completions, frame identities, timestamp
order, bounds and offered-work accounting before generating them. It reads
the named evidence directories below; new reproduction IDs can be substituted
in its `RUNS` list when comparing a fresh run.

- [M5 run 1](raw/local-final-1/metadata.json), [run 2](raw/local-final-2/metadata.json).
- [Studio B run 1](raw/studio-final-1/metadata.json), [run 2](raw/studio-final-2/metadata.json).
- [M5 final preflight](raw/local-preflight-2/metadata.json), [Studio preflight](raw/studio-preflight/metadata.json).
- [Initial preflight](raw/local-preflight-1/metadata.json) retains its original
  source snapshot; it lacked the later downstream-reader test. The local and
  Studio pilots are exploratory and excluded from final metrics.

[observed] Every metadata record links compressed per-frame evidence, stderr,
commands/PIDs, source and artifact hashes, OS/compiler versions, and load.
The retained Studio lane is
`/Users/ccheever/projects/fire-experiments/lanes/0001.013-gpu-20261021/consumer`.
Build outputs and exported consumer source remain ignored; no benchmark or
GPU requirement was added to repository CI.
