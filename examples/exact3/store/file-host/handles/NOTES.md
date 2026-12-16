# File descriptors and retirement

K checks device and inode identity before a reopen, includes both
permanent descriptors in the total and detects the first use since
call start. The eviction step returns 0 at the target size, 1 to skip
a candidate in this pass and 2 to check its sync and metadata before
closing. The gather cursor carries unread progress across contiguous
buffers. A return of u64::MAX means the first buffer is still partial.
A real Rust slice is at most isize::MAX bytes.

## Retirement

The replacement for src/native/retire.rs keeps a K NameJournal and the
initialized bytes it indexes. A NameJob is live until completion or the
first failed effect. The K steps select metadata, log length or the
known run length, request space, plan the barriers and commit the unlink.
An unsuccessful sync leaves outstanding names intact. A barrier on a
different directory has no effect. K computes the held total, selects
the Unix leaf, and updates idle, sweep and sync observations.

The host converts the surrounding volume's Entry into the four input
kinds, lends the requested capacity, supplies the seed switches and
executes the requested stat, armed barrier and unlink. It converts leaf
bytes to a lossy String for the observer. Outside retirement, the
descriptor map, opening and retry loop, volume and web bindings still
live in Rust. See [the shared contract](../EXPORTS.md).

## Checks

Run `./check.sh` here for this group. The shared runner replaces the
entire retirement module in scratch. The other groups retain their Rust
implementations during this check. Run `./check.sh` at the crate root
for the combined tests and negative controls.

* The group Lean pass approved 21 sites and retained 16 checks.
* All three arms replayed 438 fixed and seeded vectors and 174 distinct observations.
* The check rejected 18 targeted changes and 7 skipped calls.
* File-host passed 1,007 tests and SQLite passed 56, with 124 ignored by default.
* The joined check compares the reference and candidate against a
  recording host after each of 525 steps. It tests a million generated
  Unix leaf lookups and rejects both omitting and replacing the result
  of each of five runtime bindings. The recorded steps run on wasm32 too.
* The unchanged descriptor and scalar retirement sources keep their
  original sweep. See [the additional sweeps](../shared/sweeps.tsv)
  and [two equivalent changes](../shared/mutation-survivors.tsv).

The [extended check](extended.json) runs the hourly gather and range
case, then all checked pointer and read_work cases with observe enabled.
It ties all 28 names to calls after K dispatch. The runner compares
the distinct observations with Rust and replays them on the three K
arms. The first run yielded 49 observations in seven tests. These
overlap the default replay and are counted separately. Descriptor
numbers and counts may vary across runs.

## For the lead

The initial shared declarations remain frozen. The native retirement
path uses the name operations and journal. Other users of Names still
need to adopt the complete session table.

### Descriptor exhaustion

The [limit run](limits.json) executes both tests from descriptors.rs
with observe enabled, including the ignored parent. It requires one
distinct child process per mode. The original parent checks the two
expected failures. Each child must reach at least one K descriptor
binding. The six children produced 12 distinct observations, which
matched the Rust bodies and passed two replay functions on each arm.
The scratch recorder buffers observations in memory until the thread
exits, so tracing needs no extra open descriptor during exhaustion.
