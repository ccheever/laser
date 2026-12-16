# Surface, window and host layer

| Rust | K | Ownership |
|---|---|---|
| MetalDevice::check_extent and check_present_texture | gm_surfaces_extent and gm_surfaces_present | K selects limits, suspended layers, format identity and RGBA conversion. |
| Surface attachment and lookup | gm_layers_edit and gm_layers_find | K owns the ordered key prefix, including detach and replacement. |
| Mutable configuration and source selection | gm_surface_open, gm_surface_show, gm_surface_resize, gm_surface_drawable, gm_surface_fits and gm_surface_missing | K stores the configuration and resolves held and supplied drawable precedence. |
| MetalSurface::visible and acquire | gm_surface_visible and gm_surface_observe | K decides stale layer, retry, mismatch budget, reset and texture admission. The host returns a retired loan and calls SDK properties. |
| Session::unseen | gm_surfaces_unseen | K orders window server, console and sleep outcomes. |
| DeviceThread::claim and Drop | gm_surfaces_claim | K owns reservation count and exclusivity. Rust provides TLS, the main-thread probe and Rc lifetime. |

The unmodified window host, layer reconfiguration, presentation and
snapshot code still needs the Apple runtime and frame queue. Run
./check.sh for differential replay and the parent check for integration.

Scaffolding includes 234 Rust oracle lines and 23 Rust adapter lines.
The [parent inventory](../README.md#scaffolding) also counts overlay edits.
