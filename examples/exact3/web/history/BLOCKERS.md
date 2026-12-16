# Web history blockers

## Stock web test prerequisite

From the pinned workspace, cargo test --offline --locked -p exact-static-web
--test back_hint --test routed_turn_differential --lib stopped at 451
passed, 4 failed, 117 ignored. All four failures say
"missing bin/esbuild under $HOME/.cache/exact/ts-tools/esbuild-0.28.2-tsc-7.0.2; set `EXACT_TS_TOOLS_DIR` to the TypeScript tools directory".
Neither esbuild nor tsc is on PATH or in the Rust tree. No installs are
authorized. The full control diagnostics are in
oracle/stock-exact-static-web.log.txt. Rung 3 needs the pinned tools.

## Friction

The private functions require a sibling Rust probe or verbatim extraction.
K can call private helpers in the joined unit. Direct cross-file private
calls would remove this build step.

## Friction with tab_keys.rs selection

With m a Slice[u32], let count=m.len/3 and four successive
for i in 0..<count loops over parent, role and keyboard triples, even
extracting the ancestor walk left this diagnostic during the first port.

    Lean certify gate failed on `history` (120 residual site(s)): web_tab_select (function 19) failed Lean cutpoint check

The isolated version is in scratch/target/history/mini.lsrk. A separate
while cursor per loop passes. I would prefer the repeated counted loops,
with a diagnostic naming the specific failing cutpoint.

## Friction with source DAG indexing

    graph[output-2].used=1

The port of route_fragments.rs initially got "K line 258: invalid
assignment target". Naming the index first (let root_node=output-2)
lets graph[root_node].used=1 work. Direct indexing on the left would
be preferable.

## Wasm scratch boundary

The first wasm32 runner grew its slices between vectors and overlapped
the area an earlier arena reserved. It failed with "RuntimeError: memory
access out of bounds" at oracle/wasm.mjs:23:16. Reserving all host
input and output bytes before the first entry call passed 337 vectors.
The caller owns that reservation.

## Friction with pane CSS and the tab table

At the split CSS selector I wanted to select a static string with
`var container: Slice[u8]=b""` followed by assigning the other literal
when container units are on. LSR1013 rejects this ("derived slice/view
`container` must be a non-rebindable `let` binding"). The port binds a
literal once and varies the length passed to take.

In tab_keys.rs I wanted to lend the role table to the ancestor walk:

    var rows: Arena[u32]=arena_new(0)
    return web_tab_select(m: rows.as_slice(), data: b"", edit dst:)

The compiler reports "K line 1868: [LSR0107] unknown Arena method
`as_slice`". The same method on Arena[u8] works. A private helper
uses the arena directly. Shared numeric table slices would be useful.

## Archive and integration

The app digests in tests/omitted.rs need git ls-files. The supplied
Rust archive has no index. The first linked run failed at omitted.rs:228
with "list tracked inputs for apps/chronobounce" and the analogous
web-fixture message. Later checks index the supplied apps unmodified
in scratch. A library rebuild after restoring original timestamps reused
the test binary containing history_probe. Stock now has a separate tree,
a fresh lib.rs timestamp and an explicit absence check. The clean
standalone rerun had 572 tests. The initial dependent exact-session-web
could not locate history_ffi (E0463). The direct routes client links via
a separate target and its own test results are recorded.

The browser subset reports "Cannot find module .../node_modules/playwright-core".
The Rust tests depend on local package installations excluded from the
archive. No downloads or browser substitutions were used.

## Dependent report directory

The focused scratch copy initially lacked target/. Two unmodified
tests returned `Os { code: 2, kind: NotFound, message: "No such file or directory" }`
at web/tests/routes/check.rs:696 and :945. The harness now creates the
directory used for those reports. Both tests passed on retry. The five
remaining dependent failures match the stock control by name.

## Friction with scroll and kept values

The joined parent and repetition walk originally stopped with

    Lean certify gate failed on `history` (917 residual site(s)): web_scroll_tree (function 42) failed Lean cutpoint check

Splitting the parent step and repetition lookup into private helpers
worked. The failing invariant and source span would have helped isolate
it. In route_kept_type the digest output needs a mutable byte arena
view. A local mutable draft, followed by a read-only slice after the
call, let me separate the two loans. I wanted to pass the borrowed
arena's mutable slice directly.

## Remaining limits by file

No compiler limitation holds back a source body in this group (0 of
2,832 Rust source lines). All eleven source rows still lack rung 3.
The unchanged web tests fail even on the original Rust tree. Apart
from browser and TypeScript tools, the stock run fails publication
hash and size assertions, fixture and seed expectations and checks
against awaited records. The routes dependent also fails its source
length check. The two full diagnostic pairs under oracle give the
specific assertions. Changing those inputs or test limits would change
the oracle.

The missing browser driver blocks full replay of
web/tests/routed_turn_differential.rs, one ignored batch test covering
477 of 477 lines for accounting purposes. The Rust test can generate
publications and replay the engine, but the browser must execute the
published pages to supply the actual observed traces. Its run.mjs
calls suiteBrowser from tools/browser/launch.mjs. The minimal K probe
emits a tab listener and uses that same entry point.

After staging history with `./check.sh replay`, in the lane environment
with RUST_TREE exported, run

```sh
work="$CARGO_TARGET_DIR/history"
cp repro/browser.lsrk "$work/browser.lsrk"
"$LASER" build "$work/browser.lsrk" --target=wasm32 --release --lean -o "$work/browser.wasm" --json
node repro/browser.mjs "$work/browser.wasm"
```

The probe emitted 872 bytes before Node reported
`ERR_MODULE_NOT_FOUND` for playwright-core. See repro/browser.log.txt.
The other two test files have been replayed. The coverage ledger
credits no integrated rung to either while the suites fail.

## Browser driver preflight on compiler 335a4d45

The K tab probe again emitted 872 bytes. The browser launcher still
requires the checkout's pinned playwright-core. The exact routed driver
also fails during import without rolldown/parseAst, before launching
Chromium. From the scratch probe tree after a full check, run

```sh
cd "$CARGO_TARGET_DIR/history/probe-tree"
bun --no-install -e "await import('./web/tests/routed-turn-differential/run.mjs')"
```

See repro/driver-preflight.log.txt. Both dependencies are absent in the
archive. The Rust publication and engine batches can run independently.
No installs or changes to the pinned driver were made.

## Matrix publication

The full linked mechanism matrix failed one additional publication with
Style(BadColor) on native-select+design-mode. Both binaries sometimes
pass all 2,701 inputs including the seven expected refusals. Repeating
the original test also reproduced BadColor in stock Rust. Run the
mechanism_matrix test executable named in the corresponding Cargo log
from that build's web directory with
`--exact every_mechanism_and_pair_publishes --nocapture`.
The paired runs and additional stock repeats are recorded in
oracle/matrix-retries.log.txt. The cause is open. This blocks integrated
credit even though an isolated linked pass exercised all the document
checks in support/window_keys.rs.

**On compiler 3214567e (2026-12-15).** The full check now gates on
the stock failure set and reruns a test failing on one side only
(oracle/compare.py `rerun`). The first full run failed the matrix test
in the linked web suite only, with `finite-style+design-mode` BadColor
at mechanism_matrix.rs:208. Rerun alone on those binaries, the test
failed 2 of 3 linked runs and 0 of 3 stock runs, then 1 of 8 linked
runs and 0 of 8 stock runs. That makes 3 of 11 linked and 0 of 11
stock. Stock's own isolated failures in round 1 (2 of 6, same
assertion) make this test unreliable evidence either way. The lower
stock rate today means the gate treats it as a difference. The failing
pair changes from run to run, and the test rewrites one app directory
for 2,701 cases in turn. In the recorded full run (commit 3566f410cf)
the test passed on both sides, and the gate passed. The last full run,
with the final vectors, failed it again in the linked suite only
(BadColor at mechanism_matrix.rs:208, 2,700 accepted of 2,701). Its 8
alternating reruns passed on both sides, so the gate reported a
difference and that check fails its comparison. Totals on 3214567e:
the linked suite failed it in 2 of 3 full runs, isolated reruns 3 of
19 linked and 0 of 19 stock. Stock failed the same assertion with
another pair on 2026-12-15 (scratch/target/history/matrix-stock.log).
The cause is unresolved.

