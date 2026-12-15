# Apple native packages

This group owns the native_views modules in apple/tool. The table names
the target interfaces. See coverage.csv for implemented behavior. Shared
records and job identity follow ../PLAN.md. The build owns the package
and byte stores, including all surviving outputs. Each call borrows inputs
and exclusively edits its own staging window. Release failed staging
before retry and publish only a successful prefix.

| Rust interface (relative to build::native_views) | K interface | Owner |
| --- | --- | --- |
| NATIVE_VIEW_HOOKS | at_packages_fragment | immutable Swift bytes |
| discover_swift_sources, walk_swift | at_discover_swift_sources | traversal owns seen paths and sorted source indices, host supplies filesystem observations |
| select | at_packages_select | iOS build owns admission refusal |
| calls::{WORKER, HEADER, HOST, VIEW_ONLY_ACK, pump} | at_packages_fragment, at_packages_pump | immutable fragments, links writer owns composition |
| calls::Operation {key,module,name,grants}, registry | AtOperation, at_packages_registry | registration job owns ordered operations and commands |
| calls::{input,encode,adapter}, views::emit | at_packages_input, at_packages_encode, at_packages_adapter, at_packages_views | provider owns schema, byte layouts and generated bindings |
| local::Packages including legacy, legacy_root, purposes, routes, callbacks, views, calls | AtPackages | build retains provider, receipt, graph, lock and text handles |
| local::{has_calls,has_views} | at_packages_has_local | plan owns package strings |
| local::{macos,resolve} | at_macos, at_packages_resolve | resolution owns selected package rows and first error |
| local::Build {out,cache,resources,sdk,sdk_name,triple,clipboard} | AtPackageBuild | build lends inputs through compile completion |
| Packages::{selected,local_views,can_reuse_host} | at_packages_selected, at_packages_local_views, at_packages_can_reuse | package owns lists and flags |
| Packages::{attach,attach_development} | at_packages_attach | build owns source list, Swift jobs and link arguments |
| Packages::{url_schemes,route_source} | at_packages_url_schemes, at_packages_route_source | package owns ordered routes and callbacks, writer owns registration and host windows |
| sdk::{entries,Graph}, Graph::{select,frameworks,link,build} | at_packages_entries, AtGraph, at_packages_sdk_select, at_packages_frameworks, at_packages_link, at_packages_sdk_build | SDK job owns sorted maps, staging and command arguments |
| frameworks::embed, sign_frameworks (re-exported) | at_packages_embed, at_sign_frameworks | staging owns inspected images, signing job owns next command |
| reuse::{cache_flags,sdk_directory,clock_object,host_object} | at_packages_cache_flags, at_packages_sdk_directory, at_packages_clock_object, at_host_object | compile job owns arguments, interface copies and object paths |

Run ./check.sh with the lane environment and RUST_TREE set to the
pinned Rust tree. Run ./check.sh bench for the paired baseline.
