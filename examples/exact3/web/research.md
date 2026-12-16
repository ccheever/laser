# Static web study

## Shadow CSS

The first slice owns shadow_css, including the case where html,body
introduces a colon that completes a media prefix. A single byte scan can
implement the three ordered replacements by leaving the terminal colon
for the next iteration. The input from the embedded-history assertion in
multi_window_1212 plus boundary and seeded inputs produced 31 byte vectors.
The exact-capacity and one-byte-short checks passed in all three arms
and Wasm. Changing the selector to :root failed the replay.

The Rust oracle links the pinned release rlib unmodified. Its first link
reported E0463 because the search path held rlibs alone. Cargo's artifact
list also needs the proc-macro library directories. No Rust code generates
K output at build time. The K implementation uses base snapshot 006
validation. History, light CSS and publication remain in Rust at this step.
Caller storage is borrowed for one operation. Negative results discard
the private prefix. No heap-backed state or host operation is required.
This initial slice had no measurements. Writer samples follow below.

## Embed defaults, scripts and light scope

The entry imports two plain records by name from the single types file.
Both targets build the eight-module graph without a source join. This
removes the need for local mirrors of options or a joined production
writer. The Rust boundary takes scalar tags and borrowed bytes. K chooses
the output loan and the JSON insertion point, quotes the URL with base 006,
selects history and returns the length to publish. The Rust adapter lends
that storage, checks the length and moves the prefix into a String.
The first adapter prototype only covers one u32 loan per argument/result.
No other crate implementation, stand-in or platform operation is used by
these functions. The templates are committed K constants from the pin.

The expanded check replays 91 vectors and three K-only checks, including
the default mismatch between standalone and embedded publication. It
compares 1,065,159 valid inputs per writer and validates rejection on
134,841 malformed byte strings, with the initial seed 0x121200234ac0.
All five independently bypassed Rust adapter entries and twelve targeted
K faults failed differential comparison. See evidence.json for the exact
arms, proof sites and Wasm counts. Checks in the mutation loop use a
scratch join of the five necessary base definitions and two imported
descriptors. The full graph is checked separately.

The first benchmark XOR-reduced repeated results to zero, which made it
a poor control. The revised workload hashes every byte with FNV-1a,
compares each result outside the timed interval and requires a nonzero
matching checksum. See baseline.json at commit 53a458b90 for the initial pairs. On the
shared machine the order reversed across pairs. Median elapsed time per
92,160 calls was 87.92 ms with K and 83.08 ms with Rust. Largest returned
String capacity was 2,039 and 3,690 bytes respectively. Process peak RSS
was identical at 18,087,936 bytes. That gauge includes startup and can be
dominated by the process launcher. Result capacities exclude intermediate
allocations. No claim about total live heap or performance parity follows.

## Whole strings and loans

A Rust str can exceed the range of a portable Slice. A single output can
also exceed that range even if the input fits. The first prototype missed
both. The new path uses u64 remaining bytes and bounded K-issued loans.
A nonfinal window keeps 32 bytes of lookahead. The longest combined match
is `@media (min-widthhtml,body` at 26 bytes, so inspecting the preceding
25 start positions suffices. The scanner rolls back before a matching
token or UTF-8 continuation. The same small writers emit each fragment.
K chooses the offsets that remove duplicate framing, quotes and delimiters.
The final byte string is published once. The input, output and progress
loans are disjoint. No pointer persists between loans.

The two embed sources are joined to share private helpers and constants.
types.lsrk and the unedited base files remain separate. The 530 long
comparisons cover both sides of 65,536 bytes, more than two loans and
every split of the overlapping replacement patterns, escaped controls and
a four-byte character. The u64 offer test reaches 2^32. No multi-gigabyte
allocation was exercised. The differential generator checks malformed
bytes using Rust UTF-8 admission. Rust str itself cannot carry malformed
input. The serialization fallback in the Rust JS emitter is unreachable
for str written into a growable String.

## Inputs and comparison

The original five tests calling these writers passed with 18 observed
entries. Three distinct indirectly produced stylesheet and hash pairs
added six byte vectors to the original 91. Only two of the seven cases
in multi_window_1212 call this owner. The other five need publication,
routing, authentication or layout work. A green Rust result alone cannot
earn this file a replay row. The harness changes only the module binding
and link instructions in a scratch copy. It records the arguments after
successful direct writes and compares them with the committed inputs.

