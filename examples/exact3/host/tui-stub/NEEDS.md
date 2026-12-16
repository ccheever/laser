# Types owned outside exact-tui-stub

All paths below are relative to host/tui-stub/src. Counts overlap. The
first rows describe interfaces that cross several groups. A published
value or wire codec does not supply a live VM, GC or terminal session.
The external Rust providers have no Exact3 group assignment here.
The local representations are listed separately in SEAMS.tsv.

| Provider | Type | K operations needed | Waiting sources with lines | Lines |
| --- | --- | --- | --- | ---: |
| ibex-vm, ibex-heap, ibex-value | Vm, HostRoot, Value, ArrayBufferCell, TypedArrayCell | Live handle scopes, lookup after collection, reentrant dispatch and property completions carrying both the exception and surviving root range. The external VM executes reload, surface, wire and serve requests today. | reload.rs (1290), kernel_override.rs (893), worker.rs (1455), surface_js.rs (766), wire.rs (276), serve_js.rs (1395), bin/exact_tui_build.rs (633) | 6,708 |
| exact-plan | Plan, TypesId, TypeKind, source and field rows | Validated schema and name loans with a generation handle, invalidation on swap and release after the final reader. The existing byte reader, writer and value codecs are vendored. | reload.rs (1290), worker.rs (1455), wire.rs (276), dev_driver.rs (1308), supervisor.rs (1256), bin/exact_tui_build.rs (633), bin/exact_tui_stub.rs (377) | 6,595 |
| ibex-standalone | EmbeddedVfs, CliHostHandle, BundlerMode, StubProfile, embedded trailer | Build and boot a bytecode or snapshot payload, drive CLI and dispatch the worker event loop. | supervisor.rs (1256), worker.rs (1455), bin/exact_tui_build.rs (633), bin/exact_tui_stub.rs (377), serve_js.rs (1395), serve_js/net_rt.rs (871) | 5,987 |
| exact-terminal | Host, InteractiveDriver, StagedPlanReload, ReloadReport, Inline, Grid | Stage, transfer and roll back a live host session. Return overlay layout and terminal effects. | dev_driver.rs (1308), bin/exact_tui_stub.rs (377), worker.rs (1455) | 3,140 |
| Tokio, Hyper, tokio-tungstenite | Runtime, TcpListener, Incoming, WebSocketStream | Complete listener, upgrade and frame requests with byte counts, release and shutdown. | serve_js/net_rt.rs (871), serve_js.rs (1395) | 2,266 |
| exact-terminal | SurfaceStore, TerminalCapabilities, SurfaceGeometry, PresentAck | Retain a frame by owner and token at publication. Report the last release after replacement or clear. The existing K frame validators and parsers are vendored. | surface_js.rs (766), worker.rs (1455) | 2,221 |
| exact-terminal | RasterParams, PixelRasterOverride | Borrow raster inputs and transfer a completed buffer under the current deadline. | kernel_override.rs (893), dev_driver.rs (1308) | 2,201 |
| contract | Compiled contract, diagnostics | Emit the typed plan, byte payload and structured source locations for each failed compile. | supervisor.rs (1256), bin/exact_tui_build.rs (633) | 1,889 |
| exact-core-engine, exact-engine-api | Capability, Ticket, Call, Reply, CallFailure | Preserve ticket identity across cancellation and asynchronous delivery of typed call results. | worker.rs (1455) | 1,455 |
| ibex-compile, oxc-parser, oxc-ast | CompileOptions, Parser, Statement, BindingPattern | Resolve imports and exports, compile a TS module and return its bytecode and diagnostics. | supervisor.rs (1256) | 1,256 |
| serde_json | Serializer and Deserializer | Provide the internally tagged JSON codec semantics and error locations for the local control schema. The local WireHeader and WireDiag remain this lane's responsibility. | ipc.rs (563) | 563 |
