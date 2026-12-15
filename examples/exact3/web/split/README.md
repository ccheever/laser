# Web data split

This group produces candidate route modules, runtime, import map and document
edits for regions. Projection supplies immutable document ranges. Census
keeps selector and admission facts and commits the accepted region result.
The caller owns input bytes, output capacity and the published files. Split
owns transient tables and their cleanup. Each call is synchronous. A byte
writer returns a length, -1 on insufficient space, -2 for malformed text or
-3 for invalid arguments. A failed call publishes nothing.

## Interface at the Rust pin

| Rust item under web/src/regions | K counterpart | State owner |
|---|---|---|
| data_split::admitted, shares | web_split_admitted | Split counts matching authored routes and static documents over plan facts |
| data_split::tab_panel_active_expr | web_split_tab | Split writes the gate over a resolved item and panel |
| data_split::split | web_regions_data_split | Split groups activations and assembles module, integrity and entry deltas for regions |
| data_split::runtime, boot, route_module, chain | web_split_runtime, web_split_boot, web_split_module, web_split_chain | Split chooses exact browser bytes and ancestor order |
| data_library::LIBRARY | WEB_SPLIT_LIBRARY | Split owns the immutable name |
| data_library::Use (at, write, destructures and call context) | WebSplitUse | Split owns resolved reference sites |
| data_library::Statement (start, end, names, hoisted, live) | WebSplitStatement | Split owns declaration spans and flags |
| data_library::Dispatch (test, callee, at) | WebSplitDispatch | Split indexes conditional calls |
| data_library::Activation (source, statements, bound, globals, dispatches, symbols), read | web_split_read | Split borrows source and owns analysis tables |
| Activation::text, uses_in | web_split_text, web_split_uses_in | Borrowed spans over the current activation |
| data_library::share | web_regions_data_library | Split intersects movable declarations and emits per-route handles |
| data_library::through, accessor, splice | web_split_through, web_split_accessor, web_split_splice | Split orders edits and owns replacement bytes |
| data_arms::ARM_EXPORT, ARM_BYTES | WEB_SPLIT_ARM_EXPORT, WEB_SPLIT_ARM_BYTES | Split owns the export spelling and byte threshold |
| data_arms::route_test, frame | web_split_route_test, web_split_frame | Split follows plan references and validates the selection |
| data_arms::split, reach | web_split_arms, web_split_reach | Split owns reachability, movement, stubs and deferred turn code |
| test-only armed, statement_texts, seeded and both test files | Rust oracle | The unchanged tests own their assertions and fault seeds |

This table specifies the intended interface. See coverage.csv for implemented
items. At the interface checkpoint Rust owns all bodies. No scaffolding yet.

## Reproduction

Run `./check.sh` with the lane environment and RUST_TREE set to the Exact3
reference. The bench mode measures paired optimized runtime assembly with
and without a shared library, including allocation and output checks.
