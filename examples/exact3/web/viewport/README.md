# Viewport group

The group implements browser program generation. The publication owner lends
one plan generation and retains all input handles. Windows supplies membership
and containment, bindings and shapes supply dependencies, expressions supply
printed values, plan analysis supplies read facts and style supplies declarations.
The group owns the decisions below. Each call discards its scratch state on
return and transfers only successful bytes or a diagnostic to its caller.
The browser executes the resulting JS and CSS. Shipping Rust stays in place.

## Interface and ownership plan

Names in the second column have the prefix `web_viewport_` unless capitalized.
The table specifies the intended interface. See coverage.csv for progress.

| Rust item | K counterpart | State |
|---|---|---|
| viewport_list::enabled, retained | enabled, retained | Borrow platform and region/window facts |
| TOP, STABLE_CURSOR | WEB_VIEWPORT_TOP, WEB_VIEWPORT_STABLE_CURSOR | Immutable program bytes |
| region | region | Build computation and call, census interns flat functions |
| dom, finish, preserve, adopt_rows | list_emit | Own ordered edits, hook refusals, adoption and journal program |
| viewport_topology::Field and six variants, named, read, valid | field, topology_emit | Field tags in declaration order, immutable reads and predicates |
| Watches, new, is_empty, install, close, refresh | watches, topology_emit | Ordered set as a mask, own browser listener lifetimes in JS |
| viewport_comparison, paint_guard | comparison, paint_guard | Own operator selection, difference tests and reveal script |
| viewport_rows::viewport_admit | admit | First rejected declaration and diagnostic, wall clock facts from timers |
| preserve_viewport_rows | restore | Retain original declaration by name across successful specialization |
| platform_row | row | Own shape, keys, validation and gate rendering |
| platform_wire | wire | Own replay, sampling, transactional edits, delivery and retirement |
| viewport_pointer::declared | declared | Borrow resource shape and source |
| Sheet, css, marks, binding, style | pointer_emit, membership | Own ordered CSS, marked sites, bindings and site/style pairs |
| lower | lower | Own pointer choices, passive arm moves and bake decisions, return plan deltas |
| subscriber | subscriber | Own keyword selection, fallback and subscription program |
| tests/support/repeated::app, reply, trace | Rust fixtures | Test owns files, response and engine trace |

## Checks and workload

Source the port environment, set RUST_TREE to the pinned Rust workspace and
run `./check.sh`. Build products go under CARGO_TARGET_DIR. For `./check.sh bench`
compare optimized field lookup on the same shuffled known and unknown names.
Alternate Rust/K order by pair, compare checksums, retain raw times, measure
Rust against itself for noise and report the median paired difference with
a bootstrap interval. Charge the borrowed name bytes equally. This section
alone cannot establish parity for publication. No switch without integrated
evidence.
