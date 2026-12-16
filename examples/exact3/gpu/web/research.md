# Browser boundary study

[Observed] The native Rust test imports exact-gpu-device alone. It passes
with the K codec linked in an isolated workspace. Returning an empty
decoded batch instead makes it fail. The corpus has 2,628 bytes. The K
replay checks the whole round trip and every truncation and single-byte
low-bit flip. Pilot runs the damaged inputs in groups of 32.

[Observed] The browser module builds only for wasm32. The Rust vector
generator removes the wasm-bindgen attributes and supplies JS and device
doubles to the original method bodies. It records effect order, the five
adapter keys, canvas selection, first failure, stale overrides and the
actual submitted bytes. The adapter runs the same probes. Two fixture
calls also execute through the linked wasm-bindgen exports under Node,
with every host import set to throw. This exercises the binary ABI and
the fixture bytes. It cannot exercise a real canvas, JS scheduling,
driver callbacks, device loss, cancellation during an await or GPU work.
No Rust package in the pin depends on exact-gpu-web.

[Observed] A first generated run returned code 168 where the harness
expected success. Mutating a tag under a repaired checksum can produce
PresentSkipped, a native-only variant. The final harness requires this
refusal in browser mode and compares bytes in native mode for every
successful decode. It tests a million inputs per decoder. The first
[mutation sample](oracle/kmutate.tsv) left four changes undetected.
[Private tests](oracle/private.lsrk) now distinguish the two domains and
reject zero and stale completions. All four are retained as fixed seeds.

[Observed] The shared schema, lifecycle text helpers, wire functions
and scene builder are unchanged ports. Base checksum and radix are
snapshot 007. The wgpu session, browser and type files in vendor/wgpu
record the dependency interface. They stay outside the join because
the partial wgpu port does not supply a complete WebGPU executor.
The adapter still calls that dependency's Rust executor. No local K
stand-in simulates GPU execution. Device projection templates in
oracle/adapter come from the device port. The scratch installer selects
reply translations and applies the original target gates to the
template's match arms. The simulator is confined to the oracle.

[Observed] The benchmark replays a full reply batch 500 times per
sample, alternating first language across eight pairs. Median elapsed
time per call was 18.33 µs Rust and 93.84 µs K. Combined peak RSS was
2,048 KiB. [Raw pairs](oracle/bench.csv) show high variance. Both sides
allocate and compare complete results. The numbers include the K word
loan and ABI and do not isolate those costs or establish shipping parity.

[Inferred] A typed host interface could reduce mistakes in the numeric
request protocol. The most expensive duplication is projecting a decoded
word tree back into a typed frame before the live executor sees it.
Keeping the borrowed window, operation and backing storage separate
makes the ownership visible but complicates a pair of simple getters.

[Observed] The [evidence](evidence.json) records 159 tests on each of
three Laser builds and Wasm, 360 approved sites and 242 residual checks.
The native test, 73 browser probes and two linked Wasm fixture exports
passed. The 13 fixed mutations were rejected. Browser policy and the
replayed test stay at rung 2. The unchanged Rust target gate has only
build evidence.
