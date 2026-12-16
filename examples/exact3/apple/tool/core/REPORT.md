# Apple tool core

This lane covers only the five assigned files. The source and test
rows refer to the pinned Rust files. The current compiler and reference
identities, commands, outcomes and native call counts are in
[evidence.json](evidence.json).

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 2 | 3 | 1,979 | Core product (partial), Tier-2 plan check (complete), core tests (replayed) |
| 1 | 2 | 513 | Counted loader (replayed), compile products (partial) |
| 3 or 4 | 0 | 0 | No integrated or audit credit |
| Total | 5 | 2,492 | 1,069 source lines and 1,423 test lines |

## What passed

* The optimized native library had 924 Lean approvals and 421 residual
  sites. Loader history had 254 and 268. The lead's 512-source join
  across 15 groups had 17,087 and 9,568.
* All 735 core cases (724 Rust answers, eight protocol checks and
  three source guards) and two loader cases passed optimized native,
  ASan/UBSan, Pilot and Wasm. With the Rust tree unavailable, 732
  core cases and both loader cases still ran. The source guards use
  the original build.rs and two edited copies.
* All 1,000,000 additional Cargo streams agreed. Of 44 seeded edits
  across 11 production files, 37 failed the original comparison and
  six failed additional tests. One is equivalent. Each of 39 runtime
  entry refusals caused an expected test failure. The entry controls
  include 25 core, nine loader and five additional boundary probes.
* The focused run passed 20 core and 21 Tier-2 tests on stock, K and
  the joined graph. Per-test traces show 17 core tests entering core K
  and two entering selection K. The source guard reads build.rs.
  The extra boundary fixture passed on stock and K, including command
  setup, provider conflicts and a refused registry update.
* All six counted-loader cases passed. Plain and captured sessions
  copied zero records at 8, 64 and 512 retained turns. Both deliberate
  cloning controls copied 8, 64 and 512 respectively.
* The separately enabled Tier-2 promotion case built a simulator
  product through K and verified that its executable included
  GlyphTextView and omitted Tier2StressLabView. The initial attempt
  linked a macOS loader object. Scoping that loader to host tests
  fixed the error. Stock Rust passed that case as well.
* The real exact-macos dependent passed 128 active tests in 14 suites,
  including rustdoc, with 77 ignored. The traced run recorded 359
  K no-std decisions, 22 admissions and 44 archive recipes.
* The paired optimized benchmark counted 1.1 million true decisions
  out of 2.1 million on both sides. Median process peak RSS was
  2,113,536 bytes for both. The median time ratio was 0.941 and the
  bootstrap interval included 1. See [research.md](research.md).
* The lead's manifest verified all 274 package files and the frozen
  layout digest. The repository check passed its budgets, 22 tests,
  issue validation and LLP checks.

## Why rung 3 is open

The library reported 423 passed, one failed, 43 ignored and one
filtered on each side. Swift has 23,066 lines against 23,000 allowed.
The signal test targets PID 1 and was excluded on both sides. The
assigned external tests reported six passed, one failed and 55
ignored by default. Caltrain's release guard requires the old advice.
The first unwrap prevents its remaining assertions from running.
The focused and external counts overlap the checks above.

Running the 55 ignored compile products explicitly gave 48 passes
and seven failures. Caltrain development and both Canvas variants hit
a CoreDrawing versus CoreEngine type mismatch. Four reference products
failed Swift compilation against SessionView. A stock rerun reproduced
all seven cases and matched their compiler diagnostics. The SDK run entered
at_core_initial 54 times. The separate Caltrain type-check goes directly
to the Canvas provider.

The core adapter still retains build state and handles and drives
the paired product builds. Several providers remain outside this
group. The allocator evidence is native only. See [BLOCKERS.md](BLOCKERS.md)
for failure text, the isolated rustdoc rerun and authoring friction.
The host comparison and SDK suite ran as separate jobs using the
same checker functions and independent Cargo targets. The first 55
SDK cases ran before the loader isolation fix. The separate simulator
promotion case was rerun with the fix. No production Rust, test
expectation, shared declaration or ledger changed in the reference.
