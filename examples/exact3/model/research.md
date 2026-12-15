# Model study

The first slice checks Verdict::delivered against all 22 variants, including
the difference between AppRefused and ReplyRefused. One three-arm test
rejected swapping CommitRefused for AppRefused. Lean approved 5/5 sites
including test code. This is scalar work without allocation. There is no
useful standalone timing claim.

The workspace offline run stopped at "can't checkout from
'https://github.com/expo/ibex3': you are in the offline mode (--offline)".
Isolated model first reported "locked to 1.0.230" with only earlier serde
versions cached. One cargo fetch in the isolated copy obtained serde, core
and derive. oracle/model.lock is the pruned pin. The reference then passed
58 tests. On this machine ld64.lld reported "unknown architecture
arm64e.x1-macos" for the default SDK. Selecting the installed 26.5 SDK
worked. Static archive generation reported "ar: illegal option -- D".
The harness compiles the emitted C directly with contraction disabled.

The baseline will time a whole mutation schedule from construction through
trace publication and destruction, optimized on this host. Alternate order,
compare bytes and retain raw elapsed times and peak process RSS. This is
a baseline, with no replacement or speed claim.

The version 2 slice matched 6,684 native cases, including each truncation
and each single-byte x replacement in the goldens. The first run differed
on an empty ticket list ("0 0 unknown" vs "0  0 unknown"). Preserving the
empty join fixed it. Lean approved 592/1039 sites, leaving 447 checks.
Nested table matching initially failed the Lean cutpoint for model_tag.
A single scan with a running equality flag passed. K owns linked rows
and byte spans within one loan to keep Wasm freestanding. This spends
eight bytes for each intermediate byte and uses linear list lookup.
