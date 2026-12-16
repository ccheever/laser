# Measured leaves

This group owns layout/api/src/leaf.rs. Join production sources in SOURCES
after the shared declarations, vendored layout unit, core, lengths, lists, tree and
graph. Run `./check.sh` with the environment from PORTING.md and RUST_TREE
pointing to the Exact3 pin. Use `./check.sh bench` for paired samples.

## Interface and ownership

| Rust item | K counterpart | Owner and lifetime |
|---|---|---|
| LeafSizing (Intrinsic, Block, BlockText, Replaced, Button), is_replaced | LaLeafSizing, LA_LEAF_SIZING_*, la_leaf_sizing_is_replaced | Tree stores the tag and em pair or host ratio flag |
| LeafFailure (Unavailable, InvalidReply, HasChildren) | LA_LEAF_FAILURE_* | Value carried by a refusal |
| LeafMetrics (size, has_natural_size, contributions, ratio, baseline) | LaLeafMetrics | Immutable snapshot copied into a single request |
| MeasureLeaf, natural_block_is_final, measure | LaMeasureLeaf, la_measure_leaf_natural_block_is_final, la_measure_leaf_measure | External sources supply immutable replies on demand. K owns request ordering and validation |
| LeafMetrics::fixed, valid | la_leaf_metrics_fixed, la_leaf_metrics_valid | Core value helpers, reused here |
| LeafMetrics as MeasureLeaf | la_leaf_metrics_measure_leaf_measure | K owns constrained sizes, contributions and ratio transfer |
| LeafSuperseded | LaLeafSuperseded, la_leaf_post_guard | A dead node refuses before identity or epoch checks |
| SimpleTree::set_measured_leaf | la_simple_tree_set_measured_leaf | K compares identity before epoch and emits tree updates |
| SimpleTree::replace_measured_leaf_local | la_simple_tree_replace_measured_leaf_local | K selects hint and generation changes and local touch |
| SimpleTree::measured_leaf, has_source | la_simple_tree_measured_leaf, la_simple_tree_has_source | Borrow a posted source by node and generation |
| LeafTable, MeasuredLeaves | la_leaf_table_* | Session supplies backing storage. K owns membership, saved entries and source hold transfers |
| measure_leaf_cached | la_measure_leaf_cached | Session lends one LaLeafMemo keyed by node. K checks epoch, environment and baseline caps |
| apply_block_offer | la_leaf_apply_block_offer | K projects the parent offer before cache lookup |
| frame, LeafFrame::step, answer_inline | LaLeafFrame, la_leaf_frame_intrinsic, la_leaf_frame_step, la_leaf_answer_inline, la_leaf_install_status | Jobs hold the source and question. K computes the answer and returns an install request. Graph owns fragment insertion and release |

The test harness and runtime adapter are scaffolding. They do not count
toward the port. The reference stays Rust.

## Reproduction

`./check.sh build` needs Laser, Lean, the target and cache directories and
the sibling K groups. It reads no Rust sources. `./check.sh` also needs
the pinned Rust workspace in RUST_TREE, Cargo's offline dependencies,
the wasm32-unknown-unknown Rust target, Clang, LLVM ar, Node and Bun.
It regenerates observations in scratch, compares them with
[the checked-in words](oracle/vectors.jsonl), verifies both targets, runs
the three test modes and the Wasm replay, builds the mutations, then runs
the unmodified API and flex tests. See [the evidence](evidence.json).
The lead can join these five production files with `../check.sh build`.
The standalone join gets the tree validator from the newest published
base snapshot. It compares all joined vendored base files byte for byte
with that snapshot. Detached API copies use BASE_SNAPSHOTS.

