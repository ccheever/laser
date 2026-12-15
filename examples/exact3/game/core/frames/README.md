# Presentation frames

The [group plan](../PLAN.md) sets the interface. This is the intended
mapping. [Coverage](coverage.csv) records the implemented subset. Names
in the first column are Rust items in game/core/src/present.

| Rust | K | State and lifetime |
| --- | --- | --- |
| Settings | GcSettings | Supplied by views. A successful frame keeps the last settings. |
| PresentReport | GcPresentReport | Frame accumulates deltas, reruns and the first outside change. |
| PresentMismatch, Display | GcPresentMismatch, gc_frames_mismatch | Proof owns the differing owner and diagnostic name. |
| PresentSeed, Sim::seed_present | GcPresentSeed, gc_sim_seed_present | Development fault bits belong to Scopes. |
| Key, PresentFault, PresentWork | Store protocol, gc_frames_fault, GcFramesWork | Store owns canonical encoding and fault ids. Frames owns resettable counters. |
| Instance, Instance::look | GcInstance, gc_instance_look | Run lends a canonical key and stages replacement by look id. |
| GlobalOut, GlobalOut::look | GcGlobalOut, gc_global_out_look | Run stages publication in the reserved namespace. |
| GlobalOut::instance, GlobalOut::resource | gc_global_out_instance, gc_global_out_resource | Run owns key bytes. Reads records the resource loan. |
| Out, Out::instance, Out::resource, Out::look | GcOut, gc_out_instance, gc_out_resource, gc_out_look | Entity generation belongs to World. Run owns its declarations. |
| Present, Present::each, Present::each_always, Present::global | GcPresent, gc_present_each, gc_present_each_always, gc_present_global | Driver owns the ordered turn cursor. Each group owns membership, reverse readers and staging slots. |
| Read::shared_fold | gc_read_shared_fold | Cache belongs to one read. Every caller records the column. |
| PendingBreaks::push | gc_frames_push | One pending slot per index until publication. |
| Scopes, Wake, wake_due | GcFramesScopes, gc_frames_due | Published world clocks and dependency tables survive failed attempts. |
| Run::new, set, instance, ordered_instance | gc_frames_prepare, gc_frames_stage, gc_out_instance, gc_frames_ordered | Scratch remains private until preparation succeeds. |
| Scopes::work, reset, inject, seed, since, each_staged | gc_frames_work, gc_frames_reset, gc_frames_inject, gc_sim_seed_present, gc_frames_since, gc_frames_changed | Development counters and staged rows belong to the frame. |
| driver::present, judge_publish, cleanup | gc_frames_begin, gc_frames_publish, gc_frames_retire | Commit rows, reads, deadlines and breaks together. Advance retirement before releasing a value. |

Use `RUST_TREE=/path/to/exact3 ./check.sh` with the coordinator's
compiler, Lean checker, cache and Cargo environment. The build mode
uses only K. Bench measures target ordering with identical
inputs on optimized Rust and K and reports raw pairs, including the
boundary cost. No shipping decision follows from a single workload.

## Implemented boundary

The transaction works for games that represent a value by one immutable
u64, use an entity or a canonical byte span as owner and pass read marks
as triples. K chooses the target order, validates the sequence of calls,
records dependencies, rejects conflicting owners and publishes the new
scope bank only after Looks accepts the batch. K interns and retires
the values and owns the abort and retry path. A shared fold here is a
checked u32 sum. [NOTES.md](NOTES.md) specifies the session loans.

The table describes the destination interface. The full proof,
PresentMismatch diagnostic, PresentWork counters, staged projection,
typed query and callback dispatch, and general Key and Look storage
still use Rust. The K resource methods record slots. They do not
construct Rust resource guards. The caller supplies membership and
changed marks. The K table currently scans the relation and cannot
reproduce the sparse index costs or allocation guarantees.

The scratch adapter calls the exported K selectors in each of the six
Rust implementation files and replaces target ordering and deduplication.
The Rust driver still runs the game and manages its heterogeneous values.
The separate vector replay drives the K transaction through publication.
Passing the adapter tests therefore covers only the forwarded operations.

## Running checks

Run `./check.sh build` for Lean and release libraries without Rust.
Use `RUST_TREE=/path/to/exact3 ./check.sh` for the whole group. Supply
LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR. Use
`./check.sh replay` for just the main three-arm replay. For a copied
group set FRAMES_CORE to the original core directory containing the
provider files. The check creates a fresh work directory below
CARGO_TARGET_DIR. It copies Exact3 there to apply the adapter and
checks the test sources against the reference before compiling them.

Use `./check.sh extra` for the additional key, clock, turn and break
tests. The normal check runs both sets, including their wasm32
exports. Use `RUST_TREE=/path/to/exact3 ./check.sh bench` to print
the raw optimized target-order samples.

The port contains 575 production K lines. Separate scaffolding comprises
200 lines of Rust harvesters, 489 lines of K replay helpers, 317 lines
of Python, 18 lines of JavaScript and the 15-line shell entry. The
adapter directory adds 217 lines of Python and shell. Generated ABI
bindings, vectors and upstream fixtures are excluded.
