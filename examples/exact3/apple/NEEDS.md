# Provider interfaces used by Apple

The table lists the owner of each remaining provider boundary, the K operation Apple needs and the affected Rust paths. Numbers in parentheses are whole-file line counts at fa6a2bcc. Totals overlap across requests. A test listed beside a consumer needs that path for full replay. The completed controller, link registry and revision reader have been removed from the waiting list.

## Existing K consumers

Apple uses the vendored plan decoder, product and style helpers, location operations and the numbered base snapshot. The gesture group vendors motion. The [session clients](oracle/session_providers.py) use the canonical Markdown and plan-observation sources under [session/vendor](session/vendor). These cover selected wire and codec inputs. They do not replace the live VM, Core Foundation or platform handles. The [shared modules](EXPORTS.md) carry provider loans without copying provider declarations.

The text bucket still calls the Rust RandomState provider for a keyed
hash. The window slot decision is in K. The canvas worker's local token
identifies its outstanding operation. Only the issuing engine can supply
the actual draw capability used at settlement.

The dependent [image package](images/NOTES.md) also needs a scoped
borrow of the original `Session<CoreEngine>` from the session and loader
owners with the captured callback intact. The image scene owner must
lend `exact_scene_images::Snapshot` from the same producer that supplied
the table walk. A target ID alone cannot recover either value. These
requests share the existing loader and scene boundaries. Image package
lines are outside this ledger.

## Requests by owning crate

