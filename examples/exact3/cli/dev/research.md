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

## Input watch

The 18 sequences in oracle/watch.jsonl encode 247 changes. Each row
contains an observation or callback action, visible file size, hidden
import size, surface size, presence of the strings directory and
the manual flag. Zero size denotes absence. The second array records
the Rust callback count. The comparison uses two isolated real
directories. It also runs the original macOS package closure and
two-target retirement tests without changing their bodies.

K owns the sorted stamp tables, target membership, removal,
directory stack depth, refresh before publication and callback
order. Rust retains the live directory handles, performs each
requested metadata lookup, lends the allocation for the numeric and
byte tables and converts Unix path and time representations. The
provider path comparator and surface file name come from the
unchanged Contract CLI publish source in vendor/contract_surface.
The macOS K provider has no watch_inputs implementation yet. Use
the real Rust provider as the local dependency until that lands.
The current key codec targets Unix paths. The Windows path
representation and probing of file names with trailing separators
are open. The watch row therefore stays partial.

The first extraction selected the wrong end of the test module
and failed Rust name resolution. A live invalid-byte filename
returned OS error 92 on this Mac. The K suite checks that byte
directly and Unix filesystems that accept the name run the live
case. The initial Wasm build failed the Lean cutpoint check for
xdw_run. Splitting a single observation and the bounded copy from
the outer sequence traversal kept all checks intact.

The [watch cost](oracle/watch-cost.json) uses a 64-file tree, 150
captures per process and a manual callback every tenth capture.
The first snapshot is outside the timer. Original Rust and the
adapter ran the same operations. Median times in µs were 783.97
and 782.79. The paired change was -16.7% [-41.9, +51.0]. The
repeat of Rust measured 792.21 µs and +31.6% [-57.9, +112.1].
Peak RSS in bytes was 3,112,960, 3,276,800 and 3,096,576.
The intervals do not establish parity. The terminal rerun in the
same joined binary also showed a regression of +67.0% [+43.3,
+116.6]. Its earlier measurement remains in terminal-cost.json.

## Sub-RFC for byte spans from a sorted table

An internal accessor returning a subslice of the name arena
failed with LSR1002. The suggested project parameter failed to
parse. The table repeats the checked tail and take expression at
each call. Permit a helper returning a proof-bound span with one
named input lifetime. Check alias rejection when a caller wants
to compact the table during a borrow. Compare the generated bounds
checks and timing of a large sorted insertion with the existing
offset implementation before adopting the change.

## Watch boundary checks

The first pair of sweeps caught 39 store faults and 36 controller
faults out of 40 each. Added cases include unused time payloads
with no modification time, short completions, mismatched requests
and directory stack underflow. The rerun caught 40 and 39 with no
timeouts. The remaining header comparison cannot change the result.
See ../mutation-survivors.tsv. The dev rerun made 1,080 Wasm calls.
