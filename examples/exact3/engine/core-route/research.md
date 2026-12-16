# Positional routing in K

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language
**Author:** Codex
**Date:** 2026-12-15

[observed] The route and location K implementations were already present
at 471fed02. Keep their source files unchanged, join the modules in order
and remove only imports and ABI annotations at build time. No additional
URL parser or Rust URL implementation. The Plan types are frozen. For
the plan accessors and Value surface we use wire.rs, a projection into
length-prefixed words, until those operations accept the shared types.
Full Plans include nested and optional fields beyond the native integer
record imports. The generated binding only needs scalar and slice loans.

[observed] The mock plan covers strict and web admission, a retained
query, unknown name filtering, invalid UTF-8 escapes, duplicate keys,
two boot modes, fallback, fragments, selection reads, restore and integer
edges. The first seed changed an unrelated mode test inside the location
snapshot. All tests still passed. Targeting the query declaration
argument killed three tests. Six targeted mutations now cover that call,
root handling, restored-router admission, back depth, spelling cache and
integer conversion. Seventy three-arm tests include one location and one route dependency test.
Loop diagnostics from rtLower and four codec functions leave runtime
checks in place. The release build succeeds with the Lean mask.

[observed] The capture harness includes queries.rs, url_tables.rs and
urls.rs unchanged and intercepts their direct URL calls while linking
stock Rust. The support module runs as part of those tests. Each changed
plan precedes its calls. Each response retains the reason, detail and
fix or the complete successful spelling. Whole integration runs those
files separately with the adapter replacing src/lib.rs. The 752,686
direct calls are a native and wasm replay. Pilot and the sanitizer use
the smaller suite. Method calls internal to CoreEngine are exercised
by integration, not separately captured. Keep Rust. In particular the
adapter holds allocation identity, invokes callbacks, retries a refused
boot and projects borrowed return values. Its private configuration
assumes the public Table remains unchanged after construction. Direct
mutation by an external Rust caller can invalidate that assumption.
No panel under this lane's fence. Astra, Fable and Neon remain open.
No language change proposed.

[observed] Measure strict /products?category=a%2bb including fresh Plan
projection, URL scratch and returned String. Each arm checks its result.
Fifteen paired rounds of 2,000 calls follow two warmups, alternating
order. The Rust median is 2144 ns and K 2012 ns. Paired median change
−10.19%, inclusive quartiles −12.95% and −3.25%. Rust repeat changes
range from −0.09% to +14.35% between quartiles. Raw data in
oracle/bench.csv. This shared-machine result cannot show parity.
The input projection is 282 u32 words, 1,128 bytes. The K working
loan is 4,762 words, 19,048 bytes. Clang reports 192 bytes of stack
for laser_cr_canonical. These are payload and frame sizes, not peak
process memory. Both paths allocate intermediate tables and return
an owned string. Profile persistent plans and copying costs separately.

[observed] Both native and wasm32 replayed 752,686 calls. The first
wasm harness treated a short loan as an assertion failure at full.js:33
on the large capture. It now grows memory and retries using the retained
arguments. The integration gate passed 14 query, six table, two URL and
25 evaluator tests. Replacing a shell runner during an earlier check
left its old shell file offset in the new file, causing an unexpected
EOF after the evidence write. Recheck from the portable entry point.

[observed] The forced native build used --force-all-checks with
AddressSanitizer and UndefinedBehaviorSanitizer. Its separate C reader
also matched every captured response. The native surface probe links
both implementations. It checks 63 combinations of incoming URL,
origin and policy, metadata, pattern validation, redirect fallback,
normal and rooted launches, invalid records, dismissed IDs and
reentrant spelling. That independent probe can also run through
./check.sh surface. Its commands are in oracle/surface.json.

[observed] The portable rerun exited successfully without LANE_ROOT
or KPORT. Lean approved 3,782 sites with 631 residual per target.
All 70 tests passed on each arm and wasm32. The forced and ordinary
replays agree on the capture hash in evidence.json. The integrated
suites again passed 22 and 25 tests respectively.

[observed] The a4758abd rerun replaces the immutable table assumption
above. The public table comes from K. Project the caller's current
rows on each table read, preserving the checked constructor's parameter
order. The surface probe also changed an item pattern, removed a route
and supplied an invalid pattern with a redirect. Results matched Rust.
The host still identifies Rc allocations and delivers callbacks. K owns
cache insertion, validity, spelling completion after reentry and the
index into the pinned region. This retains a whole region for one cached
read and rebuilding mutable rows adds work outside the strict URL benchmark.
Direct exact-route re-exports belong to that dependency.

[observed] Audited both flattened sources. No unresolved calls, duplicate
declarations, dynamic eq_at, signed wide slices or f32 literal arithmetic.
The largest replay buffer is 32 KiB plus the plan and helper frames.
Both wasm links specify a 1 MiB stack. The navigation vectors exercise
the buffer on wasm. Native record imports cannot replace the cross-file
calls or the wasm join. All 70 tests passed on all arms and wasm,
six mutations failed, all 752,686 calls matched on each full replay
and the suites passed 22 and 25. Lean approved 3,788 sites and retained
641 checks on each target.

