# Independent audit response

The four assigned files remain at rung 2. The [evidence](evidence.json)
and [report](REPORT.md) give the check results. No shipping code changed.

## F1. Repeated requests

The previous hash chain contained one entry per request. Every matching
line traversed all the duplicates. In map.lsrk the requested strings now
share one row per distinct byte string. Each original position holds a
row index. The first live address wins, even for nonadjacent duplicates,
and failures still use the first incorrect position and its predecessor.
One repeated key costs linear work in input bytes and positions.

* `test_ordering_duplicates` checks actual hash values, colliding
  keys, distinct row counts, repeated requests, the first address,
  and both sides of an inversion. The generated Rust vectors also
  cover missing and nonadjacent repeats.
* `oracle/scale.rs` compares the public result with optimized Rust and
  asserts one stored key for 100,000 × 100,000, 1,000,000 × 1,000 and
  1,000,000 × 10,000 requests × live lines. The [paired run](research.md#audit-paired-measurements)
  includes the first shape. No elapsed-time cutoff decides correctness.

## F2. ABI length overflow

The original adapter panicked with `OverflowTrap` on a sparse 2³²-byte
map. It now checks the map length, name-pool length and span-cell count
before packing or narrowing any of them. Oversized inputs go through
`at_ordering_window` in map.lsrk. K selects the offsets and requested
index, carries scanner state across loans, decodes lossy scalars, trims
fields, interprets addresses and picks the first failure. The adapter
copies raw name bytes into K-selected message slots without treating
any bytes inside a name as syntax.

* The same sparse map now succeeds for one matching request and for no
  requests. The harness touches only its prefix. A separate check resumes
  across the u32 boundary. Nine reduced-limit cases isolate the three
  projection sizes. A full 4 GiB string pool and a full Rust conversion
  of the sparse map were outside this shared-host test.
* `oracle/generated.rs` compares the indexed and windowed paths to
  Rust on a million maps, including exact diagnostics. The committed
  vectors feed 12-byte map and four-byte name windows. Tests include
  malformed UTF-8, split multibyte names, short headers, tabs, extra
  fields, trimming, overflows, repeats and inversions. The window path
  can rescan the map per requested symbol. It reuses adjacent equal
  requests that fit in one name loan.

## F3. Aggregate

The integration merge already corrected the lead's four stale rows.
A CSV comparison checked unique paths and every field after prefixing
each local K path with `ordering/`. All four matched. The one source
row is complete and three test rows are replayed. No shared file needed
editing. All six vendored base files match snapshot 007 byte for byte.

## F4. Exact header length

Before changing the index, the auditor's `==10` to `>=10` mutation
failed new Rust-derived cases 14, 15 and 19 on optimized native,
sanitized native and Pilot. The first two are the exact trailing-space
and double-CR examples. The third closes an already live section with
an extra character. Cases 16–18 and 20 cover LF, CRLF, a short header
and reopening. `oracle/audit.py` reapplies the mutation in scratch and
requires those three named failures. The generator varies suffixes too.

## Other observations

K now selects the error path slot at job completion and renders both
zero-write and index-unavailable messages. The stage and diagnostic
tests cover them. The adapter still projects OS errors and executes
the requested file operations and atomic ticket issue.

The default check preserves the failing integration exit. The
`differential` mode separately gates rungs 1 and 2 and writes only
scratch evidence. The default writes the group's evidence for the
lead. ORDER_EVIDENCE redirects that copy. A group-only clone can set
AT_BASE_SNAPSHOTS. The production archive and committed replays build
with `./check.sh build` without the Rust tree.

## Additional mutation checks

The first map sweep accepted a constant hash, a needless page return
on every line and a redundant EOF guard. The new cases check a known
hash and a complete request in a single loan. The first stage sweep
also accepted removing the completion size checks. The earlier short
completion had a mismatched identity too. The new cases pass matching
identities with 7 and 9 completion cells and a 17-cell job, then check
the valid 8 and 18 lengths. They also submit an idle completion.

The final sweeps on 3214567e49 rejected 23 of 24 map, 12 of 12
diagnostic and 12 of 12 stage mutations. Unchanged units retain
34 rejections in 36 trials on 335a4d45. The [survivors](mutation-survivors.tsv)
give the three equivalence arguments. The checker validates the
recorded source and test digests and checks every survivor against
its line. No sampled mutation timed out on the new sweeps.