An exploratory check stopped at the control-count assertion when an
additional refusal test was added between the two builds (105 versus
106 tests). The full and reduced graphs now share the same in-memory
snapshot of the generated calls. The first mutation pass also found
private errors whose caller mapped different values to the same status.
Direct tests now check the failing helper itself. The split test covers
a run of continuation bytes back to offset zero.

## Updated benchmark

The expanded batch has 96 writes, repeated 1,024 times per sample. On this
shared host the median over nine alternating pairs was 86.78 ms for K
and 77.87 ms for Rust. The K median was about 11 percent higher. The
peak RSS reading was 18,874,368 bytes in both arms. Largest returned
capacity was 2,039 bytes for K and 3,690 for Rust. Capacities across one
batch summed to 34,215 and 60,184 bytes. These sums count sequential
results, so they do not measure simultaneous heap usage. The new samples
include the extra calls at the loan boundary and the harvested styles.
The earlier timings used a different batch.

The latest differential run passed 106 checks on each of native-o3,
native-asan-ubsan and Pilot. The Wasm probe made 189 export calls. The
full graph had 527 approved and 402 residual Lean sites on each target.
The module alone had 60 approved and 36 residual sites. All 16 targeted
K mutations and all five independently bypassed adapter entries were
refused. These results cover the two embed source files. They give no
evidence of K ownership for another group.

## Interface and timing controls

[Interface checks](interfaces.json) instantiate 111 records with 527
fields in a caller, send them to a sibling and check the returned fields.
Each type has one declaration in types.lsrk. All 111 checks passed in
each test arm and in Wasm. The first Wasm probe wrote its return byte
at __heap_base without requesting space. With no static data that was
exactly the end of the first page, causing `RuntimeError: memory access
out of bounds`. Growing memory for the return slot fixed the probe.
This exercise covers record transport only. Each consumer still needs
its own validation of handles, states, generations and flags.

The median paired K/Rust ratio was 1.19. The second-smallest and
second-largest ratios were 1.08 and 1.25. This order-statistic interval
would have 96 percent coverage for the median of independent continuous
samples. Shared machine loads can correlate neighboring observations.
Nine further pairs ran the same Rust arm twice as a control. The ratio
of second to first time ranged from 0.78 to 1.20. [Raw pairs](baseline.json)
show substantial variation. Keep shipping Rust. This measures the writers
and adapter, with no integrated site timing or peak allocation breakdown.

## Original Rust controls

[Stock output](oracle/failures/stock.txt) records ten selected controls.
Run with CARGO_PROFILE_TEST_DEBUG=0, CARGO_NET_OFFLINE=true,
RUST_TEST_THREADS=2 and canonical CARGO_TARGET_DIR and TMPDIR under scratch.
On this Linux lane the command was

```bash
python3 -B oracle/offline.py cargo test --offline --locked --no-fail-fast \
  --manifest-path "$RUST_TREE/Cargo.toml" -p exact-static-web --lib \
  --test authored_data --test delivery-cold-scroll --test browser_fixture \
  --test multi_window_1212 --test route_conformance --test feed \
  --test llp1184_regressions -- --exact \
  app_data::esm::local_ts_calls_bind_per_root_and_keep_import_aliases \
  world::bundle::tests::listed_game_files_share_an_address_and_remain_inside_the_bundle \
  snapshot_constant_data_preserves_delivery cold_scroll_publications counter_closure_ratchet \
  embedded_memory_and_hash_history_adapters_and_shadow_css_isolate_host_page \
  first_class_embed_build_emits_isolated_es_module_without_host_leaks_1212_002 \
  web_emitted_routing_matches_rust_oracles_and_refuses_seeded_drifts \
  feed_closure_and_handwritten_bytes r2_066_style_trace_skips_cleared_declarations_on_self_and_ancestors
```

Four passed, including all three selected controls using embed output and
the real-directory test. The missing esbuild binary, delivered-byte digest,
counter size, cold scroll anchor, feed size and style trace failures all
reproduced on the original code. This comparison concerns those six
specific failures only.

## Exhaustive mutation audit

kmutate with seed 1212 tried all 405 offered changes. The main writer
refused [217 of 238](oracle/kmutate/route_embed.tsv) and the loan code
refused [163 of 167](oracle/kmutate/windows.tsv). There were no timeouts.
[The remaining 25](mutation-survivors.tsv) have a reason per edit. Of
these, 21 are in the main writer, including impossible zero-length
prefixes and equivalent clamp arms. In the window path, two edits change
only the choice of branch at equality, one accepts a tag that immediately
fails the inner check with the same error, and one changes a starting
value overwritten in every arm. The earlier sweep missed two rollback
edits before the all-continuations test was added.

