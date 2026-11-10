# Strict gateway C prototype

[observed] Read [PROTO-C.md](PROTO-C.md) for status, [DESIGN.md](DESIGN.md) for the
algorithm and model-form mapping, and [../CONTRACT-GATEWAY.md](../CONTRACT-GATEWAY.md)
for the boundary. This is an experimental C ceiling, without a correctness proof.

[observed] Commands below are local/offline. Build/scratch output goes only to
`~/projects/laser-lanes/_src/a1/`; frozen corpus and zlib-ng images are read from
`_src/a0b/`. Nothing is installed. One process is timed at a time. Python 3,
Apple clang 21, the cached Lean 4.34.1 and macOS `sample` are used.

```sh
export PYTHONDONTWRITEBYTECODE=1
python3 showcase/inflate/proto/bench.py build
python3 showcase/inflate/proto/differential.py
python3 showcase/inflate/proto/history_matrix.py
python3 showcase/inflate/proto/guard.py
python3 showcase/inflate/proto/audit.py
python3 showcase/inflate/proto/bench.py run parity-1
python3 showcase/inflate/proto/bench.py run parity-2
python3 showcase/inflate/proto/bench.py analyze parity-1 parity-2
```

[observed] The timing commands refuse existing session directories; choose new
names to replay. They hardcode parity, seven shuffled rounds, the incumbent
64–2048 connection replays targeting 64 MiB, per-call CLOCK_UPTIME_RAW, one warmup
replay, and post-timer full output comparisons. Each session retains its build
receipt and uptime before every invocation. History maintenance, header parsing
and strict checks are timed. Allocation, initialization/reset, comparisons and
history export are outside the timer, as in the incumbent protocol. The benchmark
passes known output size+1 capacity; differential/guard tests also use exact cap.

[observed] `differential.py` compares every frozen output and logical history to
both stock streaming APIs and an independent bit-by-bit grammar. It also tests
synthetic trees, overlap/capacity matrices, generated compression strategies,
random bytes, truncations and bit flips, with canaries/alignments/unused fills,
poison retries and admission-before-dereference probes. `history_matrix.py` adds
12,150 ring-wrap/window/history-to-output/cap cases and stock-history comparisons.
`guard.py` maps exact
start/end guard pages. See [DIFFERENTIAL.md](DIFFERENTIAL.md) for oracle limits
and all observed acceptance differences. No correctness execution is timed.

[observed] For a separate per-cell statistical profile, compile `profile.c` and
`inflate_msg.c` with the same flags shown in `recorded/build.json`, producing
`_src/a1/build/proto-profile`, then run `profile.py`. It prepares each parity
message's incoming state, restores it outside decode, and samples only the PID
it starts, which exits naturally. The candidate functions use the normal optimized
source. The profile driver differs from the timing harness, so sampling shares
are explanatory evidence rather than a cycle decomposition of accepted timings.

[observed] `audit.py` inventories actual clang words using the cached unchanged
Lean model. It is intentionally honest about unsupported compiler selections;
DESIGN.md maps each semantic operation to supported forms. Neither the C image
nor the vectorization-off image is claimed to be model-restricted words.
