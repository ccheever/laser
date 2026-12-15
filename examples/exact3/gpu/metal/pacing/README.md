# Display link and pending update

| Rust | K | Ownership |
|---|---|---|
| validate_latency and ffi::link::frame_rate | gm_pacing_latency and gm_pacing_rate | K validates latency and supplies the three native range fields. |
| Shared::begin_update, deliver, put_back, pause, resume and retire | gm_pacing_step | One transition per lock acquisition. K assigns serials, chooses the pending owner, resets idle credit, rejects stale updates and requests notify or release. |
| Pacer and LinkThread | native effects | Rust retains the drawable, condition variable, claim, delegate, run loop and thread. Device lookup and detach still use Rust. |

Run ./check.sh for the differential replay. Run the parent check for
real callback, exception, resize, teardown and painter tests.

Scaffolding includes 155 Rust oracle lines and 41 Rust adapter lines.
The [parent inventory](../README.md#scaffolding) also counts overlay edits.