Each exhaustive trial builds a reduced Wasm module from the changed
implementation and unchanged imported definitions, compares the frozen
vectors and calls the nine private tests. A build refusal or trap also
rejects an edit. The driver requires the unchanged copy to pass and the
survivor multiset to equal the reviewed file. Separately, each targeted
change must compile and yield a failing `laser test` result. An independent
`./check.sh k` run from a fresh output directory with RUST_TREE unset
passed all 106 cases, the targeted faults and the Wasm replay.

## Whole-package integration

The full command used an isolated copy of the reference. It substituted
one module declaration and added build-script link instructions, keeping
every libtest case unchanged. The separate adapter links the static K
library. The first exploratory run used a symlinked scratch path and
excluded three direct TCP cases. A Bun test started an indirect loopback
fixture. That run was stopped. The recorded full run uses canonical
paths and a Linux wrapper that denies IPv4 and IPv6 socket creation.
This allows every test to run under the offline lane rule. Network
tests see EPERM. A preliminary browser run also reported a missing
playwright-core module. The lane cannot install it or the pinned
TypeScript tools. The Node fixture's fixed temporary prefix is mapped
to TMPDIR. No assertions, expectations or error paths are replaced.

| Package | Passed | Failed | Ignored | Output |
|---|---:|---:|---:|---|
| exact-static-web | 1,034 | 50 | 250 | [Failures](oracle/failures/exact-static-web.txt) |
| exact-web-routes-check | 85 | 6 | 21 | [Failures](oracle/failures/exact-web-routes-check.txt) |

In the first invocation the web documentation target failed to compile.
rustdoc could not find seven crates (E0463). An isolated [rerun](oracle/failures/doc-retry.txt)
after Cargo rebuilt exact-engine-slice passed the one compile-fail test.
After the compiler refresh and build directory separation, the documentation
test passed as part of the full invocation and is included in the 1,034
passes above. The initial rerun is counted separately. The first results parser
expected integration binaries under tests/. The dependent's check.rs is
at the package root. The current parser recognizes both layouts and
uses the last summary for each Cargo target, avoiding nested Bun fixtures.
The table and evidence were regenerated from both original Cargo logs.

All five tests that actually invoked a writer passed. Each of the 18
observed calls had an input in the harvested vectors. There was no
writer call from the dependent. Its tests link the new module via the
web crate and still exercise unported Rust paths. The lead suite passed
all seven tests, including its two uses of the writer. This leaves the
source at rung 2 and its test at rung 0. No row is claimed at rung 3.

## Comparison of all failed cases

The [control run](stock.json) copied the original Rust workspace into
another scratch tree with no adapter or link changes. It selected exactly
the failed cases from the two Cargo logs and applied the same socket and
temporary-directory settings. [All 50 web cases](oracle/failures/stock-exact-static-web.txt)
and [all six routes cases](oracle/failures/stock-exact-web-routes-check.txt)
failed there too. Each failed at the same Rust source location. This
comparison checks names and panic locations. It does not assert identical
diagnostic text, timings, file names or temporary paths.

The failures include unavailable pinned esbuild, unavailable loopback
sockets, stale content digests and size limits, changed fixture anchors,
missing route records and retired source syntax. The six routes cases
cover two missing-record checks, split bytes, a keyboard seed, a reference
server and a script cost limit. The complete integration command still
returns failure. No recorded expectation was updated. The coordinator
needs the other 43 groups and passing integration before treating the
whole crate as ported.


## Compiler refresh

The pin moved from 2f0700f0 to 9d7587d8 during the initial stock comparison.
Recompiling all eight modules left the embed proof count at 60/96 on both
targets. The graph moved from 529/929 to 527/929. Comparing the generated
native modules isolated both new runtime checks to number.lsrk in base
006. The two products n*32 and m*32 in base_exact at lines 94–95 now use
checked multiplication. The K embed writers use base_validate and
base_quote and never call this number conversion. The vendor snapshot
stays byte-identical. The new Wasm module is 156,981 bytes. Pilot reported
zero fuel exhaustion in the three-arm replay. A separate fresh run without
RUST_TREE repeated all 106 cases, 16 negative controls and Wasm.

