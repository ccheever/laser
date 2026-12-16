# Grid placement audit

Run `./check.sh` from place, or invoke that script by path. Provide
LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN,
RUST_TREE and EXACT3_PIN. Use the Rust toolchain pinned by the reference.
The runner prints the scratch path of the new evidence.json. It checks
fresh Rust results against the committed vectors and runs the normal
group suite, stock observations, refusal cases and skipped-call controls.
It writes no generated inputs, bindings or evidence into the checkout.
The Wasm runs use Node and Clang. Set LASER_WASM_CC for a specific
Clang. The [linker selection](linker.py) first tries the wasm-ld supplied
by the active Rust distribution, then PATH, then Clang's own default.
It never substitutes a count for a missing Wasm execution.

| Command | Scope |
| --- | --- |
| `./check.sh build` | Native K libraries and Lean reports without the Rust tree |
| `./check.sh owner` | Generated session bindings with committed cell and placement traces |
| `./check.sh audit` | Owner, fixture comparisons, Wasm suite and binding controls |
| `./check.sh stress` | Seeded comparison against 4,096 Rust trees |
| `./check.sh bench` | Paired placement and edge timings and peak RSS |

[The phase vectors](../phases.rs) cover both sides of 64 and 128
cleanup visits, wide occupancy and both automatic span axes. The
[private group test](../phase_replay.lsrk) supplies an excessive
span directly at group 2. Run the default check for all four targeted
mutations in [the seed list](../mutations.tsv).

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
answers in [boundaries.txt](boundaries.txt) and
[extent_boundaries.txt](extent_boundaries.txt) from the Rust methods.
[limits.lsrk](limits.lsrk) covers private state, misuse and allocation.
[growth.py](growth.py) adds two instances of the actual K growth routines
with the ceiling reduced to eight so the boundary is affordable. The
ordinary joins retain the original limit of 536,870,912 slots.

The audit controls replay the two private K entry points and the
Rust-derived geometry and extent boundaries against four specific
faults. The [audit response](../../AUDIT-RESPONSE.md) explains the
scope of each probe. Run `python3 oracle/stock/survivors.py` for the
separate neighboring inputs of the equivalent kmutate edits.

[calls.rs](calls.rs) links both the original and the forwarding code.
[calls.py](calls.py) builds a separate binding that can return a wrong
value before each K call. The control must pass without any bypass and
fail on each bypass independently. The 24 checks include coverage in
place of delta enumeration. Two more check retirement. A separate
control zeros the signed answer after K runs, preserving its presence
tag. The unmodified tests use clean bindings.

## Reproducing the cancellation finding

The production owner now retires all five batches. The default check
runs the prefix comparisons and release mutations on that owner.
For a separate run with grid and block integration, use these commands
from the group directory. Both print
the path of their separate result under CARGO_TARGET_DIR.

```sh
python3 oracle/stock/retire.py --integrate
python3 oracle/stock/mutations.py
```

The driver records the production owner hash. Eighteen combinations stop after every possible
prefix, including publication or refusal. They cover both flow axes,
sparse and dense packing, four coverage masks, the eight-key retirement
threshold and a wide map that crosses a 64-entry clear batch.
The test drops the placement objects before draining each queue one
step at a time. It checks terminal results and queue lengths, plus early
release, short loans, double retirement, use after retirement and
exhaustion of interleaved release batches. Two adjacent items share a
zero-valued endpoint. The test checks both axes, a miss and all five
published keys through their final release. The optional integration
run uses a fresh Cargo target and verifies the retirement call occurs
in the staged Rust source.
See [retirement.json](retirement.json).

## Scaffolding inventory

Line counts use wc -l. They are excluded from ported source totals.

| Scope | Rust | Python | Node | K tests | Shell |
| --- | ---: | ---: | ---: | ---: | ---: |
| oracle/adapter | 470 | 0 | 0 | 0 | 0 |
| oracle, direct files | 1,330 | 333 | 27 | 189 | 0 |
| oracle/stock, direct files | 944 | 558 | 32 | 220 | 0 |
| check.sh | 0 | 0 | 0 | 0 | 21 |

[Results and diagnostics](research.md) include the original cancellation
failure, the integrated fix and the mutation commands.
