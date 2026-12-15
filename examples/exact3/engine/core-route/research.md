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
