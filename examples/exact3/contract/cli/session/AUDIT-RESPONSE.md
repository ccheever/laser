# Session audit response

This response covers the Exact3 pin fa6a2bcc and Laser 3214567e.
Keep shipping Rust. The source rows remain partial. The native replay
of incremental_session.rs cannot substitute for the complete K driver.

## F1. Concurrent file loads

Reproduced the wrong File and the panic in separate processes against
the pre-fix adapter. The first trace diverged at step 1026 on counters
and at 1027 on the file. The other aborted at the empty lease unwrap.
A single session spill key table was paired with different loads' payloads.
The solution in file_load.lsrk stores the evicted path bytes and four
digest words on the load that owns the displaced lease. A load keeps its
own frontier through a second load and through cache clear. A live hit
wins over a private spill. Promotion moves the old victim or retires the
hole. The shared cache module selects the corresponding lease moves.

The [driver](oracle/loads.rs) links both actual cache modules. It checks
the parsed File, the four summary sets and both file counters on every
read. The original sequences matched on 1,028 and 1,027 reads.
The additional clear and repeated switching cases matched on 1,286
reads each. The cache was lowered to rung 1 during repair and returned
to partial rung 2. Unbounded ownership across arbitrary sessions and
tick wrap remain outside this evidence.

## F2. Fresh checkout

Updated vendor/base/SNAPSHOT to 007 and compared both files with the
latest publication byte for byte. The check stages its sibling sources
under CARGO_TARGET_DIR. Supply the environment in README.md. The check
and helper scripts no longer require a lane-specific source path.

## F3. Integration gate

The unchanged Cargo suites retain their exit status. The runner isolates
the small-stack abort in its own process to allow the remaining cases to
finish. It never converts an abort to a pass. The control uses a separate
unmodified tree and target directory. See [REPORT.md](REPORT.md) for
the comparison. This gate still prevents a rung 3 claim.

## F4. Bypassed adapter

The previous inventory could not detect the early Rust return in the
generated source_graph body. The check now pins the SHA-256 digest of
each full rendered file in addition to counting its calls. For the graph
probe, bypass.py extracts the actual rendered method and compiles it
against a deterministic base and tail. It exercises the success and
refusal paths. I reinserted the original early return in a scratch copy. The call
counts still matched, the digest rejected it, and both graph stubs
returned exit 0 with that change. Each produced the required exit 9
without the change. The unchanged linked
control succeeds and all 72 single-binding substitutions fail. Direct
probes of some other generated calls and digests are narrower than
driving every Rust caller with a fault. No complete R9 claim follows.

## F5. Mutation records

The two tables in oracle/failures use result for the final outcome.
Initial outcomes and compiler provenance remain visible. Only changed
implementations get new samples. oracle/retry.py replays surviving
sample rows with the strengthened vectors using the same seed and order.
[mutation-survivors.tsv](mutation-survivors.tsv) explains the remaining
cases. No timed-out fault counts as a refusal.

## F6. Observation growth

Replaced the insertion loop with linear monotone handling and an
in-place heap for general input. The packed comparison counts components
and preserves the first encountered representative at deduplication.
The [paired trial](scale-shared.csv) checks both paths against ordered
output at 20,000, 40,000 and 80,000 paths. Descending medians grew
1.80, 3.62 and 7.26 ms. Rust took 1.24, 2.50 and 5.04 ms.
Mixed input remains slower. [research.md](research.md) gives the
ranges, memory requests and comparison limits.

## Other findings

Native K tests now cover invalid UTF-8 in a row array. The generated
driver counts each comparison at the assertion site and reports all
entry counts independently. The nine groups and three cache entries
each ran one million cases. The decoder split was 505,718 accepted
and 494,282 refused per cache entry. The 32-bit observation and
overlay bounds still differ from unbounded Rust allocation on this
host. Status 7 is exposed by the K tests and the adapter can panic at
that boundary. This remains an R12 blocker.

## F7. Observed spelling of equal paths

Reproduced with audit seed 2. Rust's sort_unstable and dedup can keep
a different spelling of component-equal paths than the earliest one,
and K kept the earliest. session.rs was lowered to rung 1.
observe.lsrk now follows ipnsort's decisions for this element size.
These are the run detection, the pivot tree, the cyclic partition with
an equal-ancestor branch, the stable small sort and the heap fallback.
The Rust oracle records the audit frame, six tie partitions and five
inputs built to reach the heap fallback and a broken descending run.
Fresh Rust output matched all committed vectors. K passed all 79 group
tests on native O3, ASan/UBSan, Pilot and Wasm. Of 40 sampled faults
in the new sort, 36 were refused and four are equivalent (see
mutation-survivors.tsv). session.rs returned to partial rung 2.
