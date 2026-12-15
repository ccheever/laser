# Grid placement audit

Run `./check.sh` from place, or invoke that script by path. Provide
LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN,
RUST_TREE and EXACT3_PIN. Use the Rust toolchain pinned by the reference.
The runner prints the scratch path of the new evidence.json. It checks
fresh Rust results against the committed vectors and runs the normal
group suite, stock observations, refusal cases and skipped-call controls.
It writes no generated inputs, bindings or evidence into the checkout.

| Command | Scope |
| --- | --- |
| `./check.sh build` | Native K libraries and Lean reports without the Rust tree |
| `./check.sh owner` | Generated session bindings with committed cell and placement traces |
| `./check.sh audit` | Owner, fixture comparisons, Wasm suite and binding controls |
| `./check.sh stress` | Seeded comparison against 4,096 Rust trees |
| `./check.sh bench` | Paired placement and edge timings and peak RSS |

The full run repeats the unmodified grid tests on the reference in a
fresh copy. Observers restart child cursors and plans to drive the stock
methods. The driver checks the sorted distinct records against
[vectors.txt.gz](vectors.txt.gz) byte for byte. It reuses the group's
K replay code, including every charged phase, both bounds and all
published items, keys and coverage deltas. An extra explicit track count
in each line record replaces the targeted suite's constant width. Node
calls each Wasm case in one module, including the original targeted
vectors and allocation refusals. Each trace uses private arenas within
a call.

[boundaries.rs](boundaries.rs) derives additional refusal and limit
answers in [boundaries.txt](boundaries.txt) from the Rust methods.
[limits.lsrk](limits.lsrk) covers private state, misuse and allocation.
[growth.py](growth.py) adds two instances of the actual K growth routines
with the ceiling reduced to eight so the boundary is affordable. The
ordinary joins retain the original limit of 536,870,912 slots.

[calls.rs](calls.rs) links both the original and the forwarding code.
[calls.py](calls.py) builds a separate binding that can return a wrong
value before each K call. The control must pass without any bypass and
fail on each bypass independently. The unmodified tests use clean bindings.

## Reproducing the cancellation finding

Run `python3 oracle/stock/retire.py` from place to see the unresolved
release queue differences. The following commands test the proposed
[retirement patch](retirement.patch) in a scratch copy. Run them in a
disposable checkout to refresh the separate committed evidence.

```sh
python3 oracle/stock/retire.py --patch --integrate
python3 oracle/stock/mutations.py
```

The driver checks the original K owner hash before applying the
zero-context K hunks. Two 36-child trees stop after every possible
prefix, including publication. The test drops the placement objects
before draining each queue one step at a time. It checks terminal results
and queue lengths, plus early release, short loans, double retirement
and use after retirement. The optional integration run uses a fresh Cargo
target and verifies the patched method occurs in the staged Rust source.
See [retirement.json](retirement.json).

## Scaffolding inventory

Line counts use wc -l. They are excluded from ported source totals.

| Scope | Rust | Python | Node | K tests | Shell |
| --- | ---: | ---: | ---: | ---: | ---: |
| oracle/adapter | 449 | 0 | 0 | 0 | 0 |
| oracle, direct files | 1,200 | 269 | 27 | 174 | 0 |
| oracle/stock, direct files | 751 | 396 | 32 | 134 | 0 |
| check.sh | 0 | 0 | 0 | 0 | 21 |

Neither the retirement proposal nor the proposed parent manifest is
part of the production join. [Results and diagnostics](research.md)
include the failing cancellation comparison and the mutation commands.
