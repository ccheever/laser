# Surface, window and host layer

| Rust | K | Ownership |
|---|---|---|
| MetalDevice::check_extent and check_present_texture | gm_surfaces_extent and gm_surfaces_present | K selects limits, suspended layers, format identity and RGBA conversion. |
| MetalSurface::visible and acquire | gm_surfaces_visible and gm_surfaces_acquire | K decides stale layer, retry, mismatch budget, reset and texture admission. The host returns a retired loan and calls SDK properties. |
| Session::unseen | gm_surfaces_unseen | K orders window server, console and sleep outcomes. |
| DeviceThread::claim and Drop | gm_surfaces_claim | K owns reservation count and exclusivity. Rust provides TLS, the main-thread probe and Rc lifetime. |

The unmodified window host, layer reconfiguration, presentation and
snapshot code still needs the Apple runtime and frame queue. Run
./check.sh for differential replay and the parent check for integration.

Scaffolding includes 234 Rust oracle lines and 23 Rust adapter lines.
The [parent inventory](../README.md#scaffolding) also counts overlay edits.
