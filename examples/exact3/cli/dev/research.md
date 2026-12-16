# Development command experiments

## Terminal guard

The Rust oracle includes the unchanged functions from terminal.rs
with a local std module for deterministic TTY, environment, child and
hook observations. Neither arm changes the real terminal. Every case
checks the arguments, stream inheritance and null streams, plus an
ordered trace of command failures, returns and callback effects.
There are 16 flag combinations, 729 status sequences on the live
pair, three cleanup schedules and six byte strings. The hook runs
both before and after ordinary destruction. The first sweep missed
the incomplete last scalar. A separate truncated sequence kills that
mutation. The first directed rerun referenced a missing vector and
stopped with StopIteration. Adding the vector produced 14 refusals.

[The measurements](oracle/terminal-cost.json) alternate 15 orders of
optimized original Rust, K through the adapter and a repeat of Rust.
Each process does 10,000 simulated guards including trace allocation.
The medians are 1.869, 2.897 and 1.817 µs per guard. The paired median
change for K is +65.0% with a bootstrap interval of -2.4% to +146.5%.
The repeated Rust control gives -16.9% with -35.9% to +79.2%. Peak
RSS is 2,949,120, 3,014,656 and 2,949,120 bytes respectively. No parity
claim. Real stty startup and blocking prompts are outside this cost.

## Sub-RFC for borrowed operation arguments

The command and its arguments currently cross the ABI as a copied
NUL-separated buffer. Can a generated read-only view of a static
list give the host separate byte spans with a proven lifetime?
Measure a version that removes string copying and splitting while
keeping validation of host output, reentrant panic restoration and
the saved-mode lifetime. Compare with direct Rust argument lists
and reject a design requiring a general allocator or an unchecked
pointer. The lane excludes reviewers. All three seats remain open.

The repeat automatic sweep refused all 40 seeded changes with no timeouts.
