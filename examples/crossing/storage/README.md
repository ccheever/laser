# A K caller for a persistent index

This is a Darwin Arm64 experiment for [LLP 0049.009](../../../llp/0049.009-persistent-moves.research.md)
and its [implementation and results](../../../llp/0049.009.000-storage-boundary.rfc.md#assessment).
It uses the independent Sprig III workload from Charlie's concurrent
`examples/foundations` and `examples/merge` experiments on December 17.
The files here suffice to replay it without the design checkout.

## What to read

- [index.lsrk](index.lsrk) owns all fifteen calls. Start at `idx_handoff`
  and follow `idx_transfer` and `idx_merge_fast`. These call each other
  by source name. A guarded failure returns both leases to the original
  slot without allocating anything.
- [kernels.lsrk](kernels.lsrk) adapts the K author's algorithms to take
  a scalar capacity, single-word metadata and separate slices. The
  layout constant selects interleaved rows or two columns. Both merge
  loops check keys against the smaller capacity before updates.
- [oracle/index.rs](oracle/index.rs) preserves the Rust author's raw
  path. The additions include the three-slot call, a compulsory scan
  control and a checked transfer and fold. All arms share the host ABI.
- [driver.c](oracle/driver.c) and [trial.c](oracle/trial.c) adapt the
  experiments' independent list model, dirty allocator and trace checks.
  They are callers. Neither implements K's lease transfer or rollback.
  The older optional clone test is disabled for every arm.

## What the host promises

An empty descriptor is four zero words. A live descriptor contains
two addresses, capacity `n` in 1…65536 and the number of distinct keys.
The two owned allocations contain `2*n` and `n` initialized u64 words.
No descriptor range, allocation or external array overlaps another.
Slots come from this API, remain exclusively accessible during calls
and cannot be changed by the host. Hook calls neither reenter nor
retain views. Totals wrap, event counts must never overflow. A zero
count marks absence. A live key occurs exactly once in insertion
order. Failure of merge leaves all words intact. Success releases
the second source allocation, then the first, then clears the source.
A runtime trap terminates execution. Only normal returns participate
in the occupancy analysis.

An external caller must meet those preconditions. The boundary
checks permissions and constructs the declared lengths. Authors
remain responsible for passing the appropriate same-typed slice to
a kernel, initializing data on construction, preserving order and
checking before writes on fallible operations. The source-level
checker does not prove those content invariants.

## Replay

Use the [native tools](../../starts/README.md#reproduce), Rust
1.99.1, Python 3 and the workspace Lean checker. From this directory
set `LASER` to an absolute path to the built CLI. Use fresh output
directories.

```sh
root=$(mktemp -d)
"$LASER" build kernels.lsrk --release --storage index.lsrk \
  --prove-asm --asm-only mix --emit-abi "$root/abi" \
  --static-lib "$root/abi/libindex.a" --json
python3 -B compare.py "$root/paired" 32
```

`selection.json` reports kernel proofs separately from static
ownership checking. The boundary functions are declared in
`kernels.h`. The generated Rust kernel bindings exclude them.
The replay checks both layouts with all portable checks forced,
then requests the XOR implementation and links the actual archive
with Rust in both orders. The two K table entries use the same
symbol for a noise measurement. The [recorded samples](pairs.csv)
are process means in ns per call. To recompute the intervals run

```sh
python3 -B -c 'import compare,csv; compare.analyze(list(csv.DictReader(open("pairs.csv"))))'
```

[preflight.patch](preflight.patch) is the disposable two-phase
control. Run it in a temporary copy. It exposes the apply loop
separately and assumes callers have run the matching check.

```sh
cp -R . "$root/control"
(cd "$root/control" && patch -p1 < preflight.patch)
PYTHONPATH="$(cd .. && pwd)" python3 -B "$root/control/compare.py" "$root/split" 0
```
