# One parser, different providers

[Trial](../../../llp/0049.017.014-machine-control-across-languages.research.md#common-frozen-challenges)
on Darwin Arm64. This is a disclosed development comparison. O4 and O5
predate the comparison. K was written after the survey with the compiler
frozen. No blind authoring, guarantee of equal proof coverage or credit
toward independent qualification.

## Before measurement

Use Ibex revision `59ad00ab323fce7464acc78cd5fcb7b1ae459902`,
the O5 VM driver, production ASCII and exactly two JSON scan calls.
The 13 inputs and their repetition counts come from O5's reproduction
of O4. Include every input. Report plain4096, array256, repeated,
latin1 and control as primary strata, plus all other results.
Check the first stop, ASCII flag, full parser value or error, cursor,
VM charges and collection counts. Only compare identical inputs.
Use read-only live storage through each call. High bytes belong to
the prefix. A control byte, quote or backslash stops it. Only bytes
strictly before the stop contribute to the flag. Domain below 2³¹ bytes.

Compare shipping with a same-binary repeat, portable K, an equivalent
scalar Rust foreign function, O4 mixed, O4's independent optimized Rust
and expert assembly, and O5 delegate. O5 uses Rust for the suffix after
a high byte. All adapters count. Demand the actual linked interval for
the K object and O4 mixed, and replay O5's existing word checker. Record
outgoing branch sites as installation evidence only. No claim about
caller reachability or refinement. Freeze before running the comparison.

Use O5's seed 51143 and 21 randomized groups per placement, separate
processes and the same case order within a group. Keep 10,000 paired
bootstrap draws, both link placements, raw measurements and peak
resident sizes. Smaller ratios favor the numerator. No win unless the
upper bound is below one in both, with a median difference exceeding
the larger of 2% and either duplicate interval endpoint's distance
from one. No cross-input summary win. Exploratory intervals have no
multiplicity correction. A missing control leaves a comparison open.

## Reproduce

[observed] Apple M5 Ultra, macOS 27.2.1, Rust 1.97.0 with native CPU,
Apple Clang 21.0.0, Python 3.9, Lean 4.36.0. The linked comparison uses
Darwin tools plus `llvm-objdump`. K compiler sources at `569eb0779`,
build binary BLAKE3
`8ec862b9be7eebb1be95a02ef280ef8e05caa3e8e65f3b45ca22e7c18f1ac533`.
The binary was built with a prior Git label before committing those
sources. [Compiler output](results/portable.json) omits the local path.

From this directory, `python3 -B cuts.py` needs only Lean and Python.
It checks the recorded caller windows, including the demands at each
of the two sites. It also checks the abstract prefix proof. To replay
the statistics, set `O4` and `O5` to local Git repositories containing
`c57fa88e` and `b54fcdd3` on the corresponding experiment branches.
These inputs and the external Ibex tree are separate from K. Use a
private temporary directory. The commands leave all three trees alone.

```sh
scratch=$(mktemp -d)
python3 -B compare.py "$scratch" --sources "$O4" "$O5"
python3 -B results.py "$scratch" --replay
python3 -B edits.py "$scratch/edits.csv"
```

For an actual rebuild set `IBEX` to the Ibex repository, `LASER` to the
frozen compiler and `LASER_LEAN_CHECK` to its built Lean checker.
Use the dependencies already cached for locked offline Cargo builds.

```sh
work=$(mktemp -d)
export LASER_CACHE_DIR="$work/cache"
python3 -B compare.py "$work" --init "$O4" "$O5" "$IBEX" "$LASER"
python3 -B compare.py "$work" --build
python3 -B cases.py "$work" --test
python3 -B link.py "$work"
python3 -B cuts.py "$work"
python3 -B results.py "$work" --measure
```

`--init` archives the sources and builds the control and K archive.
`--build` refuses existing images. Use a fresh directory for a changed
input. `--measure` validates answers and times the actual VM. Each timed
iteration allocates the input string and invokes the JSON builtin.
Formatting, a second parser for cursor reporting and the scanner
differential tests run outside the timer. Driver revisions, dependency
state, hardware and process placement can change the result. The Rust
test harness adds an unused import warning for the delegate.

## Evidence boundary

[observed] [Use](Use.lean) accepts a deterministic transition only
with a supplied outcome, an allowed observation and combined credit.
[Prefix](Prefix.lean) instantiates it on mathematical lists. The edge
cost is abstract and includes the full chunk. The model has no ABI.
[Return](Return.lean) is a separate, partial Arm64 dataflow decoder.
It seeds a fresh result for each call and forgets all old registers.
It recognizes a direct call and tracks copies or a successful status
and load through the first specified operand use. An unmodeled step
fails. [Cuts](cuts.py) extracts the intervals from hashed images or
replays the [recorded windows](results/cuts.json). It tests alternate
inputs to this relation in memory only. It never modifies a program.
Lean checks closed instances by kernel reduction. The audited theorem
dependencies permit only propext, Classical.choice and Quot.sound.
This is a test of the checker, not a proof of its Arm64 interpretation.

[observed] The two packed-return uses are the mask into register 21
and a test of bit 31. For delegate the demand is a comparison to x22
or x25. That comparator must be unchanged and independent of this
call's result in the reaching-definition model. We do not establish
what those operands mean. K and matched
assume the live distance from SP to x29 is 752 bytes (the prologue
sets x29 to SP + 80 then subtracts 672 from SP). We assume no wrap,
a valid frame, the supplied ABI, successful return and all foreign
function guarantees. We check no failure continuation, indirect
reachability, consumer past that first operand, or correspondence
between the price model and machine execution. The recorded build
report is trusted on replay. Regenerate it from binaries to test the
link. [Extra checks](link.py) compare the tuned Rust interval with the prior
control, allowing only three literal load offsets to move. They resolve
all three addresses and check the bytes fetched. The same script checks
the two instructions setting up the frame distance within the named
parser symbol. [Recorded evidence](results/link.json) covers both
placements. A changed prologue can invalidate the assumption. There
is no proof preserving it on every path to the calls.

[observed] Seven scanner probes each check an external arm, shipping,
O5 retry and O5 delegate against an independent bytewise definition.
[Counts](results/cases.json) report case invocations per arm
without summing repeated checks. The final two probes add inlined
and register-return scalar Rust. Inputs may recur within one probe.

[observed] [Edit samples](results/edits.csv) from before the second
review and the zero-register correction time a shared obligation
change and restoration against frozen caller words. Each pair writes
two local claims, starts a fresh Lean process with the checker module
prebuilt and waits for the expected rejection or success. Order of
languages is randomized, placements alternate. Repetition of these
two edits cannot estimate general editing latency. No authoring time,
recompilation of the VM or linking is included.

## Placement follow-up plan

[inferred] The initial repeat moved no shipping code. Recheck before
drawing any performance conclusion. Keep the initial sample separate.
Use the same 13 inputs, compiler, 12 substituted images and driver.
Introduce a second shipping parser location by ordering a separate
unused prefix at link time. Require differing parser addresses modulo
4096 within shipping, safe inlined scalar Rust and scalar Rust returning
a packed register. Retain a per-placement repeat of the exact shipping
binary. These two new Rust arms probe optimization freedom and ABI.
They differ in implementation as well, so they cannot isolate one
instruction's cost. No change to the production repository.

[inferred] The primary comparison is K against shipping on plain4096.
Target a detectable 20% time saving. Require the upper paired 95% bound below 0.80 in both layouts
and the repeat interval inside [0.90, 1.10] in both. Report failure of
the precision requirement as unresolved even when the point estimate
looks attractive. This is a conservative decision threshold with no
assurance of power. Everything else is exploratory. Use 42 groups per
placement and seed 78493. Recompute with `placement.py "$scratch" --replay`
or run `placement.py "$work" --build` then `--measure` after the first
experiment. Run Python with `-B` and normal assertions throughout.

[observed] Amendment before collecting follow-up timings. The original
plan specified distinct parser offsets modulo 64. Both shipping links
kept the entry on a 64-byte boundary, including after moving it directly
behind 92 bytes of ordered padding. Use distinct offsets within 4 KiB
instead. The shipping parser moved from `0x100121a80` to `0x100000900`.
The latter link also moves neighboring code. This samples sensitivity
to code location and leaves cache-line alignment unchanged. The first
shipping image is a copy with no build time. The second build time is
Cargo's rounded duration.

The separate packet oracle can be exercised with
`rustc --edition=2024 --test -O packet.rs -o "$scratch/packet"`
and `"$scratch/packet"`. It tests two counting orders and a late
failure with a premature write. It supplies no candidate solution
in K or O and confers no independent trial credit.

## Linked branch replay

[Observed scope](../../../llp/0049.017.014-machine-control-across-languages.research.md#through-the-next-branch).
Run `python3 -B routes.py` for the saved evidence or
`python3 -B routes.py "$work"` to extract from both delegated images
after `--build`. Named entry points and demanded destinations in
`SITES` come from inspection of this build. A new layout needs new
evidence. An image hash binds the capture to the build report. Replay
checks consistency only. Re-extract to check the actual binary.

The client theorem is parametric in all initial registers, the
returned length and all unconstrained registers after the call.
The bounded interpreter models a normal returning call. It assumes
a preserved register convention and observes the requested address
at `LDRSB` before reading a value. It checks neither the return
mechanism nor executable memory ownership. Lean checks the generated
statements by kernel reduction, so a computationally different
formulation may need an additional proof.

## Memory through calls

[Assessment](../../../llp/0049.017.014-machine-control-across-languages.research.md#replaying-effects).
Run `python3 -B handoff.py` here to replay the
[recorded windows](results/handoff.json) with Lean 4.36.0 and Python,
or `python3 -B handoff.py "$work"` to extract them from the original
macOS builds. Fresh extraction checks the images, scanner bytes,
prologues and sites. Replay checks consistency against the existing
records and fixed window and leaf digests. The initial version checked
31 named statements, 39 examples and [32 interpreter examples](EffectChecks.lean).

[VMStamp](VMStamp.lean) checks both K and matched Rust sites in
placements A and B. The linked caller windows agree within each
placement. A normal call supplies the status, final packed word,
preserved registers and declared edit. The continuation includes
the failure branch or the reload and first count or flag decision.
The stack relation remains an assumption at each site. The separate
`Delivered.extent` and `Delivered.advance` results require valid
numeric ranges. `Delivered.flag` checks both branches of the second
site and the value left in x2. None establishes storage ownership, correct
scanning, the actual callee's reads or the rest of the parser.
[Transport](Transport.lean) and [Journal](Journal.lean) also serve
the [packet client](tally/README.md#replaying-the-first-call).

## Executing the provider

[Assessment](../../../llp/0049.017.014-machine-control-across-languages.research.md#executing-the-provider).
The same [handoff commands](#memory-through-calls) now check 77 named
statements, 52 generated Lean examples and 23 `#guard` tests, plus
the interpreter examples and [36 leaf examples](LeafChecks.lean).
The tests run only on local proof inputs. They leave the binaries intact.

For each placement and site, read the generated `through_*` theorem
in [handoff.py](handoff.py) as an application of [Mount.install](Mount.lean).
Start at a live caller window with `Loan`. Supply memory, registers
and the remaining input bytes. The byte list must agree with the
caller memory. The result gives the actual modeled body trace and
return, unchanged input including the consumed prefix, the four
output bytes and the next decision. The packed answer comes from
[Prefix.scan](Prefix.lean). No caller-supplied answer is required.

* [ByteLeaf](ByteLeaf.lean) logs ordered effects, newest first.
  [ByteView](ByteView.lean) interprets each byte using the containing
  aligned little-endian cell. Helper loads and stores share this
  memory. One test reads a byte from a preceding word store.
  [ReplayLeaf](ReplayLeaf.lean) equates the terminal memory with
  applying the log's edits to the initial memory in execution order.
* [LoopBody](LoopBody.lean) describes the concrete schedules.
  [ScanLaw](ScanLaw.lean) connects operands to the byte predicate.
  [RunScan](RunScan.lean) proves the loop for any permitted length.
  An alternative body may establish `Verified` by another argument.
* The claim covers the two scalar implementations only. Input validity,
  ownership, the live frame, the ABI, extraction and the instruction model
  remain assumptions. The scans have no stack spills and no read after
  a write. The model makes no general claim about helpers that do.

## Different read schedules

[Block reads](blocks.md) compares the scalar footprint with the
16-byte paths of O4 and O5. Run `python3 -B chunks.py` from this
directory for replay or supply the frozen build directory to check
the linked images and compare mask arithmetic with Arm64 hardware.

[Whole O5 scan](schedules.md) follows the full body and the caller
through its sign test. Run `python3 -B schedules.py` here with Lean
4.36.0. Add the frozen build directory to extract the linked words.
The proof ends before the Rust suffix search.
