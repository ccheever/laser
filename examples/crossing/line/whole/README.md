# Whole procedure inspection on Darwin Arm64

[LLP 0049.019.003](../../../../llp/0049.019.003-whole-procedures.rfc.md)
describes the experiment. Use the pinned Lean toolchain and
LLVM 22 llvm-mc.

```sh
laser query entry program.lsrk f.lsrm --json
laser query entry program.lsrk f.lsrm --symbol-prefix gold_ --require-linked-entries IMAGE --json
laser query entry program.lsrk f.lsrm --proof-input
```

Keep a portable K specification with a public `@export_abi`,
`facets no_gc` and `certify no_alloc`. Use u32 or u64 and
`Slice[u32]` inputs, optionally `edit`, with a u32 or u64 result.
Arguments and the final result pointer fill x0 through x7.
A view uses one pointer and one length register. This requires
the Darwin ABI. Example of the companion file for a function
returning its only u32 parameter

```
machine arm64 f abi align 32:
	clobber x0
	entry:
		str w0, [x1]
		mov w0, #0
		ret
```

Declare all clobbers using x0 through x17, v0 through v7,
v16 through v31 and `nzcv` for flags. W writes kill the
corresponding X register. Use named destinations, one
instruction per line, `//` comments and labels ending in `:`.
Integer immediates take decimal or hex literals. Spell a label
displacement in bytes, e.g. `adr x10, found-448`. Supply every
possible destination of a computed jump, comma-separated after
the register, e.g. `br x10, first, second, found`. Address
formation supports local addresses, copies, conditional selection,
joins and addition of shifted, bounded values. `align 32` inserts
NOPs up to the next 32-byte boundary. No assembler directives
or literal instruction encodings.

## Write a family of blocks

[The compact search](hit-blocks.lsrm) constructs the same
135 words as [the original](hit.lsrm). Use `bind name=x0`
after `clobber` to name a physical register with its width.
Keep the clobber list physical. A write through w0 changes x0.
A binding offers no protection against overwriting a live value.

```
    adr target,Lfound-(28*stride(step,Lfound))
    add target,target,x6,lsl #(log2(stride(step,Lfound)))
    ...
    br target,step[*],Lfound
comptime for k in 19..>2:
    step[k]:
        add next,line,#(4<<k)
        comptime if k>12:
            ldur end,[next,#-4]
        else:
            ldr end,[line,#((4<<k)-4)]
        cmp end,position
        csel line,next,line,ls
Lfound:
```

The loop generates indices 19 through 3. Both `..<` and `..>`
exclude the endpoint. Use tabs or consistent spaces. An indented
`comptime if` compares the index to an unsigned constant. Supply
both arms. No nested loops. Use `#(expression)` for checked
arithmetic. Label differences are bytes. `stride(step,Lfound)`
requires the same positive distance between consecutive steps
including the last gap to `Lfound`. The shift requires an exact
power of two. One instruction always occupies one word.

## Extract an inline helper

Place local `inline fn` definitions after `bind` and before `entry:`.
Write the parameters in call order, with the exact register spelling
class (`w`, `x`, `s`, `d`, `v` or `q`) or `const`. Call an earlier
definition with named arguments. [The search](hit-inline.lsrm)
uses this pair both directly and inside `halve`.

```
inline fn choose(edit base:x,next:x,end:w,pos:w):
	clobber nzcv
	cmp end,pos
	csel base,next,base,ls
```

```
choose(edit base: line,next: next,end: end,pos: position)
```

An ordinary argument is read-only. `edit` permits a read and
requires a write. `out` requires a write before the first read,
including within a nested call. `stores` requires a store through
that exact unchanged X register. Repeat the mode on the argument.
Only read-only arguments may share physical slots. The caller
still owes valid memory, alignment, permissions and bounds.
For example, the following call in [Willow](../../audio/willow/clear/paths/tile-inline.lsrm)
uses the enclosing iteration for its offset.

```
inline fn fill(stores base:x,zero:q,offset:const):
	stp zero,zero,[base,#(offset)]
```

```
comptime for i in 0..<4:
	fill(stores base: history,zero: q0,offset: 32*i)
```

Use only parameters and constants in helper operands. Define labels,
alignment and loop headers in the caller. A helper can choose
instructions using `comptime if` over a constant parameter. Every
arm must occur in at least one expansion. Helpers cannot read
incoming flags. A leading `sets nzcv` exports defined flags.
`clobber nzcv` permits local use and leaves the flags unavailable.
Omit both to preserve flags without using them. The public build
subset does not support flag operations. The inspector shows the
call path on each expanded row in `inline`, outermost first.