For the portable standalone oracle, check.sh now sets
CARGO_PROFILE_RELEASE_LTO=false. Both languages remain optimized. The
change avoids linking thin-LTO Rust libraries with bare rustc on macOS.
The evidence here was gathered on Linux.

The earlier nine pairs for the expanded batch, at commit 17aad7663, had
medians 186.08 ms (K) and 152.75 ms (Rust). Both arms changed substantially
when remeasured after the compiler and link configuration change. Host
load varied and these observations cannot isolate a compiler effect.
The benchmark above and baseline.json now refer to the refreshed build.

Reusing a Cargo output directory for both scratch trees caused the first
repeat of integration to fail before any test, with E0463 looking up the
[adapter](oracle/failures/adapter-link.txt) in web and its
[dependent](oracle/failures/adapter-link-routes.txt). The link-search
directive only exists in the modified build script. The adapter copy now
has a dedicated linked-target under webcheck. Stock uses the original
output root. The retry kept the verified K archive and generated bindings.
The [first invocation](oracle/failures/adapter-link.json) preserves the
failed link and zero observed calls. The rung 3 section in evidence.json
is from the subsequent isolated integration stage. It records both
nonzero Cargo exits, the 18 successful writer calls and the seven-case
lead summary. The complete stock comparison was repeated on that run.

## Joining the publication facts owner

The web ABI now includes the baked marker functions described in
[facts/README.md](facts/README.md). Their record/value and bytecode readers
come unchanged from the plan lane and use base text in the same unit.
Keeping JSON in an imported file while its text dependency was in the
root produced LSR0203 duplicate native exports for base_compare through
base_char_case. The assembler now brings importers of joined dependencies
into the same module, and drops repeated identical vendor inputs. All
shared Web records remain imported by name. Native and Wasm each had
948 approved and 543 residual sites for the first two-group graph.
The 189 embed calls passed on this joined Wasm module.

## Ten-group build

The next merge brought chunks, sanitize, images, styles, draw, records,
modes and edits. The graph also includes embed and facts. The first
combined build exported 99 public web functions on each target, with
3,061 approved and 1,690 residual sites. The 435,077-byte Wasm library
ran 189 embed calls. Check the per-group counts in joined.json. A
symbol check is only a linkage test. See the individual ledgers for
ownership, vector counts and remaining Rust work.

The edits lexer uses the private decimal reader. The assembler joins
number, radix and fields for it, converts leading tabs to two spaces
in scratch, and keeps the borrowed vendor files byte-identical. The
records group needs private diagnostics, host writer and op definitions.
Its dependency closure is selected by declaration name following the
group's own recipe. Contract syntax and URL declarations have separate
owners even though both files are named shared.lsrk.

## Forty-group join

The 17:45 CET merge brought 32 more groups (42 of 44 have landed). The joined unit at first
stopped on duplicate declarations: groups vendor whole modules or keep
mechanically selected closures (linked/, joined/, support/) of the same
unchanged code. join.py now keeps one copy of a vendored declaration when
another copy is identical up to comments and indentation (231 copies on
the full graph) and lists every same-named declaration with a different
body. That found 34 conflicts in two groups: a renamed fork of motion in
styles and stale color and num snapshots in windows. A third group,
modules, has a shift of a u64 by a u32 that 9d7587d8 refuses, then a loop
that fails Lean cutpoints. The combined check holds those three out and
reports each as a failure. The remaining 39 groups verify and build with
Lean for both targets (20,277 approved and 11,443 residual sites each)
and export every public function; the embed calls pass on the joined Wasm.
A link is not a behaviour claim: each group's own ledger states what its
K computes and what still comes from Rust.

## Shared seams under Update 6 (compilers 335a4d45 and 3214567e)

[observed] Most partial rows stay partial because a type that crosses a
group boundary is still held by Rust (SEAMS.tsv). The lead now publishes
those types in shared/, and each group's K reads and edits them directly.
Two seams have a K form in shared/:

- **plan-view** (storage, adopted). plan_view.lsrk fixes one flat word
  layout for the plan's node, region, arm, binding, handler and action
  rows and the string table, and answers web's queries over them. The
  host side (shared/adapter/plan_view.rs) only converts rows. facts
  adopted it, and address_payloads.rs became complete at rung 3. Its
  adapter fills the view, passes the facts other owners hold, and
  applies K's requests to the visit_writes graph. The linked web and
  routes-check suites fail only where stock fails. Skipping any of the
  four K entries makes routes-check fail: 39 newly failing tests each
  for credential, control and seeds, and 5 for attach
  (facts/research.md, Rung 3).