[observed] Reran the same strict URL measurement. Medians in ns per call
were 2,396.02 for Rust and 2,137.98 for K. The paired change was −10.63%
with inclusive quartiles −11.91% and +4.71%. Rust repeat quartiles were
−4.19% and +47.58%. The same projection and scratch sizes apply. Clang
reports a 224 byte frame for laser_cr_canonical. No parity conclusion.

## Compiler 378c10b8 and Rust 1.100.1

[observed] Three vendored route loops put a heap read in the guard
ahead of the invariant. The join now keeps the same bound at the head
of an unconditional loop and tests the exit immediately below it. It
requires a unique match in each of codec, index and table. This keeps
the shared snapshot unchanged. A serializer test checks the last valid
stack slot at depth 128 and refusal at 129. The other silent-result
checks found no live misuse in the library or replay.

[observed] The default kmutate sample initially left 62 of 160 changes
alive. New checks exercise descriptor and plan damage, route flags,
the last available node, duplicate routes, policy overrides, missing
parameters, router identity and primary and secondary tab selection.
One change survived the second run. At the end of a map both delimiter
searches return the same length, so the extra iteration emits nothing.
No run timed out.

[observed] Lean approved 3,790 sites and kept 639 residual checks on
each target. Both standalone builds passed without a Rust tree. The
three arms and wasm32 each passed 81 tests. The initial summary counted
79 from the replay and omitted test_loc_policy and test_route_crease
from the joined modules. The driver now checks the full count against
both runners. All six targeted changes failed. The 752,686 captured
calls matched on native, wasm and forced ASan/UBSan. The adapter passed
22 unmodified crate tests, 25 evaluator tests and 63 entity probes.

[observed] Over 15 pairs of 2,000 strict URL calls, median times were
2,371.81 ns Rust and 2,063.83 ns K. The paired change was −13.75% with
inclusive quartiles −14.48% and −12.69%. Rust repeat quartiles were
−1.04% and +8.03%. The K projection is 1,128 bytes and the working
loan is 19,048 bytes. Clang reported a 224-byte canonicalization frame.
The benchmark includes packing and string construction. Cache retention
and mutable row projections still need integrated measurements. Keep
Rust until those costs and all primary workloads establish parity.

## Clean checkout audit

[observed] From archive 3bb936a57 the full gate passed. Hashes of all
68 files under the crate stayed identical. Standalone native64 and
wasm32 builds passed with RUST_TREE unset. Each full check now compares
the fresh vector text and the decompressed capture with committed
answers and writes current evidence under CARGO_TARGET_DIR. The overlay
uses Python file copies and the system archiver. This run used macOS
arm64. Linux x86-64 remains unmeasured.

[observed] The route wire checks word offsets and string and workspace
lengths before passing a u32 to K. The harness checks the last accepted
width and the next integer without allocating a multi-gigabyte plan.
Plan and table errors propagate at the Rust boundary. An operation
whose public signature provides no refusal channel can still panic
when a projected heap cannot be represented. The reference keeps
the original Rc identity and re-exports from the route dependency.
All other route results use the current call or the K state retained
by the constructor. The generated fix strings are static literals.
K selects the actual refusal at runtime.

[observed] A separate trace of the compiled replay entered 36 of 36
local K functions. This measures entry only. The regular three-arm
and wasm suites passed 81 tests, including the two imports. All six
targeted changes failed. The full replay again matched 752,686 calls
on each backend, and 22 crate tests, 25 evaluator tests and 63 entity
cases passed. The fresh sample rejected 159 of 160 edits. The remaining
empty map iteration is documented in mutation-survivors.tsv.

[observed] With checked plan widths, 15 paired strict URL rounds gave
2,218.94 ns Rust and 1,869.29 ns K per call. The median paired change
was −7.71% with inclusive quartiles −17.13% and −5.43%. Rust repeats
ranged from −11.21% to +9.26% between quartiles. The 1,128-byte
projection, 19,048-byte loan and 224-byte canonicalization frame
remain. The control variability and unmeasured integrated path rule
out a parity claim. Keep Rust.

## Independent audit rerun on 2f0700f0

[observed] The original projection reused table indices after edits.
Keeping declaration bounds in two header words lets K bind the name
against the original rows even after a swap. Constructing the filtered
list before the raw fallback fixes plans whose targets are all absent.
Seven mismatches in the new vectors preceded those fixes. All 84 vectors
and private cases passed, with 99 tests per backend. Lean approved
3,794 sites with 639 residual per target. The supplemental comparison
covered nine million public calls and every Unicode scalar for whitespace.
See AUDIT-RESPONSE.md for the live-table and mutation results.

[observed] For the strict URL in 15 paired rounds, the Rust median was
2,358.90 ns and K took 2,176.33 ns. The median paired change was −7.90%
with inclusive quartiles −17.11% and +1.57%. Rust repeat quartiles were
−15.48% and +1.96%. The existing 1,128-byte plan projection and
19,048-byte loan now accompany a 288-byte canonicalization frame.
The integrated cache retains its region, and the probe does not time
editable-table projection. Keep Rust pending integrated comparison and
profiling. The two-word change requires no language extension.

