# One contract across a split and two procedures

[Plan](../../../../llp/0049.017.014-machine-control-across-languages.research.md#frozen-counter-trial).
A development comparison. The [common brief](brief.md) went to fresh
K, assembly and Rust authors working separately, each with up to
ten minutes. They get no results, reference source or competing
implementations before declaring their work frozen. The problem was
public. O2 and O-Astra are sealed earlier experiments, not new blind
authors. The benchmark adapts their public interfaces privately.
No unfinished O tree is a build input.

## Before measurement

Use K compiler SHA-256
`334569303ae682d242d7f0a6c4483445731ac8f0d8e24cc53a3129ef5d0f1e47`
and checker `431d2ba27a0c69c9085947fa20b3d35c971327feeed2f5f3271779e2fc844159`
from the previous VM comparison. Use the pinned [O sources](peers.sh).
Interpreting code requires the declared ownership and no-write
conditions in the brief. Test every entry against the same [Rust
oracle](../packet.rs), incorporating canaries. Check repeated calls
on the same storage against a reference after the timed loop. Record
missing variants, diagnostics and verification boundaries. Final state
equality cannot prove that a failure made no transient write.

Primary workloads are rotating tiny calls, 257 and 4096 distributed
keys, a single hot bin at 4096, a late invalid key at 4096, and a
batch with input copy, call and consumption of all words at 1024.
Keep early failures and mixed alignment. The synthetic task has no
shipping product. Use both tuned and ordinary Rust as well as an
independent Arm64 control. Test 21 paired processes per placement
with randomized ordering, a duplicate Rust arm, seed 25163, two
different link orders and 10,000 paired resamples. Report paired
medians and 95% intervals per workload. A lead requires an upper
endpoint below one in both and median savings greater than 2% and
the duplicate interval's maximum distance from one in each. No
adoption or qualification claim. Measure time inside the process,
process peak resident memory and explicit buffer bytes separately.
Count caller adaptations. Record whether physical calls survive
linking. Keep the original freezes separate from any development
repairs.

## Reproduction

Darwin Arm64 on Apple M5 Ultra, Clang 21, Rust 1.99.1, Lean 4.36.0,
Python 3.9. Use LLVM 22 on PATH for `llvm-objcopy` and `llvm-mc`.
See the [VM freeze](../README.md#reproduce) for K compiler provenance.
From this directory the following checks need only Python, Lean and
the stored data. Each theorem is checked again from the recorded
words. Replaying an observation trusts the saved extraction.

```sh
work=$(mktemp -d)
python3 -B bind.py
python3 -B bind.py --sensitivity
python3 -B sample.py "$work" --replay
```

For a fresh run supply `O2` and `ASTRA` as paths to repositories
containing the public commits in [peers.sh](peers.sh), `LASER` and
`LASER_LEAN_CHECK` as paths to the frozen executables. Git archives
leave both trees alone. Local Cargo dependencies must be present.
The Astra archive uses its own sources in a reduced workspace. O2's
second arm renames a local helper to keep both programs linkable.
The K split archive gets a distinct public name at object level.
The host translates O2 errors and Astra's pair of result and status.
The measurements include those adapters. The peer audits run on the
final benchmark images. One trailing blank line was trimmed from `calls/passes.lsrk`. A
clean, uncached build produced the identical submitted archive.

```sh
for mode in main matched
do
    run=$(mktemp -d)
    sh peers.sh "$run" init "$O2" "$ASTRA"
    cp "$LASER" "$run/kit/laser"
    cp "$LASER_LEAN_CHECK" "$run/kit/laser-lean-check"
    sh peers.sh "$run" build
    sh link.sh "$run" "$mode"
    python3 -B sample.py "$run" --measure
    python3 -B measure.py "$run"
    python3 -B bind.py "$run"
done
```

[Main evidence](results/build.json) and [sensitivity](sensitivity/build.json)
are separate series. The latter adds two [Rust controls](matched.rs)
after review. Both use the K algorithms and thresholds. One uses safe
indexing in the kernel. One uses unchecked scatter after the same
validation. Both use the same foreign boundary. Rust and K differ
in source organization, iterators, integer widths and generated code.
The [statistics](sample.py) compute each ratio **before** taking
the median over processes. The interval uses the 250th and 9,750th
ordered resampled medians. `ns` is the marginal median in ns per
call. Peaks in the CSV repeat one process observation per group.
[Separate measurements](measure.py) isolate one batch arm per
process, five runs each. Static calls and stack operations come from
`otool`. They do not establish dynamic reachability or maximum stack.

The [K](k-notes.md), [Rust](rust-notes.md) and [assembly](asm-notes.md)
notes are contemporaneous private logs. Unpublished scratch paths and
scripts in them are local to the authors. Use the commands above for
the combined run. [check.c](check.c) keeps the K author's correctness
suite, adds boundary and immutable-prefix cases and drops calibration.
Only the K entries use that test, including the read-only pages.
The Rust controls use writable storage. To see both K refusals, run
the following with fresh output directories. The two builds should
fail. The intervening query succeeds and reports pending obligations.

```sh
run=$(mktemp -d)
cp first-attempt.txt "$run/tally.lsrk"
"$LASER" build "$run/tally.lsrk" --release --lean --emit-abi "$run/out" --static-lib "$run/first.a"
"$LASER" query entry tally.lsrk tally.lsrm --json
"$LASER" build tally.lsrk --release --lean --prove-asm --machine-entry tally.lsrm --emit-abi "$run/rejected" --static-lib "$run/refused.a"
```

## Proof boundary

[bind.py](bind.py) quotes little-endian words using `nm`, `otool` and
the final text mapping. It checks symbol addresses, ranges, image and
capture digests and asks Lean for axiom dependencies. The K cut currently
uses the observed `_laser_update+0x15c` for setup and `+0x16c` for the
body. A new layout can require a new capture rule. No claim of reachability
from the K entry follows. The decoder, event model, cut choices, object
extraction, aligned valid live exclusive storage and execution environment
are trusted. The memory model has 32-bit cells at word addresses expressed
as byte offsets. It cannot detect unaligned partial overlap.

* [Calls](Calls.lean) observes private calls and normal returns.
  [Lap](Lap.lean) logs reads and writes in reverse order and models
  functional updates. Unhandled instructions and unprovided effects fail.
* [Frame](Frame.lean) gives the repeated update, exact count and register
  preservation. [Scan](Scan.lean) establishes the first failure or a
  valid prefix. Reuse requires equal key contents, the same base, count
  and suffix bound, and a representable suffix pointer even when empty.
* [Tail](Tail.lean) checks the setup and remainder loop up to the exit
  before the result store. The transfer theorem quantifies over a
  later memory with equal keys. No K path actually calls O2.
* The scalar O2 caller, validator and updater have linked proofs at
  explicit cuts. The four-key validator has a separate O2 audit.
  Its words are recorded, with no Lean interpretation here. The caller
  observations use the private O2 answer. The host conversion, K vector
  loops, K validator and ABI result delivery remain outside these proofs.
  Mutations run in Lean only.
