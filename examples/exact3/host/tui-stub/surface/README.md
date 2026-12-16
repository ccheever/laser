# Surface and wire

The surface group owns the two [coverage rows](coverage.csv) in the
[crate plan](../PLAN.md). This is the interface for the port. The
table includes work in progress. Coverage and evidence describe the
tested subset.

| Rust public entry | K entry and state owner |
| --- | --- |
| wire::source_signature | TuiWire.source records SourceSignature and TuiText rows. tui_signature scans the projected Plan tables in order. The caller owns the returned parameter and result IDs. |
| wire::decode_call_args_to_js | tui_args owns decoding, arity, sibling spans, text and exact retry sizes. TuiWire.load stores typed nodes for small calls. tui_args_piece reads wide calls one field at a time. TuiWire.advance runs tui_wire_walk with ValueTraversal and RootFrame stacks. |
| wire::encode_js_result_to_plan_bytes | tui_wire_walk owns child order, container scope and failure propagation. tui_wire_action checks type and depth. tui_wire_emit writes each canonical extent. TuiWire buffers each extent and requests properties. Rust assembles the final Vec. tui_wire_message renders diagnostics with the Plan formatter. The caller receives the bytes only on success. |
| surface_js::install_surface_tui_api | tui_surface_setup and tui_surface_field select VM effects, keys, capacities, opcodes and property order. The VM owns the rooted registry, methods and bound unsubscribe function. |
| surface_js::clear_surface_tui_api | TuiRegistry.close clears all K arenas before the host drops its references. VM root storage belongs to Ibex. |
| surface_js::set_surface_reload_state | TuiRegistry.publish updates generation and staging. A native call snapshots both before coercion. |
| surface_js::dispose_surface_listeners_for_gen | tui_surface_add tags each successful registration. tui_surface_store validates UTF-8 IDs. TuiRegistry retains listener and text arenas. tui_surface_take partitions their projection. tui_surface_select prepares the VM deletions and TuiRegistry.retain compacts the live rows. |
| surface_js::dispatch_capabilities_changed | TuiRegistry.route selects the callback. tui_surface_dispatch selects the capabilities array, snapshots length and orders listener calls and exception logging. |
| surface_js::dispatch_surfaces_changed | tui_surface_dispatch routes each geometry through the resize map in input order. |
| surface_js::dispatch_surfaces_presented | tui_surface_dispatch routes each acknowledgement through the presented map in input order. |

The native presentation methods use tui_surface_mount and tui_frame
for saturation, parsing and validation. tui_surface_step decides
staging, submission and wake. tui_surface_unsubscribe selects the key operation and saturates the listener index. Terminal owns committed pixels, geometry
and acknowledgements. The VM performs heap operations, GC, coercion,
JS calls and exception inspection. The host supplies synchronous
storage loans and retains VM roots across calls.

## Reproduction

Run `./check.sh` here with the lane environment or the compiler, cache,
Cargo target and RUST_TREE variables described in PORTING.md. The driver
uses the parent sandbox helper to build a private exact-tui-stub under
CARGO_TARGET_DIR. It verifies all vendors, builds a Lean archive,
replays the committed vectors on three native arms and Wasm, checks
stock and adapted observations, runs the unchanged default tests,
audits calls and challenges each module. It writes [evidence](evidence.json)
only after every stage succeeds. Run one Cargo check at a time in this
target directory because the parent uses the same sandbox.

* `./check.sh k` builds and replays without a Rust tree.
* `./check.sh replay` runs the three native arms. This is also the
  nested step when the parent driver sources this check.
* `./check.sh quick` exercises the wire tests and 4,096 generated
  cases per category. It leaves the full evidence unchanged.
* `./check.sh mutate` runs kmutate on the production modules. Pass one or
  more basenames without extensions to select a subset.
* `./check.sh bench` writes raw elapsed nanoseconds and peak RSS bytes
  for nine triplets of 200,000 source queries to bench.csv.

The six source names in [order](order) match the lead's fixed list.
The installer builds storage/registry.lsrk and storage/transport.lsrk
with the generated TuiRegistry and TuiWire host APIs. It builds
storage/messages.lsrk with the unchanged Plan formatting providers.
These archives need nm and objcopy or llvm-objcopy to isolate duplicate exports.
The sibling tests import shared modules
directly. The native owner build joins the same modules in scratch
because the compiler accepts only declaration siblings for that build.
The lead now provides the same terminal files. K snapshots Ibex
buffer contents before option reads can reenter JS. SurfaceBytes
records the byte count and format for terminal transfer. The host
creates the Arc required by SurfaceStore. K routes the installed
wake callback, records temporary callback roots and prepares each
CapturedLogs entry. Ibex renders exception stacks and the external
mutex orders the final appends. See [NOTES](NOTES.md).
See [research](research.md) for traced paths and remaining limitations.

## Boundaries and audit

Small calls use the contiguous projection. For inputs over 64 KiB the
adapter lends a window starting at each tag. Plan permits a single
count of at most 64 MiB, so five more bytes cover the tag and count.
K checks the field and the remaining nesting budget. Rust stores the
absolute byte offsets and sibling boundaries. The same generated
million inputs exercise both decoders. K sends wide reply string
headers separately and drains each page before the next write.
No result Vec escapes after an error.

Listener, frame and signature tables use bounded loans. The adapter
groups listener pages, including fragments of a single ID, and retains
the K rows through cancellation. A scratch observer compares live row
and byte counts against Rust through generation disposal. Floating
NaNs here are inputs or rejected values. The checks compare acceptance
and the resulting integer or error. Finite encoded numbers, including
signed zero, are checked bit for bit.

The full check verifies each recorded mutation input and harness
digest. Use `./check.sh mutate frames` to refresh that sample after an
edit. The fast stage runs just the focused native replay. Survivors
also face Wasm. See [the audit response](AUDIT-RESPONSE.md).

## Accounting

The nine production files contain 1,065 lines of K. Exclude all vendor
copies and scaffolding from ported lines. The group has 1,493 lines
of Rust harness and benchmark code, 923 lines of Python drivers,
1,352 lines of Rust and Python adapter code, and 720 lines of K test
helpers in .lsrk files. The extra bounded challenges use three
separate -limits.txt files. The driver also uses the parent sandbox, harvest, audit,
fixture and source assembly helpers. Generated bindings stay in scratch.
