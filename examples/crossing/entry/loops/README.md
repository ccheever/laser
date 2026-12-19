# Select a counted Arm64 loop

[LLP 0049.017.012](../../../../llp/0049.017.012-composition-through-a-loop.research.md)
covers this experiment. Use the [entry prerequisites](../README.md)
on Apple silicon. From the repository root, with a fresh output directory, run

```sh
cargo build --offline -p laser-cli -p laser-pilot -p laser-ir
q=examples/crossing/entry/loops
target/debug/laser build "$q/integrate.lsrk" --release --prove-asm \
    --machine-entry "$q/rotated.lsrm" --emit-abi /tmp/positions \
    --static-lib /tmp/positions/lib.a --json
```

[Portable K](integrate.lsrk) reconstructs positions from second
differences. Compare the [direct writer](integrate.lsrm) with
[extracted helpers](extracted.lsrm) and the [rotated loop](rotated.lsrm).
The second schedule jumps to a bottom test before touching memory.
[Score](score.lsrk) reads the edited buffer with the writer's result
as its starting value. [Reload](reload.lsrk) observes an earlier edit
at the same index.

## Map the state at one label

Write `iterate visit index w3 remaining w1 carry speed=w4,pos=w5`
after `clobber`. Omit `carry` if there are no live words. The label
must follow at least one instruction. Use distinct W registers in
w0 through w15. Keep the view base and output pointer in their
original X registers through every visit. The writer may reuse x0
for status at exit. Clobbers still apply.

* Use one `Slice[u32]` or `edit` view and optional input words.
  Before `for i in 0..<cells.len` use straight-line scalar bindings.
  After it return one scalar expression. No extra invariants,
  early exits or calls in the portable body.
* At the label expose every named scalar needed on the next trip
  or at exit, including unchanged inputs. To use the original
  length later, bind `let n=cells.len` before the range and carry
  `n`. The remaining count is private to the machine schedule.
* Start with zero index and full remaining length. Test that count
  with `cbz` or `cbnz`. Every nonempty path advances the index by one,
  consumes one count and reaches the label. The empty path stores
  the result exactly once and returns full zero status.
* Use `ldr wD,[xBase,wIndex,uxtw #2]` and the corresponding `str`
  only at the current index. Only the separate output uses an
  immediate store. Match source decisions and all reads and writes
  in order. Inline helpers may take `out` data and `stores` bases.
* The 256 word and 256 statement limits still apply. Each of the
  machine and source walks has its own 1,024 step limit. Shared
  tails count for each path. Lean separately limits replay.
  `iterate` is a build declaration. The larger inspection language
  does not authorize it.

## Implement a decision without a data-dependent branch

Keep [score.lsrk](score.lsrk) unchanged. The [branch](score.lsrm)
skips the addition on zero. [Choose](choose.lsrm) replaces that
addition with an addition of zero. [Weight](weight.lsrm) computes
the contribution in another register before the comparison. Its
`align 64` keeps the 52-byte procedure within one aligned 64-byte
region. The linked demand checks the actual address.

```text
	inline fn weight(item:w,i:w,out term:w):
		clobber nzcv
		eor term,item,i
		cmp item,#0
		csel term,wzr,term,eq
```

Use an `out` register that can hold the term while `item` is still
live. The entry declares `nzcv` as well. [Total](total.lsrm) selects
between the old and new sums. In [hold](hold.lsrm) one condition
updates both the missing count and the last reading before a store.
For the same rule outside a loop see [match_key](match_key.lsrm).
The [assessment](../../../../llp/0049.017.012.000-ranked-entries.rfc.md#decision-results)
compares all three schedules.

## Repeat the development trial

Use Python 3 with `blake3` for the standalone experiment.
Set `LASER_ENTRY_COMPILER` to replay a frozen executable.
The driver prints its output directory first.

```sh
python3 "$q/trial.py"
LASER_REVERSE_LINK=1 python3 "$q/trial.py"
python3 "$q/ratios.py"
python3 "$q/ratios.py" --recorded "$q/decisions.csv" --arm weight
```

Each trial builds nine archives and requires their exact definitions
in the linked image. Reversing archive order changes their locations.
For both writers and all four readers the driver replays the
[closed two-call theorem](handoff.lean.in), checks miswirings and
word mutations, runs native cases and writes `measurements.csv`.
The two reports summarize the original branch experiment and the
later decision experiment. Runs 0 and 1 use the first client, runs
2 and 3 check all eight pairings and runs 4 and 5 also set Weight's
alignment to 64. Even runs link in declaration order, odd runs in
reverse. Lower ratios favor the named numerator.
For a fresh report give `ratios.py` the two raw measurement paths
with `--arm weight --save /tmp/new-pairs.csv`. The output must be a
new file. With no `--save`, raw runs create `paired.csv` in the
working directory.

The checked model assumes a valid aligned allocation, a live view,
exclusive mutation and separate output storage. It does not prove
the native caller, the loader, the K frontend or processor semantics.
Keep `runtime_binding_verified:false`. The native client includes a
deliberately wrong call that passes both individual byte demands.
