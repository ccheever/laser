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
