# Publish lane

## Friction

The first harness used include!("method.rs") in oracle/ack.rs and
rustc reported it could not find oracle/method.rs. The generated file
is in scratch. Use concat!(env!("TMPDIR"),"/method.rs") there. This was
an oracle setup error. No language change requested.

K reserves out. In oracle/limits.lsrk the probe
`var out: FixedArray[u64,8]=fixed_new()` failed with
`[LSR0002] expected binding name; found `out``. Used layout.
The batch mutation generator assumed a blank line separated every
declaration. The parser reported duplicate function ce_publish_bit and
ce_publish_compare. It now copies only the indented body. Neither error
requires a compiler change.

A persistent method returning unit failed with "only scalars and
private messages may cross a persistent owner boundary". The cache
forget method returns bool. A unit result would suffice for this
infallible operation. The host generator selects one persistent owner
per archive. Linking the queue, view and image store required separate
owner builds with scalar exports emitted once. A single multi-owner
build with distinct Rust modules would remove this step.

The standalone build initially pulled unrelated route functions and
failed to resolve base_integer and ce_state_geometry. It now reads the
transitive operations from the original providers. The production join
uses their normal imports.

With the shared covered_slots provider in scope, the method in
repro/arena_header.lsrk fails with LSR0107, unknown Arena method
`as_mut_slice`. The owner keeps the authoritative u64 arena and
lends a working prefix through temporary slice arguments. A scoped
mutable loan of initialized u64 words would eliminate the copy.
Run `./repro/headers.sh` to reproduce the diagnostic.

## Unmodified Rust contract target

cargo test --offline --locked -p exact-core-engine --no-fail-fast
fails during compilation, before running tests. The body.expr fixture
belongs to core-link, outside the publish assignment.

    error[E0063]: missing field `clipboard` in initializer of `Links`
     --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
      |
    1 | exact_core_plan::Links {
      | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`

Keep the original fixture. Run the other binaries separately and keep
the original failure in the aggregate result.

## publisher.rs, 703 lines partial

Missing capability in the scene provider — an owner that can apply,
read and compare the full selected typed scene, including Entry.
Run ./repro/check.sh. Its first command links repro/entry.lsrk to
the current K scene implementation and returns 26. The guard in
scene/snapshot.lsrk rejects removal tables above 1. The packet asks
to remove visit 7 from table 6 in revision 2 against revision 1.
It isolates the table gate before any lookup. It is not a full
snapshot fixture. The complete Rust case
publisher::tests::deltas_behind_fold_into_the_change_they_make
replaces generation 1 of node 4 with generation 2, removes visit 7
and inserts visit 9 while the original shown snapshot is still held.

CePublishQueue now owns the pending payloads and both fold maps.
The bridge still calls Snapshot::item, Snapshot::entry and
Snapshot::apply, iterates typed side tables and uses Rust equality for
sides. K compares roots and checks child spans. Conversion uses temporary Rust buffers. A complete
port needs the scene provider's typed loans before replacing these
calls. The queue uses u32 indices and generated host slice limits.
There is no R12 claim for arbitrarily large Rust inputs.

## publish.rs, 620 lines partial

Missing capability at the application boundary — a retained callable
for a caller-supplied RowPairConfig.collect. The second command in
./repro/check.sh checks repro/collector.lsrk and exits 1 with

    repro/collector.lsrk: K line 2: expected one typed field per line

Update 6 specializes a named function at the call site. The application
supplies a function pointer in src/lib.rs and set_row_pairs stores it
until a later take. The custom collector in tests/row_pairs.rs checks
the old numbering before delegating. Replacing all callers with the
default would drop that behavior. The default now runs the engine
group's K matcher. Retain an opaque callable in the application owner
and supply a typed invocation loan for an arbitrary registered body.

The projection bridge has landed. It still borrows Rust tables and
reader state. The publication adapter also retains the engine's
typed installation closures, native producer,
foreign command payloads and session effects. K holds descriptors,
refusal history, covered cache and flight state. The current projection
loan arena retains one descriptor per offer. A bounded reuse protocol
and typed providers are needed. NOTES.md requests the shared loans.
The line counts above give the scope of the affected files.

## Other harness failures resolved during the port

The first Cargo artifact filter required a hyphen after libexact_scene
and raised `StopIteration`. Cargo's JSON includes the unhashed name.
With that fixed rustc reported `the crate exact_scene requires panic
strategy abort which is incompatible with this crate's strategy of
unwind`. The paired driver now builds both arms with -Cpanic=abort.
The first stock negative control gave `error: unexpected argument
'publisher::' found`. Both filters now follow Cargo's -- delimiter.

A growing Wasm memory detached the cached DataView in the original
runner. Node reported "Cannot perform DataView.prototype.getUint8 on
a detached ArrayBuffer". oracle/wasm_test.js now refreshes the view.
The first combined join declared SceneMode twice. The standalone
list now supplies the matcher dependencies only to the isolated build.
The lead supplies those dependencies in the shared graph.

The optional joint projection check first failed with E0599, no
method named pinned_bottom on LayoutOutput. The projection provider
is built with exact_native. Its scratch bridge now guards that call
with the original cfg and uses zero for the absent fact. All 17
cases then passed in the default configuration.

The memory probe initially failed with E0463, can't find crate for
exact_scene. It now gets dependency paths from the locked Cargo
release build. An initial assertion that the small benchmark must
allocate outside Rust was false. The 4096-word control separately
demonstrates a runtime allocation while keeping the observed zero
for the measured workload.


## Shared graph and joint harness

At 03cc742837 the combined assembler reported
“CeProjection declared in types.lsrk and snapshot/mount.lsrk”.
At aa4e82d684 the snapshot owner was renamed. The full 254-input
join passed laser check. The standalone run in progress during the
provider change stopped at the native source hash assertion. The
failed line was `assert source==(work/'publish.lsrk').read_text()`.
The fresh run used the merged sources for every stage. The native
check passed all 13 cases.

The joint projection overlay initially failed with E0609 in
fuzz_tests/notes.rs and fuzz_tests/routes.rs. Those tests access
entries.rows directly. A cfg(test) view now exposes the converted
rows after route production and inspector updates. The production
projection consumes the same visit prefix that publication fills.

Replacing the refusal vector exposed two remaining binary_search calls
in input.rs and lib.rs (E0599). Both scratch sites now query K. The
joint projection build originally routed CeProjectionSizes calls to
the queue's host::Session, causing six E0599 errors in image_sizes.rs.
A separate sizes module and archive restored all 17 scoped cases.

The first delayed command probe tried take_whole_revision and got
E0599. That path requires canvas-draw. The default probe now produces
the second revision by pressing a button through failure_tests::Host.

## Audit follow-up

The same unmodified contract fixture prevented both stock and
adapted compilation on the audit pin. Only the matching diagnostic,
source location, target and failure set qualify as the known baseline.
This keeps the regression check useful while rung 3 remains open.

The K queue now accepts malformed typed spans, preserving their
offsets for ordered application. There is still no wide loan for
an aggregate packet beyond u32. A segmented interface must keep
the revision and offset identities intact across chunks, including
a UTF-8 scalar split across two chunks.

The original K insertion loop moved a quadratic number of words for
descending keys. The header pass now scans monotone input in order
and uses the shared heap sort otherwise. The live header set moved
to CePublishView with the shared CeCoveredSlots record.

The scan-count test originally failed the Lean cutpoint check.
Factoring the direct scan and pair comparison into private test
helpers kept the same observations and passed on both targets.
