# Frame implementation order

The lead reserved frame in 039a9db75 after checking the coordinator's
tree. The job owns one solver instance. A child question suspends it.
The API keeps the typed tree view, spaces and fragment lists. The frame
keeps only the suspended question, owned handles and numeric progress.

| Rust surface | K operation | Responsibility |
|---|---|---|
| position_next, ask_positioned | gd_frame_next, gd_frame_contain, gd_frame_ask | Choose direct or forwarded entries, establish the containing block, request intrinsic or final child answers. |
| place_child, publish | gd_frame_flow, gd_frame_publish | Choose the shared first or last baseline, compute offsets and the scroll span, transfer the root to the release phase. |
| GridFrame construction and registry | gd_frame_new, gd_register_grid, gd_register_measured_grid | Choose child walk and initialize a fresh phase. |
| advance and step | gd_frame_step | Resume the outstanding operation, charge before work, delegate to the active group and select yield, question, refusal or answer. |
| collect and record_contribution | gd_frame_collect, gd_frame_contribution | Retain measurements and inline revisions until their consumer accepts them. |
| record_layout, place_fragment_with | gd_frame_record, gd_frame_forward | Queue an owned child, project overflow, process forwarded descendants and transfer each hold once. |
| Drop and pool hooks | gd_frame_drop, gd_prepare_grid_frame_for_pool | Retire only untransferred holds. Allow reuse only after the frame is empty. |

## Frame loans and evidence

The job owns the frame between calls. Each charged step in K chooses a
request, including resumption of a pending child. An exhausted budget
preserves the state. The adapter projects the selected phase and the
typed payload into the job. A failed child operation returns at the
call site, before a later transition can publish anything. API refusal
and an unexpected answer have different paths. The latter violates the
job protocol and traps as it did in the Rust solver.

K owns cursor bounds, retry decisions, row reuse, the order of forward
and release, slot claims and the shared distance tables. The K queue
keeps a half-open unread range and a separate table per baseline group.
The physical backing is borrowed. Rust performs typed API calls, lends
the storage for layout values, executes reserve and retire requests and
holds the job's pending value across yields. The adapter includes the
Rust registry, trait implementation, module and payload declarations.
It replaces both source files wholesale in the scratch tree. Its line
count is excluded from the implementation total.

| State or operation | K decision | Typed operation |
|---|---|---|
| Job and budget | gd_frame_charge, gd_frame_transition | Commit remaining and spent units and the chosen enum payload |
| Repeat and axis passes | gd_frame_start, gd_frame_axis, gd_frame_finish_axis, gd_frame_pass | Request placement, sizing, an intrinsic pair or a layout |
| Child contribution | gd_frame_measure, gd_frame_question, gd_frame_reuse, gd_frame_keep | Ask the registry, retain the answer or release a displaced hold |
| Ratio review | gd_frame_review, gd_frame_revision | Update the cached contribution on a changed pass |
| Layout storage | gd_frame_slot, gd_frame_store, gd_frame_shared | Lend item slots and distance words |
| Forwarded entries | gd_frame_queue, gd_frame_capacity, gd_frame_forward | Move one layout entry into or out of the returned slot |
| Publication | gd_frame_fragment, gd_frame_publish, gd_frame_after_publish | Transfer children to the arena and drain retained references |

Run `./frame/check.sh` at the crate root. It harvests the direct solver
cases, including ignored cases, and compares projected answers on three
builds and Wasm. The trace records the actual branch under the Rust
budget, the phase stored after successful calls, and the observable
contribution and baseline values. It collapses duplicate witnesses.
The additional seeded sequences compare combined FIFO and maximum
updates against a Rust deque and ordered map. The full joined run
checks the unmodified test binaries with their original call order.
Run `./frame/check.sh bench` for the 16-child flow and positioned cases.
