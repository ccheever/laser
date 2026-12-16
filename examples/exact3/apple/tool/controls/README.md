# Apple tool controls

The integration branch already supplies the four K files in [order](order).
This group follows the hook ABI in [PLAN](../PLAN.md). The original tests
remain Rust. See [coverage](coverage.csv) for the six assigned paths.

| Rust item | K counterpart | Ownership |
| --- | --- | --- |
| SwiftHooks::emit_textarea_type | at_emit_textarea_type | The caller lends growing_textarea. K selects the class and appends the entire declaration. |
| SwiftHooks::emit_control_hooks | at_emit_control_hooks | K uses select_control, captured_shown, canvas_field_events and date_picker in order to choose the delivery path and append optional declarations. |
| GESTURE_BRIDGE_C_HEADER | AT_GESTURE_BRIDGE_C_HEADER via at_gesture_bridge_c_header | K owns the immutable bytes. The adapter may materialize this Rust constant at build time. |
| is_gesture_commit | at_is_gesture_commit | K classifies the Format 7 event byte. No retained state. |
| plan_uses_gesture_commits | at_plan_uses_gesture_commits and at_plan_table_uses_gesture_commits | The producer lends event bytes or a validated handler table and storage. K scans until the first match. |
| emit_pan | at_emit_pan | K selects the layout branch and writes the complete Swift function. |

The build job owns the destination and lifetime. Each writer takes start
and a mutable byte window. K checks the entire fragment before the first
write and returns the new end as i64. A negative end requests that total
capacity without changing any byte. Empty output at zero succeeds. Only
constant ASCII fragments enter the writer. The adapter provides Rust
String storage, projects typed plan events and releases its loans on return.
The selection of input flags, compilation of apps, and UIKit execution
belong to other owners.

## Measurement plan

Use the lead's event-predicate workload. Check the accepted count over
10,000 passes through EventKind::ALL per sample. Discard three warm-ups,
alternate Rust and K order for 21 pairs, compare median paired change
and quartiles, and keep the repeat Rust arm and host allocation counts.
Include the generated binding cost. This measures a single operation.
