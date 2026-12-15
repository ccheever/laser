# Provider types for Apple

The rows in [SEAMS.tsv](SEAMS.tsv) are the Apple side of these calls.
A provider may already have a K representation for part of its data.
The outstanding need in each case is the indicated operation with the
same owner across the call. A handle in an Apple row gives no authority
to reconstruct a provider's value. Keep the provider's declaration.

| Owner | Rust types and required operation | Apple consumers |
| --- | --- | --- |
| exact-loader | Loaded and Exchange. Acquire a loaded engine, look up a ticket and deliver or cancel it without losing its generation. | sessions, exchanges, captured entry |
| exact-engine-api, exact-core-engine | Engine, CapabilityInfo, Call, Reply, Verdict, RowPairConfig and the engine's Capability. Admit one reply or stream sequence against the original capability, and settle the turn. | sessions, hooks, calls, links |
| exact-core-link, exact-core-plan, exact-plan | Selected engine and product links, Plan, ModulesRow, SlotsId, Value and RootSettings. Resolve linked modules and root slots for this specific loaded plan. | sessions, calls, settings |
| exact-scene | Revision, Header, Array, Snapshot, Entry, PixelGrid and Target. Borrow the correct typed arrays until release. Lend an ordered scene and its hit results for the current generation. | revisions, reorder, frames, observation |
| exact-motion | Engine, GestureRuntime, GestureProgramEvent, HapticCue, GestureCommit, ReorderListDesc and ReorderHandleDesc. Install descriptors and drain typed events with the same runtime. | reorder, hooks, gestures |
| exact-scene and exact-text | MeasureRun, MeasureParagraph, ResolvedStyle, Paragraph, AxisOffer and Metrics. Supply canonical equality for resolved paragraphs and the styled run slab. | labels, hooks, canvas |
| exact-text-coretext and exact-text-typeset | Borrow the prepared lines, shaper and glyph runs until the draw completes. | labels, tier2_text, ASCII measurements |
| exact-engine-api and exact-core-layout | Viewport, SafeAreaInsets, WindowIntent and the live window's column regions. Apply or roll back a region update against the same app. | windows, sessions, controller |
| exact-engine-carrier, exact-core-engine and exact-engine-api | DrawCarrier, DrawingCapability, Acknowledgement and CanvasAcknowledgement. Retire the correct recorder and settle the draw and scene together. | frames, wakes |
| exact-canvas | Decode the ordered record stream with its text and command operands, retaining the borrowed data for the row lifetime. | frames, canvas commands |
| exact-js-ibex and exact-js-value | LocalRequest, Shape and the live VM. Decode arguments and replies using the plan's declared type, then resume the original continuation. | calls, hooks |
| exact-plan-observe and exact-markdown | Encode and decode plan values under PERSIST_LIMIT. Apply Range and editor wire operations with UTF-16 offsets. | settings, mac_markdown |

The CFPreferences objects, libc allocation effects, native callbacks,
clock, OS thread scheduling and Swift source files remain host inputs.
An Apple session owns the timing of each request and its result. The
host owns the physical resources. Five files have no new Apple cross-group type to import. These are
the Swift source and ASCII glyph tests, the isolated preference codec
test, the Markdown editor binding and the no_std runtime. See the lane's
BLOCKERS.md for their separate constraints.
