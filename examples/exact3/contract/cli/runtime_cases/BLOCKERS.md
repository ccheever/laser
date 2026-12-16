# Runtime case blockers

## Rung 3

The driver group has no implementation at this revision. It owns
contract/cli/src/lib.rs and testing.rs. This group can dispatch the text
compile sequence with shared/compile_call.lsrk and run joined K
operations, but cannot replace the other producers from a fixture
directory. The current execution still requires the outer parser,
expansion, analysis, lowering, the engine evaluator and layout.
All nine test rows stop at differential replay.

The pinned stock contract suite fails. In the scratch workspace with
EXACT_ROOT set to that workspace, run

```sh
cargo test --offline --locked --no-fail-fast -p contract -p exact-agent-mcp -- --test-threads=2
```

Cargo exits 101. Seven stock targets fail, including compile_cost,
it, llp1248_wave1, pages, ported, preflight and vnext. The small stack
abort recurs when isolated. Remaining it cases run with exact filters.
Representative output follows. See evidence.json for names and samples.

```text
fatal runtime error: stack overflow, aborting
ABORT stack_depth::deep_whens_fit_a_small_stack exit -6
thread ... panicked at contract/cli/tests/preflight.rs:592:10:
called `Result::unwrap()` on an `Err` value: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

The preflight helper invokes bun. The executable is absent from PATH.
The brief prohibits installation. Other failures include wire image,
compile cost and unsupported style alternative assertions. No test was
relaxed. A matching failure set counts as a comparison only.

## Friction

### Audit controls and checkout portability

The first altered-answer check stopped with
`AssertionError: ignored altered K result map_back-ce_dev_style_snapshot_map_back`.
Node dispatch has a test-ID fallback. Capturing changes before that
retry detected both bad mappings and bad dispatch results. The
correction is described in research.md.

The lead's collector currently expects the tracked evidence file to
change on each run. The steering instructions require the checkout
to stay unchanged. New evidence therefore goes to the target directory.
See NOTES.md for the collector path. The independent group check runs
without the collector. The available host is macOS arm64. A Linux
x86-64 host was unavailable for a second native run.

### Traversal stack and loans

The first boundary test named a slice of roots and later edited roots.
The compiler returned `[LSR1003] aliasing conflict on roots: cannot
acquire Exclusive access while Shared lock is active (Law 1)`. A
separate empty test buffer keeps the mutable test rows independent.
A shorter loan ending on the last use would allow reuse. The traversal
itself uses an arena in K and holds no Rust stack between visits.

### Wasm stack customization on an imported arena

The compiler refuses a custom stack when a module takes an arena loan.
This affected driver and location replays. The desired form would keep
the imported record and arena APIs and allow a larger test stack. This
minimal reproducer uses writer.lsrk

```k
pub fn read_count(rows: Arena[u32]) -> u32:
	return rows.len
```

and replay.lsrk

```k
from "writer.lsrk" import read_count
@export_abi
pub fn run() -> u32:
	var rows: Arena[u32]=arena_new(1)
	return read_count(rows)
```

```sh
"$LASER" build replay.lsrk --release --lean --target=wasm32 --wasm-export laser_run --wasm-ld-arg -zstack-size=4194304 -o run.wasm
```

```text
error: Wasm arena loans between modules exclude custom shims and linker arguments
```

Removing just the stack argument builds a 521-byte Wasm module on
3214567e. The affected joins use the default stack. The other suites
use a 4 MiB stack for their fixture arrays. No Rust substitute was
required.

### Build metadata and staging

Wasm JSON omits the native lsri_hash. A common target-independent
receipt would help. The check reads lean_total and lean_approved on
both targets. Joining all core/types.lsrk for one bounds constant
failed with LSR0101, unknown type `CoreStyleValue`. The staging
script selects the one constant from the unmodified K copy. A direct
constant import would avoid the selection.

Cargo reused incompatible artifacts when the instrumented and reference
trees shared a target, producing E0463 for contract_lower. The reference
now has a separate target. The first adapted doctest run reported
E0432, unresolved import `projection`. The check supplies the
same CLI externs to rustdoc. An earlier timing failure is retained in
research.md.