| Owner | Type or interface | K operation still needed | Waiting paths and Rust lines | Total |
| --- | --- | --- | --- | ---: |
| `exact-scene` | `Revision`, `Header`, `Array`, `Acknowledgement` | Lend typed arrays by table and generation through apply, return rejection diagnostics and settle the original acknowledgement once. Create and release independent whole revisions and fixtures. | `apple/canvas/session.rs` (751)<br>`apple/src/lib.rs` (1039)<br>`apple/src/native.rs` (193)<br>`apple/src/snapshot.rs` (805)<br>`apple/src/tests.rs` (909)<br>`apple/src/tier2_text.rs` (864)<br>`apple/src/viewport.rs` (359)<br>`apple/tests/core_product.rs` (165)<br>`apple/tests/ibex_carrier.rs` (580)<br>`apple/tests/layout_env_abi_1245.rs` (354)<br>`apple/tests/native.rs` (146)<br>`apple/tests/window_abi_1212.rs` (379) | 6544 |
| `exact-scene` | `Snapshot`, `Entry`, `PixelGrid`, `Host`, `Target` | Retain a stable owner and an epoch for row, UTF-8, entry and error loans. Expire them on apply or release. Expire the name loan also on the next name request. Expose role from_content and read-only Text, Label, Effect, ClipRect, Slop and PaintOrder spans. Lend typed Sides field values and layouts with their serde rules. K now computes the tier from raw catalogue keys, flags, names and paint order. | `apple/src/lib.rs` (1039)<br>`apple/src/observation.rs` (80)<br>`apple/src/snapshot.rs` (805)<br>`apple/src/tests.rs` (909)<br>`apple/src/window.rs` (1491)<br>`apple/tests/layout_env_abi_1245.rs` (354)<br>`apple/tests/window_abi_1212.rs` (379) | 5057 |
| `exact-loader` | `Loaded`, `Faults` | Lend the live engine, current history and fault state through settle. The loader history functions alone do not supply an Engine instance. | `apple/src/captured_session.rs` (151)<br>`apple/src/core_product.rs` (229)<br>`apple/src/drive.rs` (278)<br>`apple/src/lib.rs` (1039)<br>`apple/src/native.rs` (193)<br>`apple/src/tests.rs` (909)<br>`apple/src/window.rs` (1491)<br>`apple/tests/core_product.rs` (165)<br>`apple/tests/native.rs` (146) | 4601 |
| `exact-scene` | `MeasureRun`, `MeasureParagraph`, `ResolvedStyle`, `Paragraph`, `AxisOffer`, `Measurement`, `Metrics` | Borrow the styled run slab and resolved paragraph, including equality and line metrics, until measurement returns. | `apple/canvas/session.rs` (751)<br>`apple/src/core_product.rs` (229)<br>`apple/src/lib.rs` (1039)<br>`apple/src/mac_text.rs` (213)<br>`apple/src/text.rs` (253)<br>`apple/src/window.rs` (1491)<br>`apple/src/window/launch.rs` (61) | 4037 |
| `exact-engine-api` | `Viewport`, `WindowIntent`, `SafeAreaInsets`, `ContentOwnerId`, `OwnerSample`, `LayoutRegions` | Apply the converted update and report the live viewport, including rollback on refusal. The controller request selection and payload are already checked. | `apple/src/lib.rs` (1039)<br>`apple/src/viewport.rs` (359)<br>`apple/src/window.rs` (1491)<br>`apple/tests/layout_env_abi_1245.rs` (354)<br>`apple/tests/window_abi_1212.rs` (379) | 3622 |
| `exact-engine-api` | `Engine`, `Call`, `Reply`, `Engine::Capability` | Lend the original capability through admit, stream delivery, cancellation and settlement. Preserve engine-specific reply authority across worker turns. | `apple/src/app_modules.rs` (411)<br>`apple/src/ibex_carrier.rs` (175)<br>`apple/src/lib.rs` (1039)<br>`apple/src/mac_calls.rs` (382)<br>`apple/src/mac_calls/modules.rs` (106)<br>`apple/src/tests.rs` (909)<br>`apple/tests/ibex_carrier.rs` (580) | 3602 |
| `exact-plan` | `Plan`, `SlotsId`, `Value` | Lend the loaded plan’s slot and type columns and export owned Value results from the observation tape. Keep slot names bound to the same app. | `apple/src/core_product.rs` (229)<br>`apple/src/lib.rs` (1039)<br>`apple/src/settings.rs` (100)<br>`apple/src/settings/tests.rs` (56)<br>`apple/src/window.rs` (1491)<br>`apple/tests/core_product.rs` (165) | 3080 |
| `exact-model` | `CapabilityInfo`, `Ticket`, `Verdict` | Expose the engine’s current generation, session, owner and verdict through the model types reexported by exact-engine-api. An Apple ID orders notices only. | `apple/src/app_modules.rs` (411)<br>`apple/src/drive.rs` (278)<br>`apple/src/lib.rs` (1039)<br>`apple/src/mac_calls.rs` (382)<br>`apple/src/mac_calls/modules.rs` (106)<br>`apple/tests/ibex_carrier.rs` (580) | 2796 |
| `exact-loader` | `Exchange` | Resolve the live issued exchange from the carried handle and ticket. Return the same exchange for delivery or cancellation. | `apple/src/drive.rs` (278)<br>`apple/src/lib.rs` (1039)<br>`apple/src/tests.rs` (909) | 2226 |
| `exact-core-engine` | `ExactApp`, `HostCommand`, `ShareRequest` | Attach a window to the retained app, take typed intents, resolve associated resources and release app holds on close. | `apple/src/window.rs` (1491)<br>`apple/src/window/launch.rs` (61)<br>`apple/tests/window_abi_1212.rs` (379) | 1931 |
| `exact-core-engine` | `CoreDrawing`, `DrawingCapability` | Resolve the issued draw capability, ownership of retired recorders and the current drawing revision. | `apple/canvas/session.rs` (751)<br>`apple/src/lib.rs` (1039) | 1790 |
| `exact-engine-api` | `CanvasAcknowledgement`, `DrawBox`, `Draws`, `DrawFailure` | Combine draw status with the scene acknowledgement and release both on settlement. | `apple/canvas/session.rs` (751)<br>`apple/src/lib.rs` (1039) | 1790 |
| `exact-engine-carrier` | `DrawCarrier`, `DrawWork` | Submit work on the live channel. Return sent, full or disconnected for the exact recorder at the queue head. | `apple/canvas/session.rs` (751)<br>`apple/src/lib.rs` (1039) | 1790 |
| `exact-js-ibex` | `IbexAppCarrier`, `LocalRequest`, `LocalCall` | Hold the original paused VM call and dispatch its typed requests. Resume only the detached job, with its inner ID and reply. | `apple/src/app_modules.rs` (411)<br>`apple/src/ibex_carrier.rs` (175)<br>`apple/src/mac_calls.rs` (382)<br>`apple/src/mac_calls/modules.rs` (106)<br>`apple/tests/ibex_carrier.rs` (580) | 1654 |
| `exact-core-plan` | `Links`, `StyleColumn`, `IntoPlan` | Bind admitted plan data and its chosen row pairs to the selected engine. Keep the selection and compiled product identity together. | `apple/src/core_product.rs` (229)<br>`apple/src/lib.rs` (1039)<br>`apple/src/mac_text.rs` (213)<br>`apple/tests/core_product.rs` (165) | 1646 |
| `exact-js-value` | `Shape`, `from_json_text` | Convert the argument and reply JSON under the declared shape with the provider’s error details. | `apple/src/app_modules.rs` (411)<br>`apple/src/ibex_carrier.rs` (175)<br>`apple/src/mac_calls.rs` (382)<br>`apple/tests/ibex_carrier.rs` (580) | 1548 |
| `exact-plan` | `Plan`, `ModulesRow`, `Value` | Resolve module names, source and result shape against the original plan. Supply the typed reply and payload bytes for the selected operation. | `apple/src/app_modules.rs` (411)<br>`apple/src/ibex_carrier.rs` (175)<br>`apple/src/mac_calls.rs` (382)<br>`apple/tests/ibex_carrier.rs` (580) | 1548 |
| `exact-motion` | `Engine`, `GestureRuntime`, `GestureProgramEvent`, `HapticCue`, `GestureCommit`, `ReorderListDesc`, `ReorderHandleDesc` | Use the motion facade for the original runtime. The remaining operation is a contiguous `&[GestureProgramEvent]` loan with commit strings, valid until the next publish or drop, plus live descriptor projection. Update 7 rejects the numeric owner slice return in [the small reproducer](gestures/repro/event_loan.lsrk). The two pending queues already live in AppleGestureStore. | `apple/src/gestures.rs` (1500) | 1500 |
| `exact-core-engine` | `CoreEngine`, `HostInputs`, `RowPairConfig` | Apply the selected product’s row-pair and measurement callbacks to the live engine. Carry the actual product configuration through creation and teardown. | `apple/src/core_product.rs` (229)<br>`apple/src/lib.rs` (1039)<br>`apple/tests/core_product.rs` (165) | 1433 |
| `exact-core-link` | `dynamic`, `dynamic_images` | Materialize selected product links for the active style column. | `apple/src/core_product.rs` (229)<br>`apple/src/lib.rs` (1039)<br>`apple/tests/core_product.rs` (165) | 1433 |
| `exact-core-plan` | `RootSettings` | Install the typed load/save callback against the selected engine and its root slots. | `apple/src/core_product.rs` (229)<br>`apple/src/lib.rs` (1039)<br>`apple/src/settings.rs` (100)<br>`apple/src/settings/tests.rs` (56) | 1424 |
| `exact-js-api` | `EngineConfig` | Bind the bytecode carrier to the live VM configuration. | `apple/src/ibex_carrier.rs` (175)<br>`apple/src/mac_calls.rs` (382)<br>`apple/tests/ibex_carrier.rs` (580) | 1137 |
| `exact-schema` | `OverflowWrap`, `WhiteSpace`, `NodeType` | Lend canonical wrapping and node-kind values with the selected plan and styled content. | `apple/src/lib.rs` (1039) | 1039 |
| `exact-core` | `style_ir::BorderGrid` | Return the original validated border grid for installation with the chosen registry. | `apple/src/lib.rs` (1039) | 1039 |
| `exact-layout` | `FontId`, `Shaper`, `LayoutUnit`, `TextStyle` | Keep the selected font and shared shaper alive while sizing and positioning glyphs. | `apple/src/tier2_text.rs` (864) | 864 |
| `exact-text` | `Items`, `Line`, `LineOffer`, `Prepared`, `PreparedCore` | Lend the prepared text, shaped lines and fitting results through the layout pass. | `apple/src/tier2_text.rs` (864) | 864 |
| `exact-text-coretext` | `CoreTextShaper`, `StackMember`, `CoreTextTypesetter` | Supply the platform font stack, glyph measurements and line runs through draw. | `apple/src/tier2_text.rs` (864) | 864 |
| `exact-text-typeset` | `EngineTypesetter`, `ParagraphLines`, `Typesetter` | Preserve paragraph break state between line fit and draw. | `apple/src/tier2_text.rs` (864) | 864 |
| `exact-canvas` | `list::Op`, `list::Record` | Lend the ordered typed operands and associated text until the frame row is consumed. | `apple/canvas/session.rs` (751) | 751 |
| `exact-route` | `ColumnRect` | Lend the settled columns of this app in provider order through CoreEngine::column_rects. Apple owns only the bounded ColumnRectC output. | `apple/src/viewport.rs` (359)<br>`apple/tests/layout_env_abi_1245.rs` (354) | 713 |
| `exact-plan-observe` | `encode`, `decode`, `PERSIST_LIMIT` | The codec client uses obs_encode and obs_decode. The live preferences adapter needs the plan owner’s typed columns on load and owned values on save. | `apple/src/settings.rs` (100)<br>`apple/src/settings/tests.rs` (56) | 156 |
| `exact-markdown` | `Range`, `wire::style`, `wire::edit` | The client uses md_request for standard-width style and edit replies. The live C bridge still needs full-size bank selection, output publication and lifetime integration. | `apple/src/mac_markdown.rs` (41) | 41 |

## Host boundaries

The host still supplies CFPreferences objects, physical allocation and unwind hooks, native callback addresses, thread scheduling, clocks, Swift sources and platform fonts. Apple owns the request and response policy. The four paths outside [SEAMS.tsv](SEAMS.tsv) are listed separately below.

- `apple/src/no_std_rt.rs` (81) — libc and panic integration
- `apple/tests/source_contract.rs` (1206) — Swift and source contracts
- `apple/src/mac_markdown.rs` (41) — C string and provider wire integration
- `apple/src/settings/tests.rs` (56) — typed plan fixture and CFPreferences
