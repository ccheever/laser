# Drawing group

The interface follows [the web plan](../PLAN.md). This table defines the target.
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
| Layout::from_contract, Layout::selected | web_layout_from_contract, web_draw_selected | Contract compiles, K reads checked signatures and checks repeated calls |
| Layout::rust | web_layout_rust | K owns declaration bytes and seal |
| Layout::verify | web_draw_verify | First field difference or identifier refusal |
| Layout::writers, fixed_input_bytes, javascript | web_draw_layout_info, web_draw_javascript | Layout owns frame size and write order |
| drawing_module::Module { bytes, pixels }, check | web_draw_module | Served bytes and mode admitted together |
| drawing::WRAPPER | WEB_DRAW_WRAPPER | Static stylesheet |
| Transport::{Worker,PageTrial} | u8 0, 1 | Publication chooses transport |
| Drawings, Drawings::read | WebDrawings, web_drawing_emit | Draw owns sorted drawer rows, carrier, address and asset deltas. Host resolves and reads files |
| Drawings::enabled, any_surface, can_share_data | web_draw_enabled, web_draw_any_surface, web_draw_can_share_data | Immutable surface facts |
| Drawings::on_route, admits | web_draw_on_route, web_draw_admits | Regions supplies inclusion, K selects surfaces |
| codes, children | web_draw_codes, web_draw_children | K orders expressions and emits canvas, census owns expression effects, world owns fallback |
| runtime, turn | web_draw_runtime, web_draw_turn | K selects and replaces hooks and reports the first error |

The test-only drawer and map body stay Rust. The host compiles them against
generated declarations. The benchmark workload is replacement of all four
hooks in mutation.js with viewport enabled, comparing exact output and
recording alternating raw wall times and peak process RSS for optimized builds.

Run `./check.sh` with the environment from PORTING.md, including RUST_TREE.
Use `./check.sh k` for K-only builds and replay, and `./check.sh bench` for
paired samples. The private Rust oracle compiles the original hook and event
bodies verbatim from the pin and links the public web crate. The oracle
checks committed vectors, with regeneration explicit in `./check.sh harvest`.
The first slice has 100 Rust oracle and benchmark lines and zero adapter lines.
