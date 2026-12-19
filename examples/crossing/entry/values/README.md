# One K function, different checked schedules

[LLP 0049.017.013.005](../../../../llp/0049.017.013.005-observable-values.rfc.md)
asks whether a machine author can inline, forward and predicate a loop
without changing its portable source. The build can demand the precise
linked result under either observation.

## Use it

Keep [the ordinary K function](../visit/lift.lsrk). Put `observe values`
in [the machine declaration](lift.lsrm) before `iterate` and before any
`proc`. Give the build permission too, for this one entry.

```sh
v=examples/crossing/entry
target/debug/laser build "$v/visit/lift.lsrk" --release --prove-asm \
    --machine-entry "$v/values/lift.lsrm" --observe-values \
    --emit-abi chosen --static-lib chosen/lib.a --json
```

The default export here is `laser_k_values__laser_lift`. The prefix
`laser_k_values__` is reserved across machine entries. Use the generated
bindings. Inspect `selection.json` for the model, frame, host premises,
exact words and optional image evidence. Repeat the build in a fresh
directory with `--require-linked-entries IMAGE` to check the linked
interval. A different schedule with the same meaning must fail that
request. The compiler makes no promise about subsequent runtime loading.

Use only initialized, stable, aligned ordinary u32 views covering their
full declared lengths without address wrap. Keep all edits exclusive
and disjoint from every other view. Provide a separate writable
result slot and private stack, with no overlap, concurrent changes,
faults, I/O or observers of intermediate accesses. The function returns
zero status and writes its u32 answer to the slot. Even cells skipped by
the source can be read or written back unchanged under this agreement.
The host must meet it before the call. For exact call and access histories
use [strict selection](../visit/README.md) without either permission.

Use the same [register rules](../visit/README.md#write-a-local-procedure).
Retain any subset of the private scalar functions. Include the paired
16-byte frame when any remain. Omit it completely otherwise. Every
declared helper needs a structurally reachable call and must implement
its named definition, even on infeasible paths. A zero comparison can
feed several `csel` instructions with `eq` or `ne`. Each select uses
the saved comparison and its current operands. Independent arithmetic,
loads, stores, jumps and zero-test branches can intervene. A new compare
replaces the old one. Calls, the iteration boundary and both successors
of the register comparison guard drop the saved test. See
[returning after edits](../returns/README.md). Keep a single unsigned unit-stride
loop, two current cells, scalar carries and exact exit. No separate proof
text is needed. See the RFC for proof limits and trusted components.

## Replay

Use the pinned checker and [Darwin Arm64 prerequisites](../visit/README.md#reproduce).
Run from the repository root with a fresh output directory for each build.

```sh
cargo build --offline -p laser-cli -p laser-ir -p laser-pilot
v=examples/crossing/entry/values
python3 -B "$v/replay.py"
python3 -B "$v/results.py" "$v/times.csv"
```

The last command reads the recorded run. Substitute the temporary path
printed by the replay followed by `/times.csv` to analyze a new run.
[repeat.csv](repeat.csv) records a second execution of the same two
binaries in reverse placement order. To repeat after a fresh replay, use
the printed temporary directory in `run` below.

```sh
python3 -B - "$v" "$run" <<'PY'
import sys
from pathlib import Path
sys.path.insert(0, str(Path(sys.argv[1]).resolve().parent/"visit"))
import trial
run = Path(sys.argv[2]).resolve()
with (run/"repeat.csv").open("x") as f:
    f.write("placement,round,workload,size,arm,batch,ns\n")
    for i in [1, 0]:
        f.writelines(trial.paired(trial.run([run/f"client{i}", "time", "60", str(i)])))
PY
python3 -B "$v/results.py" "$run/repeat.csv"
```

Use `--rounds 0` to stop after correctness and image checks. The optional
`LASER_ENTRY_COMPILER` pins a separate compiler binary.

[Replay](replay.py) shares the [strict verifier driver](../visit/trial.py)
and [host](../visit/client.rs). It checks identical source, IR and portable
witness for each alternative. It replays both Lean axiom reports, links
the common client in opposite orders, independently reads the linked
words at the reported offset, checks alignment, BL destinations and
returns, and requires different placements. It also requests the wrong
schedule and a missing value export for a present strict entry.
The image reader and compiler share the reported symbol location.
This is a cross-check of the selected interval, with no independent
proof of the linker, caller, CPU or Arm64 semantics.

The host checks the two full allocations, both ends, result slot and
neighbors, status and returned answer on 552 cases per function. It
uses Pilot, signed 64-bit calculations and every native arm. Ribbon
also has an inverse check by integrating the outputs twice. The first
view may be shorter than the second. A longer first view must cause a
return of the seed without any view access.

## Compared arms

* Lift has three calls and a reload in `strict` and `bottom`, with the
  test at the top and bottom respectively. [Mixed](mixed.lsrm) retains
  only the difference call. [Matched](matched.lsrm) inlines that call
  with the same loop test, stores and reduction position. The [primary
  schedule](lift.lsrm) `k` also reverses the stores and tests at the
  bottom. [Rust](../visit/control.rs) includes a visible-call control
  `calls`, source-order `ordered`, additive reduction `rust` and the
  additive reduction with both vectorizers disabled `scalar`.
* Repair has the top-tested `strict`, [inlined branch](branch.lsrm)
  `branch`, [bottom-tested branch](bottom.lsrm) `bottom`,
  [select on total](select.lsrm) `k` and [select on contribution](contribution.lsrm)
  `add`. Compare conditional Rust `rust` and [unconditional Rust](select.rs)
  `select` and their scalar controls `scalar` and `simple`. Repair uses
  approximately 25% random zeros. At 4,096 also test a contiguous quarter
  of zeros (`cluster`) and no zeros (`dense`).
* [Ribbon](ribbon.lsrk) has a [independently authored implementation](ribbon.lsrm)
  `k`. [Rust](ribbon.rs) carries the same differences across visits,
  with vectorizers enabled (`rust`) and disabled (`scalar`).
* `same` is always a repeat of the identical `k` address. See
  [arms.rs](arms.rs) for the actual symbol mapping.

Time the complete ABI calls including common dispatch and output checks,
with the previous answer seeding the next call. Each arm starts with the
same copied inputs. Setup and full output comparisons are outside the
timer. Use one warmup round and 60 timed rounds in each image. A batch
touches about 262,144 pairs at 257 or 4,096 words, makes 32,768 calls
cycling through lengths 0–21 at width zero, or processes 1,048,576 pairs
once. Each complete block randomizes rows and arm labels of a Williams
design. [Analysis](results.py) requires each position and every ordered
pair of different consecutive arms within rounds exactly once per block.
Each CSV row preserves order and raw nanoseconds per batch.
Report medians and inclusive quartiles of within-round ratios and the
range of block medians. Choose the fastest Rust arm by median call time
for that case and image. Also show the fastest K arm by the same rule,
excluding the repeat of the primary. This post hoc comparison can favor
chance winners on either side. Only label the primary comparison against
strict K as clearing its local threshold. The other pairs lack their own
duplicate measurements. For Ribbon show a separate sensitivity check
with medians over 20 consecutive rounds in addition to four-round blocks.
Analyze the two placements separately. This
is a small compiler experiment with no shipping equivalent.

For schedules that consume multiple pairs at once, see
[grouped visits](../groups/README.md). Their advancing addresses
require representable end pointers and a distinct export namespace.
