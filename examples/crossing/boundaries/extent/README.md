# From field extent to consumer decisions

A Rust `RegSet` already owns `[u64; 4]`. A reader may borrow
the field directly. The fixed entry needs neither a length
argument nor a status result. The original arbitrary slice
entry remains available. [Design and assessment](../../../../llp/0049.012.005-fixed-view.rfc.md).

## Try one function

Use the [Darwin Arm64 setup](../README.md#run) and absolute
paths for `LASER` and `LASER_LEAN_CHECK`. Run here.

```sh
work=$(mktemp -d)
"$LASER" build ../reference/empty/read.lsrk --release --json \
  --prove-asm --asm-only words.joined --codegen-group read,words \
  --value-result read.cleared,words.empty --value-calls \
  --require-object-leaf read.fixed_4_cleared \
  --model-reference ../batch/read.lsrk \
  --require-model-reference-id 2c07f4e94a53e71aab6e123c65c35cdf5a24860e30a281bccac6c09cf6722023 \
  --emit-caller read.cleared,ref.read.cleared \
  --require-model-eq read.cleared=ref.read.cleared \
  --fixed-view read.cleared=4 \
  --emit-abi "$work/out" --static-lib "$work/out/lib.a"
cat "$work/out/caller.lean" ../reference/empty/Emitter.lean Consume.lean > "$work/Use.lean"
(cd ../../../../lean/LaserCheck && lean -DwarningAsError=true "$work/Use.lean")
```

Only the last command checks the independent correctness and
consumer proofs. The compiler replays its own generated terms.
A reference and equality are optional for the fixed entry itself.
Use `--fixed-view a.f=2,a.f=4,b.g=3` for several requests.
Each must name an emitted live caller with a value result and one
shared `Slice[u64]` input returning `u64`. Widths are canonical
decimal integers from 1 to 16. Each request adds a distinct
symbol. Existing global export restrictions still apply.

Use `read::fixed_4_cleared(&self.0)` from a Rust method borrowing
the actual array. The generated wrapper requires `&[u64; 4]`.
C callers pass the address of a real four-element array. They
must keep the entire array initialized, aligned, immutable and
alive during the call. A shorter array cannot be cast to satisfy
that precondition. Keep `read::value_cleared(slice)` or the
ordinary entry for an unknown length.

## Inspect the guarantees

* `caller_model.fixed_views` records the root, exact length,
  total result and checked theorems. `Fixed.M_read.F_cleared.N4.total`
  proves that every length-four input succeeds with the same
  result for every per-loop bound, including zero.
  `.consume` transports that result through any pure function.
* `native.fixed_views` records the width, symbol, C signature,
  header and Rust binding digests, and the assumption on the
  host. A nonzero native status traps in the adapter. This
  experiment checks that specialization eliminates that path
  on this target. The ordinary and value-result entries keep
  their original behavior.
* [Consume.lean](Consume.lean) models a shared read from a fixed
  interval of immutable words. It proves order and extent, then
  relates the result to the Rust predicate and the spill,
  reload, entry and throw decisions. The Rust expressions were
  transcribed by hand. There is no proof of the Rust compiler,
  K lowering, raw pointer lifetime or linked execution.

## Reproduce both measurements

Set `IBEX3` to the [pinned offline tree](../batch/README.md#reproduce-the-study).
Use a fresh directory. The second program uses the first program's
bytecode, Rust libraries and archives.

```sh
unset CARGO_TARGET_DIR
python3 -Bu extent.py "$work/study"
python3 -Bu vectors.py "$work/study"
```

[The scalar trial](extent.py) compares the previous checked
temporary, a [matched Rust helper](matched.rs) and the new entry
at four emitter sites. The [scan](scans.rs) also varies copying
and borrowing independently. It checks element order and compares
the addresses of the actual field and the transparent row.
The negative proof controls permute two fields or negate any one
of the four consuming decisions.

[The vector trial](vectors.py) appends [tally](tally.lsrk) to both
K projects and checks [the whole loop](Tally.lean) against a count of
empty rows. Its reference is therefore different. [The driver](vectors.rs)
preserves the original live vectors and uses the previous study's
checked transparent projection. The top-level slice call can fail
on an incomplete row. The fixed success proof applies inside the
loop. Whole-emitter timings apply only to the first trial.

Recompute summaries with `python3 -B extent.py` and
`python3 -B vectors.py` from [scalar times](samples.csv),
[vector times](vectors.csv), [scalar memory](memory.txt)
and [vector memory](vectors-memory.txt).

The second command also builds two independent repetitions.
The first adds [portable K and flat Rust](controls.csv) with
the same slice ABI. The next adds [two Rust NEON schedules](tuned.csv).
See [flat Rust](flat.rs), [NEON Rust](neon.rs), [eight-arm memory](controls-memory.txt)
and [ten-arm memory](tuned-memory.txt). The reference ID with
`tally` appended in both projects was
`50b85f3ea7be57a1d49d9857640cffc0d91942ee43c027793f6f6639e8e0df3c`.

## Regrouping probe

After the vector replay, copy `read.lsrk`, `words.lsrk` and
`old/` from `$work/study/vectors` to a fresh directory. Keep
the old project unchanged. In the live `words.lsrk` change
only the assembly line to

```text
  unsafe asm arm64 block inline inputs x0 output x0 "ldp q0, q1, [x0]" "orr v2.16b, v0.16b, v1.16b" "umov x1, v2.d[1]" "umov x0, v2.d[0]" "orr x0, x0, x1"
```

From the fresh directory run

```sh
"$LASER" build read.lsrk --release --json --symbol-prefix simd_ \
  --prove-asm --asm-only words.joined --codegen-group read,words \
  --value-result read.tally,read.cleared,words.empty --value-calls \
  --require-loop-words read.value_tally=words.joined --fixed-view read.cleared=4 \
  --model-reference old/read.lsrk \
  --emit-caller read.cleared,ref.read.cleared,read.tally,ref.read.tally \
  --require-model-eq read.cleared=ref.read.cleared,read.tally=ref.read.tally \
  --emit-abi simd --static-lib simd/lib.a
```

The study compiler refused the machine proof. Then change
`(a|b)|(c|d)` to `(a|c)|(b|d)` only in the live portable expression
and repeat. This got to caller comparison and exhausted the replay
budget. A future compiler may succeed at either step.