## Integration tip 03cc7428 on compiler 3214567e

[observed] The route and location ports had changed upstream since this
lane copied them (471fed02). Upstream route fixed the three heap-guarded
loops itself, filters linear matches by the raw first segment, keeps the
last declaration of a repeated name for projection, and adds a capacity
answer. Upstream location adds tilde-framed metadata fields, numbers each row
in slot 14 (15-slot rows), marks rows that are both tab and not-found `B`,
inserts page slugs in order, keeps the last page domain per name in
`loc_declared`, takes UTF-8 validation from base text and adds reply hooks
in header words 17, 19, 27, 28 and 30. All 28 route and location files are
now copied unchanged, with `index`, `input` and `hooks` added. Base snapshot
007 `text.lsrk` supplies `base_validate`. The join no longer edits vendored
loops. It still drops imports and ABI marks, and it turns leading tabs into
two spaces because base indents with tabs.

[observed] core-route builds location rows itself. `cr_routes` now allocates
15 slots, writes the row's list position in slot 14 and writes `B` for a
not-found tab. `cr_resolve` already zeroes the 32-word header, so the new
hook words stay off. No other K change was needed. The full check passed
212 of 212 tests on each of the three arms and on wasm32. That is up from
99 because the newly vendored location modules carry their own tests. Lean
approved 4,201 sites with 779 residual on each target, against 3,794 and
639 before. The larger join accounts for both numbers. All ten seeds failed
at least one test. All 752,686 captured URL calls agreed on native, wasm32
and the forced sanitizer build. Rung 3 holds: 22 of 22 crate tests and
25 of 25 exact-core-eval tests. The 63 entity combinations agreed, and 15
generated groups each compared at least a million calls.

[observed] Per-entry K controls (review item 1). Of 43 public adapter
functions, 24 failed the generated comparison when every K result under
them was corrupted, and none passed. The other 19 make no K call:
heap and wire marshalling (`Heap::node`, `entry`, `router`, `list`, `text`,
`num`, `value`, `table`, `read_entry`, `read_router`, `Wire::current`,
`Wire::plan`, `width`) and the six getters `presentations`, `splits`,
`window_policies`, `identity_queries`, `detents` and `launch_refusal`. Those
return lists that `cr_new` or the launch entries build in K. Their builders
were refused. See `oracle/entries.tsv`.

[observed] Timing after re-vendoring (strict `/products?category=a%2bb`,
15 paired rounds of 2,000 calls, `oracle/bench.csv`). The Rust median was
2,844 ns and K took 3,281 ns per call. The median paired change was
+11.82% with inclusive quartiles +6.25% and +23.82%. The Rust control
quartiles were −5.49% and +5.76%. Two uncommitted repeats of the same binary
gave medians of +8.22% and +10.27%. The host load average was 50 to 80, and
Rust itself measured about 25% slower than in earlier runs. Before the
re-vendor, K was 7.90% faster (median). The upstream location now does more
work per call: in-order page insertion, tilde field decoding, the pattern
index and base UTF-8 validation. Those, not core-route's own K, are the
likely cause. This is not profiled. Keep Rust. Profile the vendored
location path in the separate optimization pass.

[observed] Mutation sweep after re-vendoring (review item 6). The first sweep
of `declarations.lsrk` left two survivors. The recorded reason for
`legacy: false` → `true` ("loc_canonical reads legacy only with not frag")
was wrong once upstream `loc_fallback` began copying the first live route's
places, contexts and implied route into the not-found row when `legacy` is
set. Rust's typed `canonical_resolved` builds a main-only, context-free row.
The new `tab_contexts` table (a non-tab first route, two tabs, a not-found
row) with `/nowhere/7` now refuses that change. A region exactly the plan's
length in mode 6 now refuses `a.len<plan.len` → `<=`, which the adapter's
retry had hidden. With 37 new vectors and one new private test, all four K
files were swept again: declarations 40/40, routes 39/40, selection 40/40 and
values 40/40 refused. The routes survivor (`routes.lsrk:88`) is equivalent
because upstream `rtParent` already maps every out-of-range parent to the
row count. The full check passed again with 249 of 249 tests on three arms
and wasm32, 244 vectors and the same Lean, capture and rung 3 numbers.

[observed] Second merge (31a62078). Location `model`, `restore`, `table` and
`url` changed again: absent parents are now 0, framed empty parents are
present, there is a lossy UTF-8 helper, and typed restore limits are checked
in preorder. They were re-vendored unchanged. No core-route K change was
needed. The full check passed 249 of 249 tests on three arms and wasm32.
Lean approved 4,213 sites with 779 → 781 residual per target. All 752,686
captured calls agreed, rung 3 held at 22 and 25 tests, and 24 of 43 entries
refused corrupted K. The four K files were swept again on these vendors
with the same results (159 of 160). The check verifies the recorded sweep
hashes.