## Friction on compiler 3214567e (audit round 2)

**An arena declared inside a loop body.** A K test helper that builds a
fresh scratch buffer on each pass of a counted loop is refused with a
message that names neither the arena nor the loop:

    fn v(key, s: Slice[u8], at, part: u32) -> u32:
    	var pos: u32=0
    	for step in 0..<(key.len+1):
    		var pair: Arena[u8]=arena_new(0)
    		let piece=key.tail(pos)
    		if not send(edit pair:, s: piece.take(1)): return 9
    		pos+=1
    	return 9

`laser check` says `[LSR1005] Error line 8:2: cannot consume outer
moved value inside a loop body`, pointing at the `for`. Moving the
`var pair` above the loop passes. I wanted a loop-local arena that is
released each pass. I wrote a `FixedArray[u8,32]` declared before the
loop with an explicit fill count. The reproducer is
`scratch/t/b1.lsrk` and `b2.lsrk`.

**Lean cutpoint on a loop that calls K writers.** A test helper that
streams a source through `web_script_part`, with a counted loop whose
body calls the export twice, branches on the answer and appends to an
arena, failed `Lean certify gate ... web_test_code_stream failed Lean
cutpoint check`. Every test that called it was listed as failing too.
Moving the loop body into a helper that edits a `FixedArray[u32,4]`
state passed. The diagnostic names the function but not the loop or the
invariant it could not establish.

**`out` is not a binding name.** `var out: Arena[u8]=arena_new(0)`
gives `[LSR0002] expected binding name; found out`. Renaming fixed it.
The message could say that `out` is reserved.

**No Lean-free test build that is not `--tier1-only`.** The wasm test
module has to pass the Lean gate, because `laser build` offers only
`--lean` or `--tier1-only`. `laser test` runs the same helpers natively
without that gate. Test helpers therefore have to be written for the
prover even though they are not shipped.

**A view lives to the end of its function.** A `let` view of fixed
storage keeps its shared lock after its last use, so a later write to
the storage is refused:

    pub fn test_view_ends() -> bool:
    	var d: FixedArray[u8,4]=fixed_new()
    	let v=d.as_slice()
    	if v[0]!=0: return false
    	d[0]=1
    	return d[0]==1

`laser check` reports `[LSR1003] ... aliasing conflict on d: cannot
acquire Exclusive access while Shared lock (from 81..96) is active`.
The hint (use the view inside a smaller block) works, as does calling
`d.as_slice()` at each use. Tests that check an answer and then reuse
the buffer need either form. The reproducer is `scratch/t/b3.lsrk`.
