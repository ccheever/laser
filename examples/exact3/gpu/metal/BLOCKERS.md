# Remaining Metal groups

Reports is done. Archive, validation and native contain integrated K and
have remaining Rust owners. Their [archive](archive/BLOCKERS.md),
[validation](validation/BLOCKERS.md) and [native](native/BLOCKERS.md)
notes give file-level reproducers. The [pacing notes](pacing/BLOCKERS.md) cover the current lead group. The coordinator can staff every
other unfinished group against the frozen interfaces. The list below
describes remaining dependencies for completion. It does not prevent
work on a group. Device now supplies typed command writers, descriptor
rows, handles and shader keys. The read-side transaction and native
payloads are still outstanding.

## Reproduce the dependency boundary

Run in this directory. The output identifies each unfinished group and all
its unfinished direct prerequisites. Each prerequisite is itself a
published group, so the list also shows the transitive chains.

```sh
python3 - <<'PY'
import csv
with open("GROUPS.tsv") as source:
    groups = {r["group"]: r for r in csv.DictReader(source, delimiter="\t")}
for name, group in groups.items():
    if group["state"] != "done":
        waiting = [p for p in group["needs"].split(",")
                   if p != "-" and groups[p]["state"] != "done"]
        print(name, *waiting)
PY
```

## Exercise the Rust owners

The tests below reproduce the required behavior on an Apple host.
They are expected to pass. The blocker is the remaining ownership
shown in the last column. For each row the corresponding source and
line count are in that group's coverage.csv.

```sh
cd "$RUST_TREE/gpu"
metal_reference() {
    cargo test --offline --locked -p exact-gpu-metal "$@"
}
```

| Group | Waiting on | Reproducer | Remaining ownership |
|---|---|---|---|
| archive | Device and manifest | `metal_reference --lib archive_retention_and_save_follow_unique_committed_descriptors` | Ordered typed descriptors, staging, shader registration and three examples |
| validation | Device and manifest | `metal_reference --lib changed_draw_state_refuses_before_publication` | Borrowed live validation transaction, variant access, caches and invalidation |
| native | Device and Apple host | `metal_reference --lib seeded_two_close_failures_end_the_session_without_repeated_retains` | Retained native callback and encoder objects, binding payloads, native dispatch, build tools, window doubles and installed SDK audits |
| pacing | native | `metal_reference --lib a_callback_begun_while_paused_is_retired_at_the_resume` | Display-link delegate, callback lock, run-loop detach and join |
| surfaces | native, pacing | `metal_reference --lib another_host_device_is_refused_before_claiming_its_layer` | Native layer claim, main-thread view and drawable release |
| resources | archive, validation, native | `metal_reference --test indexed_indirect steady_indexed_indirect_frames_make_zero_allocations` | Descriptor construction, staged object retains and clamp encoding |
| passes | resources | `metal_reference --test parity repeated_native_binds_cost_one_pass_state_change` | Typed binding, size and resource loans into the two encoders |
| transfers | passes, surfaces | `metal_reference --test parity texture_upload_spans_two_staging_runs_with_padding` | Staging and discard maps, readbacks, snapshots and blit execution |
| queue | transfers | `metal_reference --lib fourth_frame_refuses_without_publishing_until_completion_is_observed` | Flight publication, reply ordering, retirement and recovery |
| executor | queue, pacing | `metal_reference --test m3_m4 m4_background_loss_recovers_onto_the_same_paced_layer` | Binding handoff, link teardown, replacement device and recovered registration |

See [NEEDS.md](NEEDS.md) for the exact external type loans. The device writer and manifest entry point are now available. Neither gives the live Rust transaction or the persistent
native descriptor graph to the Metal adapter. The existing interface and
group checks remain usable for the implemented subsets.