Use `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR`
as in PORTING.md. Select the Rust toolchain with `RUSTUP_TOOLCHAIN=1.100.1`.
The gate reads the compiler revision from `K_PIN` or `LASER_PIN`.
The adapter uses the host triple reported by rustc. Clang and llvm-ar
come from PATH, with overrides `CLANG` and `LLVM_AR`. On macOS, provide
llvm-nm on PATH or via `LLVM_NM` for the stock paid-by-use test.
The benchmark invokes the system `time` via PATH or `TIME_TOOL`, using
the platform's maximum resident set size format.
Fresh reports are `$CARGO_TARGET_DIR/leaf/evidence.json` and
`$CARGO_TARGET_DIR/leaf/bench.json`. A regular run leaves the versions
tracked here untouched. The lead also receives a report in its isolated
group copy when it has removed the previous one.

Run the fault check from this directory. The supplied group is copied
for each fault. Only shared dependencies come from LEAF_API_DIR.
The mutation build keeps their transitive declarations in link order
and joins all five local implementation files, the ABI and private
checks. The ordinary gate also replays the full join and a compact
control before checking the hand-selected faults. The latest
[audit response](AUDIT-RESPONSE.md) identifies the compiler pin for
each generated sweep and the tests for the six additional mutations.

```sh
export LEAF_API_DIR="$(cd .. && pwd)"
mkdir -p "$CARGO_TARGET_DIR/leaf"
while read -r file; do
    kmutate "$file" --root . --run 'python3 -B oracle/fault.py' --jobs 2 --seed 2 \
        --out "$CARGO_TARGET_DIR/leaf/$file.tsv"
done < SOURCES
```

The stock generator links exact-layout. A separate observer in a scratch
copy wraps the original leaf bodies. It captures the actual host replies,
each preceding request, final sizes or refusal, and memo contents. Each
JSON line holds two arrays of unsigned words for one call and its result.
Operations 1, 6, 7, 8, 9 and 11 cover fixed-source measurement, block offer,
the public cache, the frame, intrinsic projection and posting. Optional
units carry presence in bit 32. Ratio bits occupy an entire word.
Minimum flags carry the original pixel payload in bits 32 to 63 when
bit 11 is set. K tests the magnitude bits before fixed-point rounding.
Non-finite ratio inputs produce refusals, so no computed NaN result
crosses the comparison boundary. The generator names a fixed NaN input
for the zero-over-zero case. All actual results compare bit for bit.
The Rust fixture files stay unchanged.

For the integrated suites, `oracle/witness.py` adds first-visit probes
to the emitted K functions in a scratch copy of the native C. Each suite
starts with an empty trace. The gate records the entry points and dispatch
operations reached during the tests. A control restores the original
Rust module in the temporary workspace and requires the Rust tests to
pass and the K execution check to fail. The delivered K library, Wasm
module, adapter and benchmark have no probes.

## Boundary

A session lends page storage and opaque callback slots. K controls slot
allocation, growth requests, reuse, the posted or awaiting state, save
depth and the transfers on rollback and retirement. Rust grows the loans
on request and keeps the actual host Rc objects alive. The cache uses
one borrowed memo from the session's Pages service. No leaf read retains
a tree reference or a slice.

The integrated boundary still uses the other modules' Rust implementations
for tree reads, touch and dependency propagation, length resolution, text
property checks, scroll geometry, job scheduling, fragment installation and
publication. The adapter supplies the projection of those service answers
and decodes the effects K requests. The measurement callback remains the
host's for custom sources. Fixed metrics execute K. This scope covers only
the two assigned paths.

## Size

The five production files contain 818 K lines. The following scaffolding
is excluded from coverage.

| Scaffolding | Lines |
|---|---:|
| Rust runtime adapter under oracle/adapter | 484 |
| Shared Rust transport in codec.rs | 194 |
| Rust generator, observer, extra inputs and boundary checks | 1109 |
| Rust benchmark | 63 |
| K transport, private checks and replay | 613 |
| Python build, integration and mutation drivers | 619 |
| Node Wasm replay and shell entry point | 47 |
