# Web history blockers

## Stock web test prerequisite

From the pinned workspace, cargo test --offline --locked -p exact-static-web
--test back_hint --test routed_turn_differential --lib stopped at 451
passed, 4 failed, 117 ignored. All four failures say
"missing bin/esbuild under $HOME/.cache/exact/ts-tools/esbuild-0.28.2-tsc-7.0.2; set `EXACT_TS_TOOLS_DIR` to the TypeScript tools directory".
Neither esbuild nor tsc is on PATH or in the Rust tree. No installs are
authorized. Full output in scratch/stock.log. Rung 3 needs the pinned tools.

## Friction

The private functions require a sibling Rust probe or verbatim extraction.
K can call private helpers in the joined unit. Direct cross-file private
calls would remove this build step.

## Friction with tab_keys.rs selection

With m a Slice[u32], let count=m.len/3 and four successive
for i in 0..<count loops over parent, role and keyboard triples, even
extracting the ancestor walk left this diagnostic on 9d7587d8:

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

## Remaining ownership by file

At the latest local merge no routespec directory or joined publication
adapter exists. The lead's group table puts these cross-module functions
outside history. NOTES.md lists the consumer contracts.

* route_instances.rs cannot generate the live owner view, handler
  expression and binding scope edits without the resources, expressions,
  routing and bindings writers. The depth vector and code scanner are K.
* route_kept.rs still depends on route guard, route record key, sensitive
  field selection, component-use paths, type ownership and diagnostic
  provenance. The sibling view of these facts and its lifetime is absent.
  Rust still owns the key, frame selection, warning and session.
* route_scroll.rs lacks a joined DOM and repetition tree, admission,
  scope and mount-hook owner. The group cannot install into a publication.
  The individual script, frame, selector and client writers have K ports.
* route_split.rs requires a settled DevStyleSnapshot, region/site lookup,
  route stack and location owner for cold attributes and missing witness
  diagnostics. Rust still supplies those and feature selection.
* route_fragments.rs has no shared href_writes cache to populate. The
  local traversal looks for StoreSlot in actions. The sibling active
  walk also follows derives and resource inputs. This distinction is
  unverified beyond the supplied decoded plan vectors.
* tab_keys.rs has no live projection owner for constant When guards,
  included regions, finite values and admitted handler names. The K
  classifier consumes the latter strings and walks the parent graph.
* web_settings.rs needs the pre-decode manifest Value representation.
  WebSettings carries only the three decoded fields. The adapter retains
  serde's shape and unknown-field checks. K validates typed settings
  and owns their runtime. No claim for arbitrary serde diagnostics.

The missing Playwright and TypeScript prerequisites and the stock
publication archive differences also block an integrated pass. Neither
a clock limit nor a green control comparison waives the rung 3 gate.

## Dependent report directory

The focused scratch copy initially lacked target/. Two unmodified
tests returned `Os { code: 2, kind: NotFound, message: "No such file or directory" }`
at web/tests/routes/check.rs:696 and :945. The harness now creates the
directory used for those reports. Both tests passed on retry. The five
remaining dependent failures match the stock control by name.
