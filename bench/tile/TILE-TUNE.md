# TC4 checked on-device schedule search

All timings are **unofficial (Studio B, shared)**, measured 2026-10-28.
This implements [LLP 0010 §5.7.4–6](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#574-if-the-tile-compiler-is-built)
and retains the distribution/epoch evidence requested by [DECODE item 7](DECODE.md#lowering-features-needed-by-the-tile-emitter).

## Tool and reproduction

[observed] `laser tile tune` replaces the `tune_gemm` and `gemv_sweep` examples.
The shared Rust entry is [`tune::search`](../../crates/laser-tile/src/tune.rs).
It searches every combination declared by the caller, including IR parameters,
`MATMUL`, `THREADS`, `GEMV_ROWS`, `GEMV_UNROLL`, and attention `SPLITS`.
There is no heuristic pruning, learned model, or guessed schedule dimension.

```sh
cargo build -p laser-cli --release --offline
target/release/laser tile tune crates/laser-tile/examples/gemm.tile \
  --param M=512 --param N=2048 --param K=2048 --param BK=32 \
  --param THREADS=128 --search MATMUL=mpp,simdgroup,scalar \
  --search BM=16,32,64 --search BN=16,32,64 \
  --epochs 3 --runs 25 --instability 0.15 --out target/q-o-schedule.json
target/release/laser tile run --schedule target/q-o-schedule.json

# Eight requested shape searches; choose a fresh destination.
python3 bench/tile/tune_shapes.py --output target/tune-reproduction
# Attention is an additional 24-candidate search, including both dispatches.
python3 bench/tile/tune_shapes.py --family attention --output target/tune-reproduction
python3 bench/tile/tune_shapes.py --audit --output target/tune-reproduction
```

[observed] Every candidate is lowered and TC3-checked before a device call.
Rejected candidates retain the original diagnostic and receive no timing.
Admitted candidates run once and compare all outputs against the reference
under the existing automatic envelope. Disagreement rejects before timing.
After each timed candidate/epoch, all outputs are checked again; any later
failure retains its samples but excludes that candidate. Scalar and integer
paths remain exact; this lane adds no lowering or numerical tolerance.

[observed] The defaults are three epochs and 25 samples per epoch. Each epoch
visits the full surviving candidate set in a different recorded order. Every
candidate/epoch uses a fresh process, its own five-dispatch/250 ms minimum
warmup, resident buffers, and one full plan per timestamped command buffer.
The rank is the pooled median of 75 device intervals. A candidate is unstable
when `max(epoch medians)/min(epoch medians)-1 > 0.15`, and cannot win.
The threshold is declared in the invocation, journal and schedule before
selection; it was not adjusted to admit faster candidates.

[observed] Each epoch alone acquires the shared `mkdir` GPU timing lock,
retrying every 15 seconds and releasing with `rmdir`. All 27 measured epochs
in the nine searches held it for **under 12.35 seconds**. Load and possible
GPU process snapshots bracket every epoch and measured candidate; observed
one-minute loads ranged **3.972–10.808**. Child execution has a 120-second
limit and each epoch a 540-second budget. Other lanes' correctness work and
system GPU work are not excluded by this lock or proved absent by snapshots.

[observed] The new driver compiles the exact TC3-checked MSL with MSL 4.0,
safe math and precise functions. Timing is `GPUStartTime` to `GPUEndTime`;
compilation, allocation, CPU references, validation and file I/O are excluded.
There is no staged-SIMD conditioning pass. The machine/toolchain pins and
exact executable, driver-source, tile-source and emitted-MSL hashes are in
each journal. Inputs are `synthetic_buffers` with exact hashes: fp16 GEMM,
q4b32 weights with fp32 activations, and fp32 Q/fp16 KV attention at L=1024.
GEMV's fixture differs from the old native/MLX benchmark fixture; this is a
schedule search, not a fresh comparison with those baselines.

## Four prefill GEMMs

[observed] All four searches declare `M=512`, `BK=32`, `THREADS=128`,
`BM,BN ∈ {16,32,64}`, and `MATMUL ∈ {mpp,simdgroup,scalar}`: 27 candidates
per shape. All winners use MPP. The selected device medians and p10–p90
pool 75 samples each, **unofficial (Studio B, shared)**.

| Projection M×N×K | Winner BM×BN | Median µs (p10–p90) | Three epoch medians µs | Same as TILE-GEMM? |
|---|---:|---:|---|---|
| q/o 512×2048×2048 | 64×32 | 108.875 (108.417–109.625) | 108.750, 108.875, 108.917 | Yes |
| k/v 512×512×2048 | 16×64 | 58.250 (58.083–58.625) | 58.250, 58.500, 58.250 | Yes |
| gate/up 512×8192×2048 | 64×32 | 456.250 (444.500–469.083) | 454.542, 456.250, 457.375 | No: prior 64×64 is unstable |
| down 512×2048×8192 | 64×64 | 425.917 (425.667–426.167) | 425.875, 426.000, 425.917 | Yes |

[observed] Gate/up's prior 64×64 choice had a lower pooled median, **421.000 µs**,
but epoch medians **428.583, 180.000, 427.792 µs**. Its 138.1% spread exceeds
the declared 15% limit. The selected 64×32 is the fastest stable candidate.
The 16×16 candidate also looks attractive at a pooled **390.167 µs**, but its
epochs are **938.458, 387.458, 388.250 µs**, so it is excluded too. These are
exactly the kind of multi-regime observations that a single warmed epoch or
pooled median alone can hide. [inferred] This explains the selection change;
it does not identify the driver/hardware cause of either regime.

[observed] For q/o, k/v and gate/up, 14 candidates were admitted, six exceeded
the staging resource limit (`E_RESOURCE`), and seven exceeded TC3's exact
reasoning budget (`E_CHECK_LIMIT`). Down admitted nine MPP candidates; six
resource and twelve checker-limit rejections account for the rest. These
**57 rejections were never timed**. The historical search predated this full
checked selection path; no checker limit was increased to reproduce its pool.
The admitted unstable counts were respectively 5, 2, 3 and 1.

## Four decode GEMVs

[observed] The source is
[`q4_matvec_search.tile`](../../crates/laser-tile/examples/q4_matvec_search.tile).
It explicitly expresses `BM=ceildiv(THREADS,32)*GEMV_ROWS`. Each shape searches
threads 64/128/256 × rows 1/2/4 × unroll 1/2/4, with BB=8: the same 27 mapping
combinations per shape as the old sweep. All 108 candidates pass TC3 and
initial agreement. Every winner uses unroll 2. These are device µs,
**unofficial (Studio B, shared)**.

| Projection K→M | Winner threads / rows / BM | Median µs (p10–p90) | Three epoch medians µs | Same as TILE-GEMV? |
|---|---|---:|---|---|
| q/o 2048→2048 | 64 / 1 / 2 | 13.375 (13.292–13.500) | 13.375, 13.417, 13.375 | No: prior 128 / 1 / 4 |
| k/v 2048→512 | 256 / 1 / 8 | 11.792 (11.625–12.000) | 11.792, 11.875, 11.750 | No: prior 64 / 1 / 2 |
| gate/up 2048→8192 | 128 / 4 / 16 | 27.625 (27.375–27.833) | 27.667, 27.583, 27.583 | No: prior 64 / 2 / 4 is unstable |
| down 8192→2048 | 64 / 1 / 2 | 27.083 (26.583–27.833) | 26.875, 27.208, 27.125 | Yes |

[observed] For q/o the prior 128-thread choice is stable at **13.458 µs** in
these same epochs; 64 threads wins by **0.62%**. For k/v the prior 64-thread
choice is stable at **11.917 µs**; 256 threads wins by **1.05%**. [inferred]
These small differences explain the deterministic minimum-median selections,
not a statistically established or universal throughput advantage. The changed
fixture, compiler setting and conditioning prevent attributing differences
from the historical sweep to thread count alone.

[observed] Gate/up's prior 64-thread/two-row choice has epoch medians
**24.000, 10.542, 10.625 µs**, and is excluded. **26 of its 27 candidates are
unstable** under the declared rule; 128 threads/four rows is the only stable
candidate. The search therefore intentionally chooses a slower stable plan
instead of a fast, state-dependent observation. [inferred] This is particularly
weak evidence of a lasting optimum; it warrants another search under the
consumer's actual layer conditioning. It does not renew the old native +10%
bar claim. Q/o had zero unstable candidates, k/v two, and down one.

## Attention and evidence audit

[observed] The additional context-1024 search declares splits 1/4/8/16/32/64
× threads 32/64/128/256. All 24 candidates pass both TC3 stage checks, the
cross-dispatch dependency check and full-output agreement. Both dispatches
are timed together. The winner is **four splits, 256 threads**, median
**22.250 µs** (p10–p90 **21.958–22.417**), epoch medians **22.250, 22.167,
22.250 µs**, all **unofficial (Studio B, shared)**. The eight-split/256-thread
configuration in TILE-ATTN remains stable at **22.750 µs** in this search;
four splits has the lower median by 2.20%. TILE-ATTN's comparison did not claim
that eight splits was an exhaustive-search optimum. Fifteen candidates in
this expanded search are unstable and excluded.

[observed] The eight requested searches retain **216 declared candidates,
159 admitted candidates and 11,925 samples**. Including attention gives
**240 declared, 183 admitted, 57 rejected before timing, 55 unstable, and
13,725 samples**. Initial validation compares **86,902,272 output coordinates**;
those outputs are checked again after each of three timed epochs. All nine
winner replays agree. The independent Python `--audit` recomputes medians,
instability flags and winners, checks complete declared/admitted counts,
verifies epoch reordering and lock durations, ensures admission rejections
have no samples, and verifies source and journal SHA-256 digests.

- [Summary, including each prior choice's new samples](results/tc-tune/shapes/summary.json)
- [Exact commands](results/tc-tune/shapes/commands.jsonl) and [audit result](results/tc-tune/audit.log)
- [GEMM q/o](results/tc-tune/shapes/gemm-q-o.jsonl), [k/v](results/tc-tune/shapes/gemm-k-v.jsonl), [gate/up](results/tc-tune/shapes/gemm-gate-up.jsonl), [down](results/tc-tune/shapes/gemm-down.jsonl)
- [GEMV q/o](results/tc-tune/shapes/gemv-q-o.jsonl), [k/v](results/tc-tune/shapes/gemv-k-v.jsonl), [gate/up](results/tc-tune/shapes/gemv-gate-up.jsonl), [down](results/tc-tune/shapes/gemv-down.jsonl)
- [Attention journal](results/tc-tune/shapes/attention-1024.jsonl); each journal has a neighboring winner `.json` and replay log.

[observed] The versioned schedule embeds its tile source and every chosen
parameter. Replay re-lowers and rechecks, verifies emitted-code, dispatch,
input/reference, envelope and driver-source identities, then runs once and
checks output agreement. It needs no original source path. The
[`schedule contract`](../../crates/laser-tile/SEMANTICS.md#tc4-schedule-search-and-replay)
and `tune::load_checked` are the handoff to tc-layer. This lane measures
standalone kernels; whole-layer schedule interactions and tokens/second remain
outside these measurements. The paired native/MLX/MPS benchmark harnesses remain
for baseline comparison, not as alternate compiler schedule selectors.
