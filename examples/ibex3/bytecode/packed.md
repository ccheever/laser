# One word per liveness row

[Design, results and assessment](../../../llp/0046.044.009-parallel-columns.rfc.md),
[paired measurements](packed_rows.csv), [heap requests](packed_rows.memory).
This changes the layout of the working columns. Ibex3 keeps its ordinary
four-word output. [The original writer trial](README.md#from-writer-to-arm64)
describes the pinned source and Darwin Arm64 environment.

```sh
work=$(mktemp -d)
cargo build --release --offline --bin laser
cargo test --offline -p laser-pilot --lib row_gather
cargo test --offline -p laser-cli --bin laser row_columns -- --include-ignored
./target/release/laser test-region examples/direct/row_gather.lsrk \
  examples/direct/row_gather.lsrm --replay examples/direct/row_gather.cases \
  --caller digest --exact-body --json
LASER_ENTRY_FIELDS=packed LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/packed.csv" \
  cargo test --offline -p laser-cli --bin laser measured_construction -- --ignored --nocapture
python3 -B examples/ibex3/bytecode/alternatives.py --csv "$work/packed.csv"
```

[The K solver](packed.lsrk) is a fragment for the same generated caller
as the wide solver. Both validate a graph of four u32s per row with
two u32s per exception edge. The [listing](packed.lsrm) uses `rows`
to state that definitions, uses and the two edited columns each have
one u64 per graph row. The graph identifies rows by the offset of the
first graph word. For example, offset 12 refers to row 3 of a u64 slice,
at byte offset 24. The [gather](../../direct/row_gather.lsrm) uses
a different grouping with the same facility.

## Which cost each pair measures

The [runner](packed_pairs.rs) prints right over left. The suffix names
the left arm except where indicated. Lower ratios favor the right arm.
All prepared calls include resetting both output buffers. All integrated
calls include building the graph, choosing widths, the solver, widening
to both final result vectors where necessary, the PC map and disposal.

| Prefix | Right arm | Population | Repetitions per batch |
| --- | --- | --- | --- |
| `rows_` | K with prepared low columns | All eligible functions | 12 |
| `live_` | Build wide, classify while writing, compact eligible rows, expand results | All functions | 2 |
| `direct_` | Write low columns directly and reuse the front of each result for scratch | All functions | 12 |

| Suffix | Comparison |
| --- | --- |
| `wide` | Prior four-word K on the checked writer |
| `rust` | Same layout, schedule and producer with safe Rust, including Rust wide fallback |
| `shared` | Same direct strategy in Rust with the same wide K fallback as the right arm |
| `specialized` | Independently specialized Rust. Prepared calls get precomputed facts. Integrated calls use the specialized producer |
| `original` | Original Rust liveness routine rebuilt inside this harness |
| `noise` | Repeat the right arm |
| `plain` | Wide K on the left. On the right compact only functions without handlers |
| `handlers` | Compact only functions without handlers on the left, all eligible functions on the right |

The compact path requires clean scratch. Check every use, including in
unreachable rows. A high definition alone cannot set a bit. A handler
register above 63 cannot kill any bit in the low word. The direct method
uses the register count only to decide whether to try. On a high use it
discards the unfinished writer and takes the ordinary wide path.
Only a finished view can enter the trial. Widen in descending order so
no write destroys a low word still to be read.

The current [shared writer trial](../../../llp/0046.044.010-shared-machine-methods.rfc.md)
generates both private methods from one validated K module. The driver
binds only named symbols. The earlier recordings above used a splice
of separately generated methods. Use [family.csv](family.csv) and
[family.memory](family.memory) for the current implementation.
The compact listing uses `rowaddr` to name element units. For example,
`rowaddr x10, incoming, x12 in graph` emits `add x10, x4, x12, lsl #1`.
It derives the scale, with the original address checks still required.
Use `laser query region` to see each expansion. A `dead` header
checks register liveness at a label. `before_store` checks that every
path to that label is free of stores. Neither generates code.
[Entry probes](packed_probe.c) exercise the generated local checks with
observation off. The probe stops at the call site. Only valid calls run
the leaf. The [preflight](packed.py) projects independently supplied
expectations and checks retained counts. Full-width cases and application
checks run separately. For the ground truth see `isolated` and `trace` in
[walk.py](walk.py). The production compiler never selects this listing.

## Try a different algorithm

The [scatter](fan_in.lsrm) computes two summaries of normal predecessors
per instruction. It walks backwards. [Portable K](fan_in.lsrk) and
[the Rust oracle](fan_in.rs) walk forwards. Run all four register lanes
for every function with the same release compiler. The Rust driver
emits a compact successor pair and the original four-word graph for each
input. Both have the same logical result. The full graph adds malformed first
and second successors at a half-row offset, a partial row, and arbitrary
unread suffixes.

```sh
python3 -B examples/ibex3/bytecode/fan_in.py "$IBEX3"
```

The driver checks the compiler digest before and after. This is a
correctness and authoring test only. The [record-prefix test](../../../llp/0046.044.009-parallel-columns.rfc.md#record-prefix)
uses both layouts outside the measured liveness paths.

## Preserved values

[LLP 0048.000](../../../llp/0048.000-composition.plan.md#assessment)
adds two optional assertions to the compact solver. On every
path to `commit` the whole of x14 and x8 must have the values
they had on the latest visit to `kill`. The test includes the
empty range. The checker follows moves and vector lane saves,
intersects at joins and discards stale aliases on every new
visit. The assertions do not emit instructions. They make no
claim about the values on an exit that skips `commit`.

[Current samples](preserve-comparison.csv) and [allocation
observations](preserve-comparison.memory) retain the direct
controls above. [Vector samples](vector-comparison.csv) and
[allocation observations](vector-comparison.memory) come from
a separate build. To reproduce that discarded schedule in a
scratch checkout, initialize v1 and v2 with `movi v1.16b, #0`
and `movi v2.16b, #0` immediately after `ready:`. Keep the diff
save. Change the following save to `ins v1.d[0], x13`. Replace
the first three instructions at `merge:` with

```
    ins v2.d[0], x13
    orr v1.16b, v1.16b, v2.16b
```

Insert `umov x13, v1.d[0]` immediately before restoring x14.
Update the expected packed instruction count in
[the trial](caller_bench.rs) from 105 to 107 for that build.
Rerun the construction command above. Ratios are paired to
the controls within each build. Comparing across the two
executables is exploratory.
