# When verification pays · JSON reader pilot

[Study and decisions](../../llp/0068.037.000-when-verification-pays.research.md)
· [Scanner](../../llp/0068.037.000.000-first-match.rfc.md)
· [Reader](../../llp/0068.037.000.001-checked-reader.rfc.md)
· [Edits](../../llp/0068.037.000.002-cost-of-edits.rfc.md)

All proposed readers are temporary copies of [the original](../json/std).
The scripts have no role in the default build. The maintained source at
`a6b936d305` was the starting point for the pilot. Check out the commit
containing this package to reproduce it. The timing driver also needs
`1afd6f87a0` in Git history for the frozen reader.

Use the repository root on an Apple silicon Mac with Python 3, Xcode
command-line tools, the [Laser proof tools](../../r/README.md), the
Kani distribution of CBMC, Lean with its bundled solver, and Rust with
edition 2024. The proof and runtime manifests record versions. Keep
Python assertions enabled. Use a disposable checkout if refreshing
evidence. Some scripts rewrite their local receipts.

```sh
work=$(mktemp -d)
unset LASER_BLOCKS LASER_PROOFS LASER_TURNS
(cd r/blocks && lake build)
python3 -B one/pay/tasks/artifacts.py
python3 -B one/pay/edits.py --verify one/pay/edit-results.jsonl
python3 -B one/pay/proof.py
python3 -B one/pay/mutations.py
python3 -B one/pay/caller.py > "$work/caller.json"
python3 -B one/pay/reader.py > "$work/readers.json"
python3 -B one/pay/edits.py > "$work/edits.jsonl"
python3 -B one/pay/prover.py > "$work/prover.json"
```

- [Proof receipt](proof.native.json) includes generated-question hashes
  and the scalar native corpus. [Mutations](mutation_results/results.json)
  records separate scanner proofs and public witnesses. Some programs
  intentionally stop. They run in disposable children. The first
  provisional harness invocation had a command-line error. Those results
  were discarded. A native failure without a classified diagnostic
  supplies no evidence of a checked trap.
- [Caller controls](caller-results.json) test the shared mistake with
  and without the independent copy requirement. [Development extracts](development.json)
  preserve diagnostics and selected resource measurements from the
  assertion prototype (`caller0`), preconditions before/after adding the
  loop bound (`caller1`), and both assisted maintenance deliveries.
- [Reader results](reader-results.json) cover the incumbent, scalar, two
  widths, fallback and forced retries. The instrumented C copy counts
  exits and uses sanitizers. Linked instruction checks use the ordinary
  library. The [Python oracle](../json/check.py) gets explicit ctypes
  signatures in a temporary copy. Separate timed artifacts have their
  own hashes, preflight and linked-path inspection.
- [Edit history](edit-results.jsonl) records build and proof separately.
  Only elapsed time, reuse count and the trial directory are removed
  from verdict comparisons. A SHA-256 of generated C substitutes a
  stable compiler directory. `asked` observes a request to the block
  judge and `checked` its path to fresh checking. Both share the digest
  of the block question. Ordinary function reuse comes from the CLI
  count. A shared code-generation path could be wrong on both runs.
  [Prover identity](prover-results.json) separately exercises a changed
  executable path for CBMC and records tool versions and hashes.

## Replay the two deliveries

The [frozen tasks](tasks/README.md) and [patches](changes.json) recreate
each accepted source tree. The additional range and slash tests were
written after the briefs were opened. They have no role in the frozen
score. The maintainer used whole builds for these tests.

```sh
for i in 1 2
do
    python3 -B one/pay/edits.py --materialize "step$i" "$work/edit$i"
    LASER_CACHE="$work/cache$i" python3 -B r/laser.py build "$work/edit$i/json.lsr" \
        --whole -o "$work/edit$i.dylib" -o "$work/edit$i.h" -o "$work/edit$i.c"
done
python3 -B one/pay/tasks/replay.py "$work/edit1.dylib" "$work/edit2.dylib"
python3 -B one/pay/tasks/range.py "$work/edit1.dylib"
python3 -B one/pay/tasks/slash.py "$work/edit2.dylib"
```

## Timed runs

Read the [frozen plan](perf/PLAN.md) first. Only supply `--validated`
after the scalar proof, actual consumer, block selection and reader
checks above have succeeded. Run these in sequence on an otherwise
quiet machine. Keep compilation outside the timing loop.

```sh
python3 -B one/pay/bench.py prepare "$work/timed"
python3 -B one/pay/bench.py baseline "$work/timed"
python3 -B one/pay/bench.py run "$work/timed" --validated
python3 -B one/pay/bench.py memory "$work/timed"
python3 -B one/pay/bench.py summarize "$work/timed"
python3 -B one/pay/edit_runtime.py --contention 'Describe other work here'
```

The last command measures the unchanged parse-and-cleanup interface
on the initial checked reader and each edit. The last edit deliberately
changes scanner answers. A comparison of those different answers would
not measure equivalent work. No price, independent-author effect or
whole-library guarantee follows from these scripts.
