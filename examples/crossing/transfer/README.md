# Change a verified loop

Use [the original proofs](../values_proof/README.md) and the
[block transfer rule](../../../lean/LaserCheck/LaserCheck/BlockTransfer.lean).
The K source, caller and machine semantics stay fixed.
[What this establishes](../../../llp/0049.003-block-transfer.rfc.md#decision)
is limited to these models.

## Try a different schedule

Run from the repository root on Darwin Arm64 with the pinned Lean
toolchain, Clang and Rust 1.99.1.

```sh
cargo test --offline -p laser-cli --test outcomes linked_values::transfer:: \
  -- --ignored --nocapture --test-threads=1
```

To try a variation of the [inline listing](inline.lsrm), edit the
three arithmetic instructions or the placements. The original
[private helper](../splits/clipped.lsrm) uses x9 and x12. The new
listing uses x10 and x8. Its only proof hint in [changed](tests.rs)
is one list of old and new register numbers.

```lean
def pins : Block.Pins := [(9,10),(12,8)]
```

Other registers default to the same number. Change this line for
a different assignment or use `[]` for the original assignment.
The expected direct word count in the test is a separate check.
The hint describes values at boundaries. It does not request a
particular instruction or prove residency between boundaries.
The listing makes the physical choices.

The test asks the compiler for both combined questions. It checks
the model text for equality and places the second pair of definitions
in `Replacement`. It replays the existing proofs and then checks the
same declarations for each change, here with the single clip.

```lean
theorem change : Evidence Direct.trial Replacement.Direct.trial (bindings Direct.trial pins)
    (propose (image Direct.trial) (image Replacement.Direct.trial) Direct.trial.output) := by
  check_blocks Direct.trial Replacement.Direct.trial pins
theorem inner : Replacement.Direct.EqualLengths := Block.transfer verified change
theorem caller : Replacement.Direct.ConnectedTo (Split.spec true false) := Block.connected outer change
```

The standalone inner statement assumes equal lengths. The caller
statement also covers calls with a shorter left side. It uses the
old caller theorem directly.

## What can fail

The tactic tries matching the initial instructions and each pair
of branch successors in listing order. It follows calls within one
segment and infers registers to forget from the original straight-line
code. At an outer return the output and heap must agree. If all old
accesses were allowed then the new accesses must also be allowed.
A boundary has an outside return link and arbitrary flags, saved link
and forgotten registers. Lean checks both continuations with those
assumptions. It checks every numeric instruction in each proposed
segment using the original step function.

A new branch, a longer segment, live flags across a boundary or
arithmetic beyond the simplifier can defeat this tactic. A failure
does not prove the program wrong. [Refusals](Refusals.lean) proves
specific changes impossible or specific hints invalid. None of its
deliberately bad images goes to hardware.

Only after the positive proofs and axiom checks does the test run
the replacement against the Rust cases. It checks both Lean projections,
Pilot, the direct site and the two question digests. This remains
a test executable. The compiler neither loads the proofs nor treats
the replacement as selectable.

## Move a guard

[Ordinary local placement](../local/README.md#several-views) also
tests moving a branch ahead of a read. The replacement may take
one additional step relative to its proposed distance when this
matches the old distance exactly. The proof must still relate both
successors under arbitrary incoming registers, flags and access
permissions. The shifted fallthrough is a proposed boundary.
An incorrect proposal can cause proof failure. [Guard](../local/Guard.lean)
checks an extra property for the three full placements by denying
all accesses on empty entry and on exhausted exits.
