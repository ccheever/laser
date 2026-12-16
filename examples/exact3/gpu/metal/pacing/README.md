# Display link and pending update

| Rust | K | Ownership |
|---|---|---|
| validate_latency and ffi::link::frame_rate | gm_pacing_latency and gm_pacing_rate | K validates latency and supplies the three native range fields. |
| Shared::begin_update, deliver and detached | gm_link_begin, gm_link_deliver and gm_link_detached in shared/gm_visitors.lsrk | K captures generation, replaces or discards a drawable and releases a deferred claim once on successful detach. |
| Shared::put_back, pause, resume and retire | gm_pacing_step | K checks the serial, controls idle credit, retires stale updates and requests release. |
| MetalDevice::pace_metal_layer_inner | gm_pacing_source | K chooses the Metal link, the Core Animation fallback or the layer itself. |
| Pacer::next, orphan and detached | gm_pacing_take, gm_pacing_claim and gm_pacing_join | K prioritizes a fault over a ready drawable, defers a claim and requests a report, a thread probe or a join. |
| Paced::pacing and layer_free | gm_pacing_status | Only a successful detach makes a stopping layer available. A failed detach requires replacement. |

The host locks the slot and lends a GmPacingSlot from the generated
bindings. Pending and orphan tokens identify the single corresponding
host object under this lock. A displaced drawable is released outside
the lock. A deferred claim is released before the result is published
and before waking waiters. Rust still owns native object storage,
condition variables, device lookup, deadlines, the synchronous job
channel, run loop, native delegate and thread operations.

## Checks

Run `./check.sh` here for the differential. It extracts the pinned
methods and compares their 241 observations with the real overlays.
A mock thread controls join failure and finished state. The ordinary
parent check exercises the actual SDK, exception and teardown paths.
The separate changed-reply build enumerates all eleven binding calls.
For each one the control calls the changed code on a separate receiver
or loan and returns the original Rust answer. The corresponding named
assertion must fail. [The mutation sweep](oracle/detach-mutations.tsv)
rejected all 65 changes to gm_detach.lsrk.

After the group check, run `python3 oracle/measure.py` with the same
CARGO_TARGET_DIR. The [paired results](oracle/baseline.csv) include
mutex acquisition, delivery and immediate consumption of 250,000
updates. Each run checks the final callback count and sum of all
serials. The fake clock and absent drawable isolate the handoff from
display timing. The medians were 9.69 ms through K and 6.68 ms in Rust.
Peak process RSS was 2,015,232 bytes and 1,966,080 bytes respectively.

Scaffolding includes 296 Rust oracle lines and 152 Rust adapter lines.
The [parent inventory](../README.md#scaffolding) also counts overlay edits.
