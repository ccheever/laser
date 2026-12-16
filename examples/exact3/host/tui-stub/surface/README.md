# Surface and wire

The surface group owns the two [coverage rows](coverage.csv) in the
[crate plan](../PLAN.md). This is the interface for the port. The
table includes work in progress. Coverage and evidence describe the
tested subset.

| Rust public entry | K entry and state owner |
| --- | --- |
| wire::source_signature | tui_signature scans borrowed Plan tables in order. The caller owns the returned parameter and result IDs. |
| wire::decode_call_args_to_js | tui_args owns decoding, arity, sibling spans, text and exact retry sizes. tui_wire_walk drives argument conversion and root lifetime through VM requests. |
| wire::encode_js_result_to_plan_bytes | tui_wire_walk owns child order, container scope and failure propagation. tui_wire_action checks type and depth. tui_wire_emit writes each canonical extent. The caller receives the bytes only on success. |
| surface_js::install_surface_tui_api | tui_surface_setup and tui_surface_field select VM effects, keys, capacities, opcodes and property order. The VM owns the rooted registry, methods and bound unsubscribe function. |
| surface_js::clear_surface_tui_api | Session removal releases listener metadata and host references. VM root storage belongs to Ibex. |
| surface_js::set_surface_reload_state | tui_surface_step updates generation and staging. A native call snapshots both before coercion. |
| surface_js::dispose_surface_listeners_for_gen | tui_surface_add tags each successful registration. tui_surface_store retains UTF-8 IDs. tui_surface_take and tui_surface_select separate and compact both partitions before VM deletion. |
| surface_js::dispatch_capabilities_changed | tui_surface_dispatch selects the capabilities array, snapshots length and orders listener calls and exception logging. |
| surface_js::dispatch_surfaces_changed | tui_surface_dispatch routes each geometry through the resize map in input order. |
| surface_js::dispatch_surfaces_presented | tui_surface_dispatch routes each acknowledgement through the presented map in input order. |

The native presentation methods use tui_surface_mount and tui_frame
for saturation, parsing and validation. tui_surface_step decides
staging, submission and wake. Terminal owns committed pixels, geometry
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
* `./check.sh mutate` runs kmutate on the six modules. Pass one or
  more basenames without extensions to select a subset.
* `./check.sh bench` writes raw elapsed nanoseconds and peak RSS bytes
  for nine triplets of 200,000 source queries to bench.csv.

The six source names in [order](order) match the lead's fixed list.
The group refreshes the terminal image and surface providers locally.
The parent vendor check needs the same refresh. See [NOTES](NOTES.md).
See [research](research.md) for traced paths and remaining limitations.

## Accounting

The six production files contain 522 lines of K. Exclude all vendor
copies and scaffolding from ported lines. The group has 1,154 lines
of Rust harness and benchmark code, 290 lines of Python drivers,
884 lines of Rust and Python adapter code, and 430 lines of K test
helpers. The driver also uses the parent sandbox, harvest, audit,
fixture and source assembly helpers. Generated bindings stay in scratch.
The stock oracle can be reproduced by the default command. The first
part of its output must equal [the vectors](oracle/vectors.txt).
The extra live VM traces are compared byte for byte with the adapted
run. The VM, terminal provider, diagnostic formatting, thread-local
context, loan allocation and bindings still involve Rust.
