# Reading the result of a partial edit

[LLP 0049.017.008](../../../llp/0049.017.008-resume-edits.rfc.md)
asks whether a client can use **both** the returned count and
the updated destination after extracting a helper.

Take source `[7,8,0,9]`, destination `[41,42,43,44,45]` and cut 1.
The first call commits 7. The second commits 8 and stops before
the zero. Two words remain pending. The public `split` returns
two committed words and `last` sees 8, leaving `[7,8,43,44,45]`.
For wrapping double the same code in the clients sees 16 and
`[14,16,43,44,45]`. A source word `0x80000000` can commit a zero.
Testing the transformed word for termination would be wrong.

## Replay on Apple silicon

Start in the repository root with Xcode command line tools, Rust,
Python 3 and elan with the pinned Lean toolchain.

```sh
root=$(pwd)
work=$(mktemp -d)
cargo build --offline -p laser-cli
(cd lean/LaserCheck && lake build && lake build LaserCheck.EditClient)
export LASER="${CARGO_TARGET_DIR:-$root/target}/debug/laser"
export LASER_LEAN_CHECK="$root/lean/LaserCheck/.lake/build/bin/laser-lean-check"
export LASER_CACHE_DIR="$work/cache"
cd examples/crossing/resume
"$LASER" query region part.lsrk one.lsrm --value-input --caller checked --clients split,last
python3 -B check.py "$work/results"
```

Use absolute executable paths and a fresh results directory.
The script saves Rust expectations, linked trial reports, image
bytes, the generated question and Lean logs in each subdirectory.
The checked caller supplies the guarded service. The later client
uses the earlier one, so `--clients last,split` must fail.

| Program | Source | Source, destination, count, temporary | Words |
|---|---|---|---:|
| [one](one.lsrm) | [copy](part.lsrk) | x0, x1, w2, w3 | 8 |
| [rebound](rebound.lsrm) | copy | x8, x10, w4, w7 | 8 |
| [two](two.lsrm) | [wrapping double](doubled.lsrk) | x8, x10, w4, w7 | 9 |

Only [the configurations](cfg/) differ between proof runs.
They supply registers, program counters, the expected operations,
the portable expression and a low-word identity. The proof checks
the actual quotation and decoded words against these choices.
It could fail on a new schedule. There is no arbitrary loop solver.

## What the checks mean

- [Prefix](Prefix.lean) proves sequencing without assuming disjointness.
  Disjointness is required to relate the committed results and first
  stop to the original source. The frame covers the whole remaining heap.
- [Worker](Worker.lean) and [Arm](Arm.lean) prove the portable counted
  loop and the decoded image return this traversal result. The register
  proof starts with only the low count defined.
- [Clients](Clients.lean) proves that splitting at any legal position
  preserves the result. An invalid cut or short destination leaves the
  heap unchanged. [Main](Main.lean) supplies the actual service and
  proves the public count and observation through the generated commands.
  [Controls](Controls.lean) forces completed wrong answers as well as
  refusals. The full-heap theorem describes contents. It cannot establish access order.
- [Rust](oracle.rs) constructs independent expectations from a known stop
  position in a single pass. Per program there are 83 guarded calls and
  668 cases each for `split` and `last`. The latter two include cuts two
  past the end and `u32::MAX`. Expected destination words include slack.
  The three programs repeat the same input families.

The driver compares the linked private leaf digest with the listed bytes,
and the worker and guarded question digests with their generated inputs.
Lean also checks those bytes against the words in the extended question.
The extra client definitions are a source quotation. The CLI does not
attest the nested callers with a digest of that extended question.
The type and loan checkers, quotation, C lowering, calling convention,
address representation and instruction model remain trusted. The
mathematical heap assumes initialized storage throughout. Native execution
is sampled. This test-only path conveys no production selection or timing
claim.