- **publication-files** (map, published). file_map.lsrk holds
  `BTreeMap<String, Vec<u8>>` in two borrowed arenas (`Arena[WebFile]`
  rows in path order and an `Arena[u8]` pool). It supports insert, find,
  splice, remove, ordered rows and a flat host list. The host side is
  shared/adapter/file_map.rs. No group has adopted it yet.

Four seams have K published by their owners: json-value (base 006 json,
checked against serde_json), active-walk (active/walk.lsrk, with the
input tables now in the shared adapter), route-table (exact-route) and
diagnostic (exact-diag). LEAD-NOTES.md maps each Rust call to its K.

[observed] expr-eval is not a type. `expr::constant` returns the value
that `lower_checked` tracks while it prints JavaScript, and `None` when
lowering fails anywhere in the code. A K constant that equals Rust
therefore has to reproduce the printer's refusals as well as its
folding. That requires porting the printer, which the expressions and
lower groups own. A partial evaluator would send the cases it does not
cover back to Rust, and each caller would stay partial (R10).

[observed] Borrowed arenas cross K files but stop at three boundaries.
A borrowed `Arena[u8]` cannot lend a slice (`as_slice requires a local
owner`). A Wasm root cannot export a pub function that takes an arena.
`Arena` has `pop` (returning bool) but no `truncate`. So file_map.lsrk
compares bytes in loops, a group crosses the host boundary through one
exported root that loads and stores a flat list, and the joined build
stages file_map.lsrk as a side module (BLOCKERS.md, items 11 to 13).

[observed] Evidence is in shared/evidence.json, rerun under compiler
3214567e after the 7602c1a53b merge. It covers Lean on native64 and
wasm32, the tests on the three native arms and on Wasm, and the seeded
faults:
- plan_view.lsrk: 94 approved sites and 64 residual checks on each
  target, 9 tests on each arm and 9 on Wasm, and 15 seeded faults
  refused;
- file_map.lsrk: 102 approved and 45 residual on each target, 10 tests,
  10 on Wasm, and 16 seeded faults refused.

kmutate made 200 faults per file (seed 1, compiler 3214567e;
shared/mutation-results.tsv):
- plan_view.lsrk: 197 refused and 3 survived. All 3 survivors are
  equivalent.
- file_map.lsrk: 168 refused and 32 survived. Of the survivors, 17 sit in
  guards no caller can reach (for example, web_files_store checks the
  whole record before its writers do), 7 are equivalent, 5 need an arena
  near 4 GiB, and 3 need an allocation refusal, which a test cannot
  provoke.

Each survivor has its reason in shared/mutation-survivors.tsv. The
unreachable guards were kept, not removed, because they keep each
function safe on its own if a later caller skips the outer check.

[observed] The joined build at 7602c1a53b includes all 42 landed groups
and shared/plan_view.lsrk, with no holds. It gives 43,325 approved sites
and 18,877 residual on each target, 1,787 exports, and 189 embed calls
on a 5,049,563-byte module (LEAD-NOTES.md). file_map.lsrk joins only
once a group imports it. There
are no timing measurements for the shared files yet. Under CLAUDE.md
the facts rows keep Rust in place until parity is measured. The
adopted plan view adds one full table conversion per adapter call, and
that cost is unmeasured. It is the first candidate for the
optimization pass: build the view once per plan, not once per call.

## Style parts and the second STEER round (compiler 3214567e)

[observed] shared/style_parts.lsrk publishes binding-styles.rs `Parts`, the
third shared form, after the plan view and the file map. Its token map
reuses file_map.lsrk unchanged over the same byte pool, which tests the
"published record keeps its name and layout" rule across two shared
files. The declared set is the caller's StyleMask words as a
`Slice[u64]`, not an arena, because the mask has a fixed size. Lean
approves 59 of 81 sites on each target. [inferred] The 22 residual
sites are likely the pool and row reads behind span checks made before
a loop. The residual list has not been read site by site.

[observed] The Update 7 report rules tightened the shared and facts
checks without changing a result: every earlier refusal was already a
failed test in a complete run. facts' Lean approvals rose from 2,191 to
2,222 with the K unchanged.

[observed] A row that passes rung 3's suites can still fail R9. facts'
list_maximum adapter runs under the linked suites with every failure
explained, but no test observes four of its five entries
(facts/research.md). Rung 3 evidence for a writer needs a dependent
test that executes what the writer emits.