[Fit](fit-inline.lsrm) reuses six adds in the tail and both
scalar groups of the large loop. [One theorem](proof/PrefixCall.lean)
proves the seven adds of the enclosing operation under distinct
register assignments. [Carry](proof/Carry.lean) checks that the
second reads the first result. [Stale](proof/Stale.lean) shows
why one initialized register of the right width cannot substitute
for another. A raw call can still make this mistake.

## Pass an exit to a helper

Use a `label` parameter for a direct branch. In the
[decoder](../../resume/modules/cursor/extract.lsrm) the helper owns
both the width check and its branch. The caller chooses where to
handle the failure. This expands to three ordinary instructions.

```text
inline fn validate(left:w,width:w,reject:label):
	clobber nzcv
	cmp width,#0
	ccmp left,width,#0,ne
	b.lo reject
```

```text
validate(left: remain,width: width,reject: bad)
```

Pass a plain entry label of at most 64 bytes. Use a name suitable
for a binding or `entry` itself. Nested calls can forward a label
parameter. Every expansion must use each label. A label cannot
supply a register, an immediate or an indirect destination. A
plain `b` must end every enclosing helper and supplies no result.
Conditional branches can continue inside the helper. A taken exit
leaves every enclosing call. The public subset admits
`b`, `cbz` and `cbnz` in either direction on its usual operands
when the [whole graph stays acyclic](../../entry/README.md#writing-a-procedure).
The separate scalar refinement mode requires forward edges. The
[public example](../../entry/deposit-inline.lsrm) needs no flags.

Every exit must define all `out` registers and must have read
every connected input before any write to that input. Use `edit`
to allow an unchanged register on early return. Stores remain
optional on a path. A `sets nzcv` promise must hold even on an early
exit. Each exiting `clobber nzcv` drops the flags, starting with
the innermost helper. A named result exists on normal completion
only. Even a taken branch targeting the next word skips that result.
See [the trial](../../../../llp/0049.017.010.002-return-continuations.rfc.md#passing-exits-to-machine-helpers).

## Pass a particular helper result

Use `let` to name one `edit` or `out` at the end of a call, or
the first destination of an instruction. Use that name as a
helper argument or an explicit input register in the same scope. In [fit](fit-inline.lsrm)
both the next scalar group and a later SIMD broadcast need the
first group's endpoint. Here are the relevant lines, with the
limit check and independent vector work omitted.

```
let half=prefix(edit start: x1,prior: x8,edit a: x9,edit b: x10,edit c: x11,edit d: x12).d
let bias=half.w
prefix(edit start: x4,prior: half,edit a: x13,edit b: x14,edit c: x15,edit d: x16)
dup v28.4s,bias
```

The producer chooses `x12`. The optional `.w` view names its
low 32 bits as `w12`. Neither declaration inserts a move.
Declare the view before passing the original. Each name needs
one source use before the next write. A helper argument cannot
share a register with another argument. Replacing even
one of the two names above with a register leaves a missing use.

An intervening write through either width invalidates a pending
connection. Each path that reaches the consumer must have passed
the producer since the last use. A path can skip the consumer.
A `bind` names a physical register across writes. A `let` names
a specific result. Neither destination of `ldp` can count as an
input. Use a helper with a full `out` definition to name the
second result or finish a partial write such as `movk`.

An inline body or `comptime for` iteration has fresh result names.
[Search](hit-inline.lsrm) defines `stop` in the selected arm of
`comptime if`. The following call to `choose` uses it once per
generated step. At entry, `let jump=add ...` feeds
`br jump,step[*],Lfound`. All 18 targets still need checking.

`query entry --json` shows `connections` on each consuming
instruction or the first word of a consuming call. `producer_exit`
is the final word of the producer, counting from zero. In fit,
word 46 feeds 47 and 69.
[Broadcast](proof/Broadcast.lean) independently proves that the
successful path broadcasts the exact first endpoint to all four
lanes, given the bound on the two groups' sum. The connection
check alone cannot establish that bound or detect a wrong algorithm.
See [the trial](../../../../llp/0049.019.005-inline-machine-helpers.rfc.md#check-both-uses).

## Keep one value across a loop

In [fit](fit-inline.lsrm), name the mask once outside the runtime
loop, then use it in a generated group inside that loop.

```
let reusable mask=pattern(out bytes: w1,out ones: x4,out mask: v31).mask
...
comptime for i in 4..<8:
	scatter(edit sums: v[i],mask: mask)
```

Only a helper's `out` result can be `reusable`. Write one use.
That use may repeat at runtime, and the compiler checks the path
back to it. A write to any lane of `v31` on the way requires a
fresh producer. If the use is inside a `comptime for`, it must
expand once per iteration at the same source location. As a
helper argument at entry, `v[i]` chooses a physical register by
the current iteration. The ordinary class, overlap and reserved
register checks apply to each expansion.

Use `Lpattern` and `Lbig` to mark the setup span, including
alignment. The loop uses `Lscatter` and `Ladded` to enclose
the generated table lookups. [Mask](proof/Mask.lean) checks
the value and four lookup results on the same execution that
records memory writes. [Live](../../entry/Live.lean) checks all
decoded successors to carry a register through a region. Number
the words before the region 0, the live words 1 and the rest 2.
A successful path between two words numbered 1 stays live because
no step can decrease the number. This is a preservation theorem.
[Gate](../../entry/Gate.lean) checks where a path can enter.
[Origin](proof/Origin.lean) proves that every successful execution
from entry reaching any point in this loop executes the setup
and has the expected mask there. This uses the actual setup
instructions and preserves the surrounding ordered writes.
It leaves the question of which inputs reach that point open.

[Visit](proof/Visit.lean) supplies two visits on one real execution.
The first uses an empty write log and the second uses the preceding
24 endpoints. It checks four concrete inputs through the linked
`ret`, including a failed 24-word block followed by scalar retry.
[Wide](../../entry/Wide.lean) connects the eight-byte result and
the ordered writes to portable K. [WordChecks](../../entry/WordChecks.lean)
tests overlapping reads and writes on one editable object. The
[trial](../../../../llp/0049.019.005-inline-machine-helpers.rfc.md#endpoints-and-a-concrete-execution)
lists assumptions and limits. The four examples cannot establish
correctness on arbitrary inputs or authorize a production build.

```sh
export LASER_LEAN_CHECK="$PWD/lean/LaserCheck/.lake/build/bin/laser-lean-check"
test -x "$LASER_LEAN_CHECK" || exit 1
cargo test --offline -p laser-cli --test outcomes inline_operands -- --nocapture
cargo test --offline -p laser-cli --test outcomes inline_results -- --nocapture
cargo test --offline -p laser-cli --test outcomes inline_prefix -- --nocapture
cargo test --offline -p laser-cli --test outcomes two_visits -- --nocapture
cargo test --offline -p laser-cli --test outcomes inline_flags -- --nocapture
cargo test --offline -p laser-cli --test outcomes inline_outputs -- --nocapture
```

## Follow a label through the actual execution

Add `--with-labels` to `query entry --proof-input --with-source`.
Use `--require-linked-entries` for claims about a linked image.
The extra field `machineLabels` lists names as UTF-8 bytes paired
with zero-based word positions after expansion and alignment.
Different names can share a position. Export accepts up to 4,096
names of at most 256 bytes each and 64 KiB of names in total.

For example, in the Lean library for [hit](hit-inline.lsrm),
with `Laser.Portable`, `Laser.Dispatch` and `ArmBlock.Trace` open,
name a destination from a generated family.

```lean
def low := location machineLabels "step[3]"
def reachesLow := visit words low (fun _ _ _ writes => decide (writes = []))
```

`location` requires one matching name at a declared position in
the image. `visit` takes at least one step and finds the next
occurrence of that **particular** label. To check the first
dispatch destination, use `seek` with a predicate that accepts
**every** label and check the name in the postcondition. Otherwise
a jump to an earlier step could fall through the expected one.
[Handoff](proof/Handoff.lean) exercises both on a line with
48 endpoints. The two certificates share [a fixture](proof/Sample.lean).
They check the two functions separately.

[Trace](../../entry/Trace.lean) counts fetches, including the stop.
`visit` budgets the number of words plus one. Use `seek` directly
for a different bound or an immediately eligible stop. Exhaustion,
an undecodable word and a failed postcondition all fail the check.
The [tests](proof/visits.rs) change padding, instruction order and
path lengths without changing the proof. The named positions
never establish instruction semantics or select a build.

## Follow a result between linked procedures

To include a second machine body, give `--also-entry` a path to
the authored procedure. Both entries must match the same executable
and symbol prefix. From this directory, with `image` set to the
absolute path of the `visits` executable, run

```sh
p=$(mktemp -d)
laser query entry ../coral/line.lsrk hit-inline.lsrm \
  --symbol-prefix whole_ --require-linked-entries "$image" \
  --proof-input --with-source --with-labels \
  --also-entry fit-inline.lsrm > "$p/Image.lean"
```

`--also-source` and
`--also-entry` share a limit of eight distinct additional functions.
The source-only companions appear first. The main entry keeps the
old `primary`, `words` and `machineLabels` interface. Use
`Laser.Portable.linked "fit"` from [Delivery](../../entry/Delivery.lean)
to get the corresponding definition, words, frame and position.
Use `(linked "fit").location? "Ldone"` to look up a label **in that
entry**. Names require `--with-labels`. A companion cannot use the
primary's scalar refinement.

[Joint](proof/Joint.lean) follows the ordered writes and both ABI
output cells through a subsequent search. [Lines](proof/Lines.lean)
checks four producer executions. The proof covers all search
positions on these results. `forward` derives the same call
using the top half of `x8` at return. The actual instructions a caller uses
between calls, runtime addresses and general machine-level `fit`
correctness remain open. The compiler replays placement and any
dispatch obligations. Run the separate Lean proofs for the semantic
claims. [LLP 0049.019.006](../../../../llp/0049.019.006-linked-handoffs.rfc.md)
records the decision.

## Inspect control and results

The JSON rows use zero-based word positions and report the
source line and iteration. `--proof-input` prints the Lean
dispatch proof for an entry with an indirect jump. It checks
incoming alternatives and destination coverage conditional on
the extracted graph, register writes, labels and inferred ranges.
Use `--require-linked-entries` to check the aligned image interval.
This query never selects an implementation for a build.

For a pure u32 to u32 entry of at most 64 forward words, try
`--refine-bits N` with N from 1 through 8. This asks Lean to
prove that N low bits determine the observed decisions and result
on both sides. It compares all representatives after establishing
that fact. An insufficient N, an unsupported instruction or a
mismatch can each prevent proof. The optional mode checks the
actual address at each visited jump in the scalar model. The
ordinary interval approximation can conservatively refuse
[the repeated index](edges/repeated.lsrm).

```sh
cd examples/crossing/line/whole/edges
laser query entry pick.lsrk repeated.lsrm --refine-bits 1 --json
laser query entry pick.lsrk frozen/trial.lsrm --refine-bits 2 --proof-input
# Expected refusal despite identical possible destinations
laser query entry pick.lsrk frozen/wrong.lsrm --refine-bits 2
```

The scalar result concerns the decoded word model and K terms.
Memory bounds, termination and equivalence for the full search
remain open. Keep Rust in production.

## Reproduce the measurements

Use the same Darwin Arm64 tools as the [original line experiment](../README.md).
The harness uses a fresh directory. It first checks the requested
words against the original independently assembled pair and the
Rust assembly control. Only identical words can reach the client.
It compares the two resulting linked entries through the compiler,
checks the same words at live addresses, runs the original logical
oracle for all six implementations, then times the pairs. The
additional count and overflow tests run against the K words.
The refusal run checks changed copies offline. It never runs them.

```sh
cargo build --offline -p laser-cli
q=examples/crossing/line/whole
d=$(mktemp -d)
laser=target/debug/laser
python3 -B "$q/replay.py" "$laser" "$d/run"
python3 -B "$q/replay.py" "$laser" "$d/run" --refusals
lean -DwarningAsError=true "$q/Prefix.lean"
"$laser" query entry "$q/../coral/line.lsrk" "$q/hit.lsrm" \
  --symbol-prefix whole_ --require-linked-entries "$d/run/last1" \
  --proof-input > "$d/dispatch.lean"
lean -DwarningAsError=true "$d/dispatch.lean"
cargo test --offline -p laser-cli --test outcomes entry:: -- --nocapture
```

Set `LASER_LEAN_CHECK` to the absolute path of the built checker
and check for skip notices. The tests require successful linked
demand and rejection of unsupported build selection. To repeat
the six-way comparison with the extracted helpers, run
`python3 -B "$q/replay.py" "$laser" "$d/helpers" --helpers`
with a fresh output directory. Run the four concrete fit cases
and nine searches on each result against compiled
portable K and all six controls with
`python3 -B "$q/replay.py" "$laser" "$d/visits" --visits`.
This compares final memory and status and saves the joint proof
input in `$d/visits/Image.lean`. The proof separately checks the
ordered writes. To exchange the addresses of
the two byte-identical entries with the handwritten control, run
both orders in fresh directories.

```sh
python3 -B "$q/replay.py" "$laser" "$d/forward" --exchange
python3 -B "$q/replay.py" "$laser" "$d/reverse" --exchange-reverse
```

```sh
cd examples/crossing/line/whole
python3 -B replay.py
python3 -B -c 'from replay import Path,report; report(Path("repeat.csv.gz"))'
```

`paired.csv.gz` uses the disclosed frozen kit. `repeat.csv.gz`
comes from a fresh build after the review changes. Both use the
same seeds and have the same `linked.json`. The printed columns
give length, workload, comparator, median ratio of K time to that
comparator, a paired session bootstrap interval and four individual
layout medians. In `replays.txt` each row gives the repetition,
layout, elapsed seconds, dispatch proof digest and image digest.

The [author record](author/NOTES.md) uses a separate scratch
directory with the inputs listed in [freeze](author/freeze).
The supplied image was `first0` of the [earlier run](../mainrun/build.json).
Its exact offsets are local to that run. The frozen binary and
image are omitted. The independent expansion helper is retained
to show how the supplied listing became the two K files. The
current compiler reads those files directly. Neither the helper
nor the independent assembly file participates in the query.

The [seven historical proof changes](dispatch-refusals.txt)
use the original certificate format. To repeat them now, flip
the same zero-based word and bit positions one by one in `def words`.
For each remaining case change only `def jump17`. Replace the
lower bound 8 with 4, the upper bound 1048576 with 2097152,
or remove destination 82. Replay a fresh copy for each change.
Each must fail. The [tests](tests.rs) also alter the incoming
arms, write sets, local label list and register operands in
standalone Lean inputs.

## Exercise the existing K caller

From the repository root after the fresh measurement build, with
the same `laser` and `d` as above, run

```sh
laser="$PWD/$laser"
q="$PWD/examples/crossing/line/whole"
cp -R "$q/../coral" "$d/portable"
cd "$d/portable"
"$laser" build client.lsrk --release --portable-blocks \
  --require-object-leaf line.fit,line.hit --symbol-prefix gold_ \
  --emit-abi out --static-lib out/libline.a --json >portable.json
clang -std=c11 -O2 -Iout tests.c out/libline.a -o testk
./testk
clang -std=c11 -O2 -Iout -Dgold_fit=whole_fit -Dgold_hit=whole_hit \
  tests.c out/client.c "$d/run/whole.o" -o testmatch
for name in fit hit
do
    "$laser" query entry line.lsrk "$q/$name.lsrm" --symbol-prefix whole_ \
      --require-linked-entries testmatch --json >"$name.json" || exit 1
done
./testmatch
```

The second invocation compiles the generated client with only the
external names changed. The experiment explicitly supplies the
previously compared object. No proof of that substitution follows.

## Replay the search proof

On Darwin Arm64 with the pinned tools above, run this from the
repository root. Setting `LASER_LEAN_CHECK` makes missing proof
tools fatal. Check that one test ran.

```sh
export LASER_LEAN_CHECK="$PWD/lean/LaserCheck/.lake/build/bin/laser-lean-check"
cargo test --offline -p laser-cli --test outcomes \
  whole_entry::proof::one_continuation_for_two_linked_searches -- --nocapture
```

The [test](proof/replay.rs) builds a fresh temporary Lean library.
It independently assembles each control, demands the matching linked
entry and compiles the inspector's
`--proof-input --with-source --also-source fit` as `Image.lean`.
`--with-source` adds typed portable statements, parameter order,
executable semantics and declared clobbers for the primary function.
It works for a direct entry too. Each optional `--also-source NAME`
adds one portable definition from the same module. These are
`other0` through `other7`, in request order. The primary and
companions share a 2,048-node limit. Names are UTF-8 byte lists.
A companion carries no claim about any machine implementation.

The model covers checked u32 and u64 words, casts, u32 views,
edits, simple while loops, counted loops and break. Unsupported
operations, including lowered loop guards and calls, fail export.
Authors still supply proofs. A successful query alone makes no
claim of equal results.

[Bridge](../../entry/Bridge.lean) checks the declared frame against
the emitted words. [Linked](proof/Linked.lean) proves the machine
answer, restricting all reads to the initialized prefix.
[Source](proof/Source.lean) executes the emitted K loop symbolically.
`Line.Search.sortedHit` proves that both sides finish with the same
answer for sorted, initialized words under the stated input conditions.
The length guard keeps the loop within 21 probes and 110 portable
statement steps. These count proof steps, independent of Pilot fuel.

[Names](../../entry/Names.lean) looks up source bindings, loops and
companion definitions from the current export. For example, these
are actual expressions in the proofs.

```lean
def producer := companion "fit"
def anchor := producer.atLoop (.induction "i")
```

`primary.atLoop (.guard "lo")` requires exactly one top-level
while loop whose condition reads `lo`. The search facts refer to
`primary.slot "lo"` even if the frontend moves the local.
The `.lookup` and `.loop?` forms return `none` on missing or
ambiguous matches. A name shared by two declarations in disjoint
scopes is ambiguous. Lookup omits compiler temporaries, snapshot
slots and names over 256 UTF-8 bytes. Those slots still execute.
Recompile `Names` whenever the generated `Image` changes.

`walk` follows actual statement steps. `transfer` carries a
successful walk, its writes and its continuation into the full
execution. An author proposes lengths from statement counts,
branch choices and iteration bounds. The kernel checks that
execution reaches the expected point with the stated live values.
The tests move bindings before and inside both loops, add a local
inside the nonempty branch of `fit`, lengthen just one search arm
and reorder the companions. The longer search path determines
the allowance. Each arm still has its own execution proof. The
flat path counter needs author choices for conditional branches
and does not infer invariants or handle arbitrary nested paths.
A load that can trap still breaks the proof even if its result
goes unused.

[Effects](../../entry/Effects.lean) replays ordered writes.
[Batch](proof/Batch.lean) specifies a maximal extension.
[Advance](proof/Advance.lean) proves that the exported portable
`fit` computes that extension in at most `8*adv.len+14` steps.
[Compose](proof/Compose.lean) feeds its post-memory and decoded
count into the search proof. `Line.Edit.compose` covers successful
and rejected shapes. `Line.Edit.reuse` shortens a valid prefix
without erasing the suffix. [Trials](proof/Trials.lean) instantiates
growth, a decreased limit and rejection. Neither the machine `fit`
nor the calling code is verified by this proof.

The second schedule moves ten loads before their independent adds.
Neither control is run. Test both schedules, a different portable
midpoint, and a stale machine body paired with a strict comparison.
[Disagree](proof/Disagree.lean) is exclusively for that last input.
It proves different answers on a tie. The
[extra probes](proof/Examples.lean) apply to the correct programs.
The fixture also checks exact byte demand independently of semantics.

For an existing matching workload image you can also replay just
one proof. In the shell used for the measurement run, from the root,
set `laser` to the compiler path and `d` to the measurement directory.
Use an empty scratch directory and the pinned toolchain.

```sh
q=examples/crossing/line/whole
p=$(mktemp -d)
cp "$q"/../../entry/ArmBlock.lean "$q"/../../entry/Frame.lean \
  "$q"/../../entry/Bridge.lean "$q"/../../entry/Names.lean "$q"/../../entry/Effects.lean \
  "$q"/Prefix.lean "$q"/proof/*.lean "$p/"
"$laser" query entry "$q/../coral/line.lsrk" "$q/hit-blocks.lsrm" \
  --symbol-prefix whole_ --require-linked-entries "$d/run/first0" \
  --proof-input --with-source --also-source fit > "$p/Image.lean" &&
(
  export ELAN_TOOLCHAIN="$(cat lean/LaserCheck/lean-toolchain)"
  cd "$p" || exit 1
  export LEAN_PATH=.
  for m in ArmBlock Frame Prefix Window Shape Dispatch Tail Tiny Hit Image Names Bridge Linked Source Examples \
           Effects Batch Advance Compose Trials
  do
    lean -j2 -DwarningAsError=true -o "$m.olean" "$m.lean" || exit 1
  done
)
```

To check the two linked entries together, follow the same recipe
from the root with the output of `--visits` in `$d/visits`. The
compiler has already compared both intervals of that executable
and emitted the joint input. Regenerate it after any change.

```sh
q=examples/crossing/line/whole
p=$(mktemp -d)
cp "$d/visits/Image.lean" "$q"/Prefix.lean "$q"/proof/*.lean "$p/" &&
for m in ArmBlock Frame Bridge Names Effects Nested ArmEdit Path Trace Wide Delivery
do
  cp "$q/../../entry/$m.lean" "$p/" || exit 1
done &&
(
  export ELAN_TOOLCHAIN="$(cat lean/LaserCheck/lean-toolchain)"
  cd "$p" || exit 1
  export LEAN_PATH=.
  for m in ArmBlock Frame Prefix Window Shape Dispatch Tail Tiny Hit Image Names Bridge \
           Linked Source Effects Batch Advance Compose Nested ArmEdit Path Trace Wide \
           Sample Delivery Joint Lines HandoffChecks
  do
    lean -j2 -M 2300 -DwarningAsError=true -o "$m.olean" "$m.lean" || exit 1
  done
)
```

[LLP 0049.019.004](../../../../llp/0049.019.004-block-facts.rfc.md#one-proof-for-generated-blocks)
records the search limitations. The [edit experiment](../../../../llp/0049.019.004-block-facts.rfc.md#carry-a-prefix-through-an-edit)
requires a valid initial prefix and initialized advances on the
accepted path. The output slot, image and data ranges must be
disjoint, aligned and within the address bounds. The memory model
uses aligned u32 cells at byte addresses. Trust still includes the K
frontend, the exporter and the semantics of each modeled operation.
Regenerate the input from current files and the intended linked
image. Old proof inputs describe the old program. No ordinary
build uses this proof to select a procedure.

For an unrelated scalar example see [clamp](../../entry/clamp.lsrk),
its [machine implementation](../../entry/clamp.lsrm) and its
[proof](../../entry/Clamp.lean). The same `Agrees` statement connects
a portable loop to a conditional select. Run
`cargo test --offline -p laser-cli --test outcomes whole_entry::proof:: -- --nocapture`
for both examples and the Pilot comparisons.

### Follow the caller through both returns

[The linked caller experiment](../../../../llp/0049.019.007-linked-callers.rfc.md)
adds [place.lsrm](call/place.lsrm). The first procedure returns the
packed count in x8 and in the output area. The caller saves two W
values, issues `bl fit`, restores its frame and tail-branches to
`hit`. [The tests](call/tests.rs) also reload the count from the
output area with and without clearing x8. On Darwin Arm64 with
the same prerequisites as above, from the repository root, run

```sh
LASER_LEAN_CHECK="$PWD/lean/LaserCheck/.lake/build/bin/laser-lean-check" \
cargo test --offline -p laser-cli --test outcomes whole_entry::proof::calls:: -- --test-threads=2
```

To inspect the forwarder on its own, assemble the independent
control in a temporary directory. Use the actual executable as the
authority for both the placement and instruction words.

```sh
q=examples/crossing/line/whole
p=$(mktemp -d)
printf 'int main(void) {return 0;}\n' > "$p/main.c"
clang "$p/main.c" "$q/../gold/asm.S" "$q/call/abi.S" -o "$p/image" &&
"$laser" query entry "$q/../coral/line.lsrk" "$q/hit-inline.lsrm" \
  --symbol-prefix gold_ --require-linked-entries "$p/image" \
  --also-entry "$q/fit-inline.lsrm" --with-caller "$q/call/place.lsrm" \
  --proof-input --with-source --with-labels > "$p/Image.lean"
```

The query itself replays `callerWords`. This checks operand encoding,
frame discipline and direct destinations. The separate [checked](call/Checked.lean)
theorem proves the line-specific argument setup and memory outcome.
Run the test above to replay it and the controls. An arbitrary caller
with matching instructions can pass the query and fail the application
proof. The inspector never selects an implementation. The second
example, [two](call/two.lsrm), calls clamp then parity. It uses
the same rule with x9, x13, x15 or no temporary address register.

#### Change a schedule

Compare [place](call/place.lsrm) with [place-copy](call/place-copy.lsrm).
The second saves the two words in reverse order at offset 24,
copies x8 to x10 before overwriting x8 and issues the shift before
the frame restore. Neither requires a new proof script. The
[tests](call/tests.rs) supply a small `Request.lean` for each run.
For both forwarders it contains

```lean
import Invoke
open Line.Edit.Joint
def requested : Channel := .packed
def reservation : Nat := 32
```

Choose `.cell` for the reloads. [Checked](call/Checked.lean)
uses `supply` to require the selected source. The proof allows
the register and the initialized cell to disagree. It specializes
to the real return when proving the full result. A failed proof
may mean an unsupported schedule. To look for a counterexample
after building [Probe](call/Probe.lean), use

```lean
import Probe
open Laser.Portable Line.Edit.Joint Line.Edit.Joint.Probe
#eval diagnose .packed caller.ops 32
```

For a concrete miss, `Probe.refused (by decide +kernel)` proves
the corresponding `¬ Supplies .packed caller.ops 32`. The late-copy
test reports `countW2 3 0 (some 4)`. It expected 3 and received
0 in w2. At word 4, the two register probes first agree in all
checked registers and private words. An empty report proves
nothing. The adapter now accepts a representable line pointer, an
8-byte aligned result address with room for 16 bytes, and a declared
stack reservation. The integrated proof still uses four specific
producer inputs and addresses.

#### Carry the arguments in registers

Pair [this producer](call/fit-carry.lsrm) with [this caller](call/place-carry.lsrm).
Set `reservation` to 16 for this schedule. The caller holds the two
values in x17 and x16. The linker can use those registers in a stub.
The [proof](call/Through.lean) requires an exact direct call and a
frame proving the actual producer leaves those registers untouched.
The old producer can silently change the answer if used with this
caller. [Mismatch](call/Mismatch.lean) proves one such execution.
The test never executes that image natively.

On Darwin Arm64 with the proof tools above, run

```sh
cargo test --offline -p laser-cli --test outcomes whole_entry::proof::calls::registers
cargo test --offline -p laser-cli --test outcomes whole_entry::proof::calls::registers::paired::integrated_callers -- --ignored --nocapture
```

The second command builds and checks all three pairs before timing
each layout. The four proof inputs and the timing corpus differ.
See [scope and costs](../../../../llp/0049.019.007-linked-callers.rfc.md#carry-words-in-preserved-registers).

### Check the second return

On the same Darwin Arm64 proof toolchain run

```sh
cargo test --offline -p laser-cli --test outcomes whole_entry::proof::calls::cascade -- --nocapture
cargo test --offline -p laser-cli --test outcomes whole_entry::proof::calls::registers::carry_and_spill -- --nocapture
```

[The repeated caller](call/cascade.lsrm) clamps twice and sends
the second result to parity. [The test](call/cascade.rs) assembles
independent instructions and inspects each final image. It proves
the actual route and result before running four positive images.
[The wrong-answer proof](call/Ignored.lean) checks a fifth image
without running it. The line test reuses the same invocation step and
checks its own incoming setup, register operations and rank together.
These are manually linked trials. [The assessment](../../../../llp/0049.017.010.004-whole-call-evidence.rfc.md#assessment)
states what remains open for source binding and selection.

### Replace the second procedure

Use the same Darwin Arm64 environment, with `LASER_LEAN_CHECK` set
to the built checker so that missing tools fail the test. From the
root, run the following commands.

```sh
d=examples/crossing/line/whole/call
shasum -a 256 -c "$d/frozen.sha256"
cargo test --offline -p laser-cli --test outcomes whole_entry::proof::calls::cascade::substitution -- --nocapture
```

[The caller](call/relay.lsrm) uses x9 in the second argument setup.
[The provider test](call/substitution.rs) supplies a second name for
[the same K definition](../../entry/clamp.lsrk). Compare
[the rescheduled select](call/bound.lsrm) with [the loop](call/countdown.lsrm).
For a result-only consumer both must pass. For a
[five-instruction requirement](call/Tight.lean) the select must pass
and the loop must fail. This bound counts the worker's RET and excludes
the caller's BL. The test assembles an independent spelling of each
implementation, checks the final Mach-O against the K source and
replays the proof before running any positive image.

For a local repair run the `failed_obligations` filter. Each expected
refusal includes a variant, call site, theorem and diagnostic. For
`sourceBinding` inspect the definition and parameter positions.
For `behavior` check the chosen arguments and mapped results. A correct
result with a lost `livePointer` needs a register or caller change.
For `demand` inspect the second BL. Reapply the complete `same_consumer`
test after a change. These are test diagnostics. No compiler flag
authorizes this experimental path.

Use this safe Rust control to check the same results and inspect the
call, including a bypass with the worker still installed.

```sh
w=$(mktemp -d)
for mode in plain countdown bypass; do
  for kind in ordinary retained; do
    exe="$w/$mode-$kind"
    rustc +1.99.1 --edition 2024 -O -Dwarnings --cfg "$mode" --cfg "$kind" "$d/substitute.rs" -o "$exe"
    "$exe"
    llvm-objdump --disassemble-symbols=_consume,_second_limit "$exe"
  done
done
```

[Results, limits and decisions](../../../../llp/0050.001.008-one-contract-through-linking.rfc.md#assessment)
include the costs of fresh replay. The digest list records the
historical trial. It imposes no restriction on changing these files
after the experiment.
