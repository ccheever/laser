# Grid sizing audit response

The audit confirmed both fractional-track tests and disputed sizing.rs.
The source row was lowered to partial at rung 2 while the findings were
open. The new [vectors](oracle/edges.rs) preceded the K changes.
[Evidence](evidence.json) records the current runs. The adapter replaces
only sizing.rs in the disposable integration tree.

## G1. Rust finalizer bypass

[The edge driver](oracle/edges.rs) clears a method mask before each
observed operation and requires the corresponding bit afterward.
[The probe](oracle/edge_check.py) sets that bit in a test copy of the
generated bindings after the native call returns successfully. It
compares the outputs to the original Rust functions in both profiles.
It observes init, step, need, intrinsic, contribute, another, area,
edges, edge and finish. A call to append or read cannot satisfy finish.

The control using the stock Rust module misses all ten methods. A second
control puts back Rust's Fraction, FindFr and finalize_simple_tracks
while retaining the K axis. Its release answers match Rust and only
finish is missing. Both controls run inside the check. I also ran the
whole check on a copy with the latter bypass installed as the candidate.
It exited 1 with the following output.

```text
AssertionError: debug: no completed K call for ['finish']
```

## G2. Successful Wasm compilation used to fail the check

The arena build used to require a LaserArena diagnostic. Both the
unmodified kernel with growing arenas and the older fixed-array replay
now have to compile with Lean and run all 64 traces in Node. The driver
refreshes its memory view across growth. This tests the Wasm sizing
kernel. The generated owner lifecycle and Rust adapter run natively.

The script uses the environment for the compiler, Lean checker, caches
and reference tree. Cargo runs offline and locked. Release LTO is
disabled for linking standalone oracle drivers. The signed request
now uses Slice[i64] directly. The archive's `./check.sh build` needs
neither Rust source nor a Git worktree.

## G3. Simple tracks and signed factors

Before the fix, F02 gave starts 0, 30, 45 in both builds. Rust gave
0, 45, 80. The synchronous path now counts every row for alignment and
gaps, while the resumable path still skips collapsed rows. The collapse
flag survives the edit. F03 raised a negative base from −100 to −10.
K now checks the signed high limb and expands only positive weights.
The base remains −100. A further mixed case exposed the unsigned
comparison during freezing. With a positive base and negative factor,
the first track must freeze and the bases must be 5 and 5. The old
result was 5 and 20.

[Debug](oracle/edges-debug.tsv) and [release](oracle/edges-release.tsv)
each contain 87 output rows including the three cases. The signed_simple
K test checks internal flags as well. The regression list removes each
of these corrections in a fresh joined source.

## G4. Stale join and evidence

The first rebuild after merging reproduced the audit's owner digest
beginning 8884e52f and the 153 and 191 residual counts. The new check
hashes both the exact owner input and the extended layout join. It
also verifies the compiler binary and owner source remain unchanged
throughout the run. The updated owner digest begins 15cd6088. The
extended join digest begins 8dd0217f. The current tool revisions,
commands and host counts are in [evidence.json](evidence.json).

Sizing has no private base copy. The lead's fields, number and text
files matched snapshot 006 byte for byte. The lead checks that snapshot
at grid scope. Both assigned Rust paths occur once across coverage files.

## G5. Accepted K mutations

* P1 changes the coalescing threshold. The exact_boundary test submits
  a repeated two-track span with axis count 4,096 and requires two
  nodes. The existing recent test exercises the 4,097 case.
* P2 takes another step when remaining space is zero. With a nonempty
  candidate list, zero must finish immediately while one unit starts
  a freeze pass. The zero_remaining test checks both statuses.
* The earlier audit's authored floor, baseline adjustment, field merges
  and inverted clamp mutations have dedicated checks. They examine the
  intermediate state before a later step can hide a wrong value.

The [regression list](oracle/mutations.tsv) requires the named K test to
fail for each change. A compiler failure alone cannot pass that check.
The [new sample](oracle/kmutate.tsv) records 40 faults per production
file with seed 5. Of 240, 230 were rejected immediately and none timed
out. The extra checks for eight survivors are listed below.

| Source line | Check |
|---|---|
| axis 239 | initial checks Around with zero rows and one row |
| flex 34 | initial checks the change and freezing flags |
| groups 110 | exact_boundary rejects a baseline whose end equals the prefix length |
| owner 86 | refusal.rs forces an allocation failure and checks that retry on the same draft fails |
| spread 44 | plan_state checks the preferred bit before scanning |
| spread 75 | plan_state checks all five maximum tags at stage 2 |
| spread 150 | plan_state checks the unit weight on a nonflexible target |
| spread 155 | plan_state requires refusal when the dirty list cannot grow |

The owner fault was reintroduced separately. The test failed on the
first contribution after restoring the allocator. The allocation wrapper
is linked only into this test. [Two equivalent changes](mutation-survivors.tsv)
remain from seed 5. Three earlier equivalences are retained with updated
line numbers.

## G6. Positioned line overflow

With first line 10 and gap 3, the old release adapter returned None for
i64::MIN and i64::MIN+9. Rust returned Some(3) for both start edges.
K now forms the wrapping difference before checking the sign and
selecting the last track. A separate checked mode reports overflow
to the adapter, which panics in debug. The probes also check gap 44,
the first nonoverflowing line, a negative origin, end edges and
i64::MAX. The direct wrap test rejects the old comparison. Both profiles
use the same K library with the checked flag supplied by the adapter.

## Scope of the claim

K owns the sizing draft, calculations, progress and queries. Rust still
supplies sibling track resolution, style, repeat and coverage and holds
the session handle. The arena index limits are described in [README.md](README.md).
The input is typed layout data. No text parser, serde conversion or
platform math function is involved. The supplemental ignored block
failure is recorded separately in [REPORT.md](REPORT.md).
