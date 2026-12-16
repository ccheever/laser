# Geometry replay

These six files contain 72 source tests in layout_env_1245. The root
and its five assigned modules stay Rust. Four sibling modules belong
to viewport. They run in the full integration target and do not enter
this ledger. Two cases need exact_native and two need exact_canvas_images.

The capture uses the viewport group's observer and its transport in
a scratch test target. Each row records a test name, operation, input,
old state, verdict, new state, layout counters and two calls to the
pinned sample function. The second sample uses the committed state.
Owner calls carry the owner report in the input column and measure
the old viewport for the first dimensions. The direct replay calls
the viewport K implementation. The joined adapter runs the complete
original integration target.

Run `./check.sh` with the parent environment. It uses the group's
stock and viewport-adapted targets independently of the full crate
adapter. The parent combined check exercises the joined graph. A
failure in the geometry command keeps its log and the status of each
completed stage. All replay rows remain untouched until every case in
the corresponding source file has been observed against K.
