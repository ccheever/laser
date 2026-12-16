# Drawing group

The interface follows [the web plan](../PLAN.md). The table lists the interface.
[Coverage](coverage.csv) records the verified subset. No K borrow survives a call.
The caller owns immutable Contract facts, input bytes and space for results.
K owns draft storage, validation and the published length. Discard scratch on
negative length and retry with more space only on −1. A separate status word
distinguishes a domain diagnostic from a successful byte result.

| Rust item | K counterpart | State and publication |
|---|---|---|
| drawing_layout::SECTION | WEB_DRAW_SECTION | Static UTF-8 bytes |
| Writer::{Number,Text,Boolean,List,Record} | bits 0 through 4 | Layout collects the set |
| Writer::arguments, Writer::emit | web_draw_arguments, web_draw_writers | Ordered names and JS bytes |
| Layout | WebLayout and WebDrawingShape | Checked descriptor owned by the surface table |
| Layout::from_contract, Layout::selected | web_layout_from_contract, web_draw_select_calls | Contract compiles, K reads checked signatures and checks repeated calls |
| Layout::rust | web_layout_rust | K owns declaration bytes and seal |
| Layout::verify | web_draw_verify | First field difference or identifier refusal |
| Layout::writers, fixed_input_bytes, javascript | web_draw_layout_info, web_draw_javascript | Layout owns frame size and write order |
| drawing_module::Module { bytes, pixels }, check | web_draw_module | Served bytes and mode admitted together |
| drawing::WRAPPER | WEB_DRAW_WRAPPER | Static stylesheet |
| Transport::{Worker,PageTrial} | u8 0, 1 | Publication chooses transport |
| Drawings, Drawings::read | WebDrawings, web_draw_manifest_names, web_draw_manifest_row, web_draw_request, web_draw_path, web_draw_file, web_draw_publish_input, web_drawing_publish (web_drawing_emit) | K reads the manifest, checks component containment, owns file requests, sorted rows, carrier and address, and inserts into the inputs and assets maps. Host resolves and reads files |
| Drawings::enabled, any_surface, can_share_data | web_draw_enabled, web_draw_any_surface, web_draw_can_share_data | Immutable surface facts |
| Drawings::on_route, admits | web_draw_on_route, web_draw_admits | Regions supplies inclusion, K selects surfaces |
| codes, children | web_draw_codes, web_draw_scope, web_draw_children | K orders expressions and emits canvas, census owns expression effects, world owns fallback |
| runtime, turn | web_draw_runtime, web_draw_turn | K selects and replaces hooks and reports the first error |

## Calls and owners

The byte interface takes little-endian lengths. Each checked argument has a
one-byte SurfaceType tag followed by its fields. See
[the wire encoder](oracle/adapter/wire.rs). Layout operations 0, 1 and 2
write the descriptor, Rust declarations and JS respectively. The three
metadata cells hold outcome, fixed input size and writer bits. K accepts a
validated core Wasm module and publishes stripped bytes and the pixel flag.
General validation still runs in Rust. Never treat this reader as a
standalone validator of arbitrary WebAssembly.

Selection takes a table of all surface calls and a sequence of framed
names. Each call contains a framed name, a named-mode byte, a u32 argument
count, a signature-presence byte and a framed checked signature. K filters
calls, checks named and missing arguments, keeps the first matching call
and orders layouts by name. The manifest arrives as `serde_json::to_vec`
of the caller's Value (the json-value seam). web_draw_manifest_names
answers its framed keys in document order and info[0] = 1 for an
object; web_draw_manifest_row projects one row (a sequence of framed
field names followed by 0 for other values, 1 for a framed string or 2
for a little-endian u64, handed to web_draw_manifest). K selects the path
and page facts and rejects the obsolete arguments field in the original
order. After the
host resolves a path, pass the app and resolved file to web_draw_path
as sequences of u32-length-prefixed component bytes. K compares whole
components and sets bit 1 for an allowed path. The host checks file
capacity, derives the provenance key and issues the requested reads.
Frame counts and file sizes stop at u32::MAX. Node sites use u64 in
both web_draw_scope and web_draw_children.

For each selected drawer, start a private four-word job with nonzero epoch,
zero-based slot and two zero words. The owner must use a distinct live
epoch per publication in an asynchronous host. The test bridge runs each
job synchronously and never shares the reply channel across publications.
Event 0 polls, 1 consumes a WebCompletion, and 2 cancels. WebRequest,
WebCompletion and WebProgress use the field order in the web types file.
Resolve and read each spend one credit when issued. Keep the resolved
path across a read retry. On a short diagnostic, reuse the completion.
Release buffers with the enclosing attempt, including on failure or
cancellation. The host keeps no descriptor open across a poll.

Each carrier input row has three length-prefixed byte strings (name,
checked arguments and served module) and one pixel byte. The result holds
the carrier URL, concatenated framed names, then asset path and content
pairs. web_drawing_publish takes the same rows and the caller's assets
map as a flat list (shared/file_map.lsrk, the publication-files seam) and
answers the URL, the names and the whole map after K's inserts;
web_draw_publish_input does the same for one drawer module in `inputs`.
The adapter converts with shared/adapter/file_map.rs. Rust still owns
plan traversal, Contract compilation, source-map
access, host diagnostic conversion, region selection, census callbacks
and world fallback. K retains no cross-call loan. The
test bridge evaluates K once for the WRAPPER constant and compares it
with the original declaration. See [research](research.md) for limits and missed cases.

## Reproduction

Use the environment in PORTING.md, including RUST_TREE, K_PIN and
EXACT3_PIN. Run ./check.sh for the full check. It rebuilds the Rust
oracle offline from the locked tree, verifies the saved data, replays
the Rust case inputs, runs mutations and exercises the linked web crate
and exact-web-bake. It records failing suites and exits nonzero on
failure. Linux test subprocesses use the web group's offline runner.
The fixture files stay Rust. The compiler builds drawer.rs and its
map-body.rs against generated declarations. K checks the resulting Wasm.

| Command | Scope |
|---|---|
| ./check.sh k | K-only Lean builds and three-arm replay of committed vectors |
| ./check.sh vectors | Regenerate in scratch, compare committed data, run K, wasm32 and generated native pairs |
| ./check.sh harvest | Explicitly replace committed vectors from Rust |
| ./check.sh cases | Capture Rust test calls and replay distinct inputs on all builds |
| ./check.sh seeds | Replay targeted K edits against their test subsets |
| ./check.sh audit | Run kmutate on each production file |
| ./check.sh focused | Trace drawing, skip each K entry once and run the dependent |
| ./check.sh linked | Add the full web suite, split by Cargo target |
| ./check.sh bench | Seven paired samples of 500 viewport turns on mutation.js |

Vectors mode also compares one million generated manifests (keys and
every row against serde's as_object, get, as_str and as_u64), one million
inserts into random flat maps and one million asset publications into
random held maps. The full run also measures one million edited signatures against the
Rust verifier. It records disagreements separately from the strict
generated comparisons in vectors mode. Differences in refusal text
fail the full run. For linked tests the check requires a failing skip
trial for every observed K entry. It rejects any failure name absent
from the stock control and requires all suites to pass for rung 3.

The handwritten adapter has 453 Rust lines including the wire encoder.
The remaining oracle and benchmark programs have 1,870 lines of Rust,
Python and JavaScript. These totals exclude generated bindings, vectors,
K tests, shell entry point and logs. None counts as ported Rust.

See [open parity checks](repro/README.md) for three separately reproducible
failures. The group has 1,987 production K lines, excluding base imports
and tests. The 14 files in [order](order) form one unit.
