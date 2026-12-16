# Apple build distribution

The build owns the job, byte storage, root paths, optional values and
published argument and source lists. Pass option bits separately from byte
loans so an empty file differs from an absent one. K borrows inputs until
the pending operation completes. Each writer owns its exclusive destination
until it returns a length. A negative required length publishes nothing.
The host performs the selected file or child operation once and returns
the original result. A later error does not undo completed file writes.

## Interface and ownership

| Rust item | K counterpart | Owner and result |
| --- | --- | --- |
| auth::C_HEADER, START | at_auth_header, at_auth_start | K owns immutable header and linker root bytes. |
| auth::prepare | at_auth_prepare | Contract owns Manifest::auth. K chooses the callback, header and host source after that lookup. |
| auth::hooks | at_auth_hooks | K owns the template, escaped literal and substitution. Build adopts Swift bytes. |
| auth::link | at_auth_link | K selects the archive, framework and ordered linker roots. Build retains argv. |
| delivery::C_HEADER | at_delivery_header | K owns the immutable declarations. |
| delivery::prepare | at_delivery_prepare | K selects file checks, errors, header and host, and serializes validated fields. Delivery owns signed bootstrap validation with a wall clock. |
| delivery::hooks | at_delivery_hooks | K returns the shared None, View, Origin or Account tag. |
| delivery::stage_bundle_assets | at_delivery_stage_bundle_assets | K sequences metadata, plan, launch rows and carrier copy. Loader owns launch encoding. |
| delivery::write_bundle | at_delivery_write_bundle | K requests the carrier read and selects the launch plan or origin envelope. |
| delivery::record | at_delivery_record | K owns SHA-256, replacement, sorted asset map, JSON and metadata write order. |
| delivery::link | at_delivery_link | K chooses whether to append an archive. |
| delivery::target_archive | at_delivery_target_archive | K selects the delivery unit for the supplied target. |
| delivery::build_archive | at_delivery_build_archive | K selects the target directory, package, library, arguments and artifact. Catalogue owns device wrapper and command execution. |

These are the intended boundaries. See coverage.csv for implemented evidence.
Rust test helpers remain in the reference. The first measurement will pair
optimized Rust and native K on identical asset maps, alternating order and
checking output bytes before timing. Report raw elapsed samples and memory
without a speed gate.
