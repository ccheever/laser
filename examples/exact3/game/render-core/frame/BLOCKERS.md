# Frame group blockers

All paths below are relative to game/render-core. The checked slices can
run together. Completing the public owner still requires these interfaces.

| Source | Missing owner or operation | Current boundary |
|---|---|---|
| src/lib.rs | Reexports of sibling types with feature visibility, Rust trait bounds and negative compile tests | The Rust facade still links the joined K archive. Draw's builder is exercised through that export. Its implementation file belongs to producer. |
| src/frame.rs | Device commands, typed attachments, per-view geometry membership and draw, prepare and movement requests are missing. | K owns the generational seat and hooks, live writer prefixes and upload accounting. Rust retains the seat payload map, typed device resources, command and byte buffers, and callback bodies. |
| src/frame/plan.rs | Producer::draw populates a borrowed Pass and can change checked batches. Step pipelines and immutable declaration names have no shared lookup by renderer and producer. | K checks current batch ranges, plans and pipeline requests, and orders sampled ids. Rust still interns names, collects dynamic batches and lends the latest spans and clips. |
| src/frame/report.rs | The producer has to implement report and draw requests against its actual store. Retirement needs live consumer and device tables. | K validates the seat serial, builds the header and selects count, deadline and retirement actions. Rust supplies culling, callbacks, seat traversal and report storage. |
| src/report.rs | The drawn cursor lacks the live Owner and Record loans and the nested placement and effect sinks. | K chooses tick, bone, payload range from the active mirror and placement. Rust walks records, clones owners and appends seen, particle, rejection and effect outputs. |

The seat, hook and contract handoff is in [NOTES.md](NOTES.md). Shared
files and the provider implementations are outside the group assignment.
Static specialization can replace known implementations when their
owners land. It cannot specialize an unknown Rust caller's captures.

## Test and join constraints

All six cases in tests/mesh.rs and five in tests/round2_mesh.rs print
`NOT RUN` on this machine. Both stock and joined wgpu report
`No suitable graphics adapter found`. The latter file's three seeded
checks then panic with `the check passed a seeded failure: ()`.
A graphics adapter supported by this build is needed for pixel evidence.
The lane permits no driver installation. tests/suite/registered.rs calls
Bun with a Cargo executable and source paths. It passes unchanged and
offers no renderer input. These three files have no local replay credit.

The lead's inventory counts the terminal empty line. The assigned
counts use physical lines. The shared manifest assertion reports
`AssertionError: game/render-core/src/faults.rs` (237 versus 238).
The local checker validates all assigned rows against GROUPS.tsv and
the Rust files, then calls the lead's production join and overlay.
It leaves the crate-wide manifest check for the lead.

## Friction

The following minimal files were run with `$LASER verify FILE --lean`
at 3214567e. The files are in [repro](repro). The diagnostics below are the compiler output.

### Borrowed report payload

Posed.payload in src/report.rs is a scoped byte view. A record with a checked call lifetime would express the Rust loan. Today the adapter reacquires the slice at the store and keeps the loan local. The K side uses integer ranges.

```
record RcReportItem:
	payload: Slice[u8]
```

```text
verify borrow.lsrk: RESIDUALS (5.90 ms)
  Tier-1 verified 0/0 fns, score=-0.100
  LEAN CHECKED (5.58 ms, 0/0 sites Lean-certified, fail-closed mask applied)
  [LSR1001] Error line 1:1 (0..20): record `RcReportItem` field `payload` stores a second-class view type (violates Law 1/2)
    hint: Keep the storage separate. For a slice, store an offset and length as integers, then check them against the original storage when borrowing again.
```

### An external placement sink

Reported::each_many in src/report.rs accepts an external FnMut. A scoped ABI callback with a concrete context and cancellation would allow the caller to supply its own sink. The K report cursor emits numbered requests and the host still lends the sink.

```
@export_abi
pub fn rc_place_each(emit: fn(u32) -> bool, at: u32) -> bool:
	return emit(at)
```

```text
verify host.lsrk: RESIDUALS (5.80 ms)
  Tier-1 verified 0/0 fns, score=-0.100
  LEAN CHECKED (5.39 ms, 0/0 sites Lean-certified, fail-closed mask applied)
  [LSR0105] Error line 2:1 (12..73): function parameters require a private function. Export a wrapper with a concrete target
```

### Installed producers

The live slot in src/frame/plan.rs calls producer.draw. I wanted to store the producer operations with their owner. K uses registration bits and request indices. Rust retains each callable and its captured state.

```
record RcProducer:
	draw: fn(u32) -> bool
```

```text
hooks.lsrk: K line 2: expected one typed field per line
```

### Reexports

src/lib.rs uses pub use to expose types from sibling modules. A public reexport that preserves visibility would allow K users to import the facade. The current build resolves local imports in a scratch join and keeps the Rust namespace.

```
pub use draw::RcDraw
```

```text
facade.lsrk: K line 1: expected fn or pub fn
```

### Index and addition proofs

In rc_virtual_rect I used `let axis=i%2` and an explicit
`if axis>1: return false`. I wanted to use `grid[2+i%2]` after
checking its length once. In rc_report_bone I used
`as_u64(first)+%as_u64(at)` for the sum of two u32 inputs.
Ordinary checked addition should be provable from those ranges.
These inherited guards explain two equivalent changes in the sweep.
