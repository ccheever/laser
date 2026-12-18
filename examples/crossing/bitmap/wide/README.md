# Widening pair sums in two K programs

This is the follow-up to the [frozen competition](../README.md).
The competition keeps its original compiler and submissions.
The implementation here needs [the new instructions](../../../../llp/0049.013.000-widening-pairs.rfc.md).
Neither the author nor the algorithm is independent of the previous trial.

[The checked scan](tile.lsrk) combines two byte counts before
widening adjacent pairs. Look at `pair`, `total` and the cap in
`scan` together. Each 64-byte step contributes at most 32 to
each halfword, so the limit is 2047 steps or 16376 words. The
two partials must be reduced separately. The odd 32-byte row
uses a different operation that can return 256.

[Ordered bins](samples.lsrk) make output positions observable
and exercise all three widths. The [C oracle](positions.c)
covers every value of two adjacent bytes at each position, with
two seed patterns and a separate in-place case. Run the
[compiler tests](../../../../crates/laser-cli/tests/outcomes/widen.rs)
for native and portable execution and the refusal cases.

## Reproduce

Use an Arm64 Mac with dot product support, LLVM 22, Rust,
Python 3 and the repository's pinned Lean. From the checkout
root, using the same libyuv revision as [before](../README.md),
run the following in a fresh output directory.

```sh
work=$(mktemp -d)
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH"
export CARGO_TARGET_DIR="$work/build"
cargo build --release --offline -p laser-cli
(cd lean/LaserCheck && lake build)
export LASER="$work/build/release/laser"
export LASER_LEAN_CHECK="$PWD/lean/LaserCheck/.lake/build/bin/laser-lean-check"
cargo test --offline -p laser-cli --test outcomes selected_imports::widen
git clone https://chromium.googlesource.com/libyuv/libyuv.git "$work/libyuv"
git -C "$work/libyuv" checkout --detach bf53e344621b84b0f1fa9245a59e1ab4b641bf3a
cd examples/crossing/bitmap/wide
python3 -Bu trial.py "$work/study"
python3 -Bu prove.py "$work/study"
python3 -Bu comparison.py "$work/study" "$work/libyuv"
python3 -Bu paired_bitmap.py "$work/study/samples.csv"
```

To read the saved [measurements](samples.csv) use
`python3 -B paired_bitmap.py`. Ratios below one favor the
numerator. [The link log](links.txt) lists the six K scans
in table order, then natural, tuned and matched Rust and both
direct assembly controls. Addresses are reported in that
column order even when placement is reversed.

| Scan | Update per accumulator | Maximum steps |
|---|---|---:|
| gold | original two byte additions | 15 |
| wide | two dependent UADALP | 2047 |
| split | two UADDLP with separate halfword additions | 2047 |
| short | same as wide | 15 |
| early | add bytes first, then one UADALP | 2047 |
| byte | add bytes first, then one byte addition | 15 |

`matched` implements `wide`. `tuned` uses four rows and its
own reduction. `repeat` calls the identical `wide` function
a second time. The `p` prefix denotes portable K. Direct
libyuv routines omit shape checks and are excluded above
32 KiB. Their checked wrappers chunk longer inputs. Every
arm uses the same word slices, including eight-byte offsets.
Timings are warm repeated calls. Code placement is a potential
confound even when the same executable measures both arms.

## Evidence

[The proof script](prove.py) adapts the invariant and
capacity of the original list induction and checks the
unchanged theorem against the actual generated caller for
each of `early`, `wide` and `split`. It imports the original
byte bound. [Bounds](Bounds.lean) generalizes the field merge
and batch bound. [Checked](Checked.lean) checks the decoded
output positions using direct shifts and moduli and challenges
the word decoder independently of the parser. [Early](Early.lean)
and [Schedule](Schedule.lean) handle different dependency chains.
The evidence covers the modeled dispatch on input lists with
the original length and fuel premises.

The [two intentional errors](negative.c) are fixtures generated
in the output directory. Both pass block equivalence, fail the
application proof and give zero on all-opposite arrays with
both [modeled dispatches](Wrong.lean) and both compiled forms.
Only the typed caller is proved. Translating the source,
lowering the caller, implementing the ABI, maintaining valid
borrows and modeling the target faithfully remain assumptions.

## Placement and schedule control

