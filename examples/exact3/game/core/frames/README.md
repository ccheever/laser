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
uses only K. Bench measures repeated scope selection with identical
inputs on optimized Rust and K and reports raw pairs, including the
boundary cost. No shipping decision follows from a single workload.
