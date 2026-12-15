# MetalDevice frame queue

| Rust | K | Ownership |
|---|---|---|
| MetalCounters | gm_counts_add, gm_counts_since | K owns all debug counter fields and computes the per-submit delta. |
| MetalDevice.layers | gm_layers_edit, gm_layers_find, gm_layers_clear | K selects and orders attached keys. Rust retains the surface at each live position. |
| MetalDevice::preflight and FrameScan | gm_queue_scan | K accumulates creation, destruction, work and pipeline flags. K selects pass recording, presentation position and ordered refusal codes. Rust lends command fields, transient validation and native texture lookup. |
| MetalDevice::run | gm_queue_serial | K authorizes serial publication after reaping against loss, flight depth and overflow. |
| has_pending_work and poll_deadline | gm_queue_deadline | K owns the first due time and reuse until poll. Rust supplies host time, feedback, queue loans and the executor cell. |

Run ./check.sh for differential replay and the parent check for the
original suites. Encoding, completion, callback, recovery and storage
lifetime still require the Rust graph and Metal runtime.

Scaffolding includes 309 Rust oracle lines and 150 Rust adapter lines.
The [parent inventory](../README.md#scaffolding) also counts overlay edits.