`python3 -Bu aligned.py "$work/study"` builds the follow-up
in the same study directory after `trial.py`. It generates a
second Rust function from [the first](matched.rs), changing
only the accumulator updates and symbol name. It checks
the words before and after linking. For each function,
the loop head is the target of the shortest backward
conditional branch enclosing a byte UADALP. The script
pads before each entry so that all five heads have the
same address modulo 64, then checks the linked addresses
and repeats the 3490 correctness cases per link. It uses
four placements in both orders and 24 processes per link.
The `repeat` control now duplicates `early`.

The reported ratios first summarize a link order with the
same resampling procedure as the first study, then give the
four individual placement medians. Matching the loop head
leaves differences in entry alignment, layout inside the
body and calling overhead. It cannot separate those costs.

`python3 -B aligned.py` analyzes the [saved follow-up](aligned.csv).
[Addresses](aligned.txt) are listed in link order. In the first
order they refer to early K, serial K, early Rust, serial Rust
and tuned Rust. Reverse those columns in the last order.

## Register pressure and reduction depth

These [follow-ups](../../../../llp/0049.016.006-vector-bank.rfc.md#assessment)
use the same setup, with no libyuv dependency. Keep Lean on PATH
for the concrete counterexample. Use fresh directories, one timer
at a time. To replay the original measurements without compiling,
pass `front`, `dual` or `four` as the directory to the corresponding
`report` command.

```sh
python3 -B front.py prepare "$work/front"
python3 -B front.py measure "$work/front"
python3 -B front.py report "$work/front"
python3 -B front.py --dual prepare "$work/dual"
python3 -B front.py --dual measure "$work/dual"
python3 -B front.py --dual report "$work/dual"
python3 -B front.py --four prepare "$work/four"
python3 -B front.py --four measure "$work/four"
python3 -B front.py --four report "$work/four"
```

* [Front](front.lsrk.in) reads both 64-byte spans before computing.
  Preparation compares the entire entry with Wide outside the 16
  requested instructions. It also evaluates a wrong program in Lean.
  Reusing two input registers too early loses a single set bit.
* [Dual](dual.in) runs the original `pair` twice with a dependency
  between calls. [Four](four.in) instead binds `more_pair` and
  `more_total` with `v0=v16,v1=v17`, then sums both results after
  each batch. Both stop at 1,023 steps. The shared bound permits a
  direct comparison. [Matching Rust](chains.rs.in) uses the same
  byte groupings and reduction interval. [Tuned Rust](../rust.rs)
  keeps its independently chosen grouping.
* `dual` and `four` time the exported checked scan directly. The
  `wrapper` arm calls `pixels.different` for Dual. The harness
  checks the linked branch target. For both direct entries, the
  compiler demands a leaf and checks its linked bytes on the first
  image. The experiment separately checks both instruction sequences
  inside the 41-word loop and compares object and linked words for
  every placement. The compiler's multi-packet demand refuses this
  nested loop. These inspections do not certify its trip count.

Each report gives time ratios, paired 95% bootstrap intervals and
four placement medians. `repeat` duplicates the first function.
Use comparisons within a run. Each directory holds raw timings,
span and image digests, placement records, a representative listing
and [Front](front/results.txt), [Dual](dual/results.txt) or
[Four](four/results.txt) results. The block proofs cover the selected
operations. The tests exercise the whole function. These variants
have no new whole-application theorem.

## Choosing a call and demanding its inner loop

The two decisions are independent. For the grouped result ABI,
mark both endpoints with `value:` followed by a qualified K
source name. A prefix such as `fast_` never appears in the request.
Require a policy on the **generated public caller**. Try these
commands from this directory after setting the tool variables above.

```sh
work=$(mktemp -d)
cp pixels.lsrk "$work/"
sed '/^pub fn scan(/,$d' tile.lsrk > "$work/tile.lsrk"
cat dual.in >> "$work/tile.lsrk"
(
  cd "$work"
  "$LASER" build pixels.lsrk --release --json --prove-asm \
    --asm-only tile.pair,tile.odd,tile.total --codegen-group tile,pixels \
    --value-result pixels.different,tile.scan --value-calls \
    --inline-edge value:pixels.different=value:tile.scan \
    --require-loop-words pixels.value_different=tile.pair+tile.pair@inner:41 \
    --emit-abi result --static-lib result/lib.a
)
```

This requests every routed assignment from `different` to `scan`.
For multiple pairs, repeat both markers in each comma-separated
pair. Ordinary and routed requests cannot be mixed. Every public
caller, including an intermediate, must have an explicit policy.
`value_assignments` counts marked calls before optimization.
Only `--require-linked-entries IMAGE` checks the finished program.
Repeat the build against that image in a fresh output directory.

`@inner:N` bounds the immediate loop containing one to 32 listed
operations, including the conditional backward branch. Match the
words in order with exact multiplicity in the entire symbol.
After the last packet the first conditional branch back to or
before the first packet fixes the loop. Earlier transfers within
it may only exit after all operations. No jump may enter the
interior. The checker can refuse an earlier backward exit even
when another latch would fit. `inner.instructions` and
`inner.byte_offsets` describe this interval. Top-level loop
fields still describe the entire enclosing component. See
[the limits](../../../../llp/0049.016.008-inner-iteration.rfc.md#revision).

### Reproduce the boundary comparison

Use the same libyuv checkout and tools as the original comparison.
The [runner](boundary.py) adds the [split client](client.in),
which computes the first 32 bytes and runs the same scan again
on the rest. Both clients retain the separately callable worker.
The [Rust client](client.rs.in) also keeps the status, zero on
failure, preconditions and split. Separate objects, joint bitcode
optimization and a same-crate inlined split are distinct controls.
The latter is called `merged`. `assembly` runs guarded libyuv
DotProd in chunks no larger than 32 KiB. The host supplies two
valid shared slices and owns all allocation.

```sh
python3 -Bu boundary.py prepare "$work/clients" "$work/libyuv"
python3 -Bu boundary.py measure "$work/clients"
python3 -B boundary.py report "$work/clients"
python3 -Bu boundary.py --windows prepare "$work/rest" "$work/libyuv"
python3 -Bu boundary.py --windows measure "$work/rest"
python3 -B boundary.py --windows report "$work/rest"
```

Pass an existing absolute path for the libyuv checkout if it is
outside `$work`. Each prepare command needs a new output directory.
Measure separately with the machine idle. Run `python3 -B boundary.py
report boundary` and `python3 -B boundary.py --windows report windows`
to reproduce the archived reports using only Python. The second study
adds [checked tail slices](windows.in) to the same executable as the
originals. Keep all comparisons within a run.

The [primary report](boundary/results.csv) gives per-arm pooled
median ns, a short indirect call for orientation, the median of
placement medians of paired differences, then the paired ratio
and its resampling interval. The ratio need not equal the quotient
of pooled medians. The last four columns show layout sensitivity.
The executable checks each result before timing. Timed batches
also check status, total and unchanged inputs. The experiment
checks linked words, entry lengths and direct call targets. It
cannot prove which dynamic path a particular caller used.
See the [study](../../../../llp/0049.016-frozen-audio.research.md#what-survives-a-second-call-boundary)
for assessment.

### Reproduce the shared-length trial

Use `--shared` in place of `--windows` for all three steps above,
with a fresh directory. For instance, from this directory with
the same environment and Lean 4.36.0 on PATH, run

```sh
python3 -Bu boundary.py --shared prepare "$work/pairs" "$work/libyuv"
python3 -Bu pairing.py "$work/pairs"
python3 -Bu boundary.py --shared measure "$work/pairs"
python3 -B boundary.py --shared report "$work/pairs"
python3 -B boundary.py --shared report shared | cmp - shared/results.csv
```

`pairing.py` appends [one theorem](Pairing.lean.in) to each
unmodified generated file and requires three ill-bound models
to fail at the application of the theorem. It consumes only
model files from a fresh local build. With the same archive
recompiled in a different folder it can also check the archive
against `native/lib.a`. The [record](shared/proof.txt) identifies
both archives and the common worker text. The [spans](shared/spans.csv)
include linked addresses and SHA-256 for every image. See the
[split](shared/split.txt) and [control](shared/controls.txt) listings.

| Time series | Entry | Build |
| --- | --- | --- |
| window_split | windows_value_split | windows/native/lib.a |
| small | small_value_split | small/native/lib.a |
| peer and repeat | peer_value_split | peer/native/lib.a |
| both | both_value_split | both/native/lib.a |
| aligned | both_value_different | both/native/lib.a |
| windows | windows_value_different | windows/native/lib.a |
| merged and bounded | merged and bounded | plain_worker.o |
| matched and tuned | dual_rs and tuned | plain_worker.o |
| assembly | guarded_dot | driver.o with yuv.o |

Only `small` changes just the empty guard. `peer` also binds the
equal-length view in the client. `both` additionally changes
the worker. `aligned` denotes its ordinary unsplit wrapper.
No new pointer alignment requirement applies. `bounded` is
the same-crate Rust split with the stronger guard and shared
length. See [the assessment](../../../../llp/0049.016.009-paired-views.rfc.md#assessment).
