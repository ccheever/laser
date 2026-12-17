# LLP 0049 — A second language from source to linked code

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Interop
**Author:** Codex
**Date:** 2026-12-17
**Related:** [Objectives](0000.000-fire-goals.principles.md#laser-k-objectives), [First principles](0047.010-first-principles.research.md#first-experiment), [Language design](0048-language-design.research.md#test-of-the-design), [Maximum control](0046.040-maximum-control.research.md#what-would-count-as-maximum-control-now)

## Question

[confirmed] Charlie Cheever, 2026-12-17, requested an independent
parallel experiment. Freeze the requirements, give the designer the
lessons from K and reopen everything from syntax to machine verification.
Use the existing compiler as the reference.

[observed] Both [window checkers](0047.010.000-window-permissions.rfc.md#what-the-second-pass-exposed)
accepted an edge which kept a permission but lost the address. That
trial fixed almost the whole language. It cannot answer how much
complexity a different language could remove.

## Freeze

[observed] Reference commit `2173f85ce4707816e141062bb21251d0900de184`.
The independent author started with a fresh conversation and a scratch
directory containing only the [brief](../examples/alternate/brief.md)
(SHA-256 `464ec0191298809d320c10b692639d9ad894680419ef6cfb5b71b9b3a027c62e`).
The [transfer](../examples/alternate/transfer.md) was sealed separately
(`b80e102ef635b43d15171a2fdcecfced7ec30ef1a8294794545f58598e312b37`).
Isolation is by instructions and separate materials on the same machine.
The evaluator prepares K and expected answers in parallel.

[inferred] Hold the outcomes and control requests fixed. Allow even
the abstractions used to describe them to change. Distill lessons
from [dynamic operands](0041.005-byte-windows-and-calls.rfc.md#what-the-port-found),
[helper boundaries](0048-language-design.research.md#why-composition-is-the-test),
[stale values](0047.010.000-window-permissions.rfc.md#what-the-second-pass-exposed),
[flags](0048.007-delayed-conditions.rfc.md), [linked code](0046.040.007-linked-identity.rfc.md)
and [misleading baselines](0047.010-first-principles.research.md#which-performance-question-comes-next).
Keep all syntax and compiler choices out of the brief. Use independent
expected answers for both. No fixing the compiler to pass the transfer.
Preserve failures, including legal programs rejected. Quarantine wrong
results or false certificates and never run intentionally corrupted code.

## Decision before measurement

[inferred] Judge three hypotheses independently. No composite grade.

* **Dramatically simpler.** For the same guarantees, at least halve
  handwritten application tokens across the three tasks, with no extra
  per-task trusted rules, duplicated specification or hidden work in
  adapters. Count source lines, concepts, delegated trust and limitations
  separately. A tiny subset cannot win by comparison with the entire K
  tree. A missing guarantee makes this claim unresolved.
* **More expressive.** A fresh author must implement the unseen task
  and change its strategy with no compiler edits. Look for an ordinary
  abstraction or optimization that survives composition and is out of
  reach in frozen K. Count copying a body and rewriting callers. Record
  whether the same check survives the edit.
* **More control.** Require a choice K cannot enforce, an unchanged
  public boundary, the correct result, and refusal when the linked
  choice changes. Report whether the guarantee covers an instruction,
  block, entire call or final executable. Separate identity, safety and
  functional correctness at each step. Record ordinary code too.

[inferred] Measure full native calls for a 256-byte equal window
and a 1,024-word valid carry per column. Include validation, ABI
conversion and output writes. Compare both configurations against
portable and authored K and equivalent optimized Rust. Rotate call
order, reverse link order, include a repeated identical arm, save
raw process pairs and give resampled 95% intervals for median ratios.
Only call a win if the upper bound is below one in both orders and
the effect clears the control variation. Measure object build cost
(first, unchanged, one edit), verification, artifact sizes, memory
and allocations. No shipping Rust decision, whole-application
performance claim, new gate or K migration. A strong result earns
a broader experiment with real callers and resource ownership.

## Additional falsifiers before the challenger freeze

[inferred] Outside the brief, challenge the linked carry symbol
with six independent changes. Flip a register bit of a data operation,
change a memory base, invert a branch, exchange two output stores,
overwrite a value with a zero and change a return register. Reuse the
original evidence for each, then pair the unmodified image with a
different source. Never execute these images. Count exact identity
separately from semantic rejection. Store reordering can be equivalent
on disjoint outputs. Compare only claims each tool actually makes.

[inferred] In both languages try the same caller. Given a read slice
of n+1 words, pass its first n and last n to carry with two output edits.
Return 2 for empty input or bad shape. Otherwise pass the incoming edit
to unfold, exposing its status and both buffers. Swap implementations
behind the unchanged caller. Require a source rejection for passing
the same edit twice. Count host code, inlining and missing calls.

[observed] The evaluator also wrote a separate
[scale task](../examples/alternate/graph.md) from the reference
[cap](../examples/ibex3/bytecode/pass_limit.lsrk) and
[solver](../examples/ibex3/bytecode/carry.lsrk). Its SHA-256 is
`c6d1757f02a00bcc2b7f2a759adf967ecf6301e378a4758efb8bbfed05f843ac`.
It was added after the designer's first two native examples worked.
Keep the same ABI and prohibit extra scratch. Score this stretch
test separately from the original three.

## Independent review of the design

[observed] [Astra](reviews/0049-trial.astra.md),
[Fable](reviews/0049-trial.fable.md) and [Neon](reviews/0049-trial.neon.md)
reviewed the same initial design, brief and sealed transfer without
seeing each other's answers. All favored running it. Astra challenged
the token threshold and proposed a source expander. Fable and Neon
questioned how much a successful leaf could establish. Fable requested
independent mutations and Neon a composition test. All challenged
reliance on a single Rust baseline.

[inferred] Keep the original thresholds. Test whether K itself
can express the same work compactly before building an expander.
Use [a short K recurrence](../examples/alternate/compact.lsrk)
that reads the next completed output four words ahead. Charge that
read to the implementation. Include [Rust intrinsics and a safe
iterator version](../examples/alternate/trial.rs). Rust has no
corresponding schedule check here. Fable's proposed two-row
carry identity is a separate optimization hypothesis. A hand-tuned
assembly ceiling, a new K expander and a change of algorithm in the
timed primary arms remain outside this comparison.

## What the independent author built

[observed] Tide uses a restricted Python grammar as its surface.
A typed parameter names a read or edit right and an element size.
A row traversal requires matching extents and a whole number of
rows. A view inside that traversal requires room for the span.
Failure returns the entry's declared value. The window comparison
therefore checks the full dynamic extent before examining the first
byte. The reverse pass has no record shuttling four old and four
new values across a call. A single expression helper is expanded
twice on pairs of words.

[observed] Each source function becomes physical instructions
during checking. A local can keep a register across a loop.
A request can replace a named block, change its schedule and pin
offsets and words. The checker compares expressions for all
registers, the exit decision, reads tagged by the number of preceding
stores, and the exact sequence of stores. It decodes the object
and the final symbol independently of the assembler. A digest
binds the source, schedules and compiler files. A different ABI
adapter, system toolchain or caller requires separate scrutiny.

[inferred] This eliminates a separate machine language for whole
functions and the need to translate user-written portable expressions
into a second, user-written machine specification. It places considerable
trust in direct lowering. An incorrect translation of a dynamic
operand, a missing guard or a bad cursor in the original block
can survive exact replay. The checker establishes a relation to
that block. K's Lean comparison instead relates the selected six
instructions to a model of the original scalar computation. Its
extractor, model and surrounding C still matter. Neither approach
proves the end-to-end source program correct.

## Results on frozen tools

[observed] Two fresh authors got separate directories with the
executable CLI, example programs and their own tasks. The guide
arrived while they worked. Both report using the public interface
only. Neither saw K, the evaluator's code or the other author's
attempts. The designer also used a fresh agent context. These are
separate sessions of the same model. The evaluator knew K and the
tasks, and could inspect the work as it progressed. This is no
blind measure of authoring speed. The [replay](../examples/alternate/README.md)
pins the code and records commands and assumptions.

[observed] Both Tide variants and the corresponding K builds
passed independent comparisons in both link orders. Count each
input once, irrespective of how often it ran.

| Task | Cases | Evidence |
| --- | ---: | --- |
| Dynamic window | 28,675 | All pairs of binary strings up to five bytes, through one past the end and the u32 limit, all byte values, overlapping reads and changed bytes |
| Four-lane reverse pass | 476 | Different lengths, dirty outputs, overlapping reads, guards and recurrence from the completed next row |
| Unseen forward decoder | 3,282 | All strings up to seven words over three values, two long cases, prefix XOR and retained suffix on failure |
| Graph pass bound | 10,949 | 176 existing chain and self-edge cases plus 10,773 cap comparisons, including malformed partitions and extreme limits |

[observed] [The unseen task](../examples/alternate/transfer.md)
changed traversal direction, dependency and failure. Both
[reading the predecessor](../examples/alternate/unfold.tide)
and [carrying its value](../examples/alternate/carried.tide)
built on the first automatic attempt. Using `range(1, len(data))`
left a dynamic guard for `i-1`. Carrying the value needs a seed
guard but removes a load from the loop. The [pinned version](../examples/alternate/carried.lock)
binds the seed, comparison, branch, XOR and store. The same caller
ran both. A locked seed block also fixes unrelated setup instructions.

[observed] The [graph author](../examples/alternate/pass_limit.tide)
first requested a [stride of two](../examples/alternate/refused/pass_limit.tide).
Tide accepts a start and a stop. Halving validated even endpoints
and doubling the index compiled. Both the ordinary and capped K
solver passed the 176 fixtures, including all edited words on
exhaustion. The independent [whole solver](../examples/alternate/refused/solve.tide)
stopped at line 32 with `out of x registers`. Shortening the
[partition cursor's scope](../examples/alternate/refused/scoped.tide)
moved the refusal to line 34. [Unrolling lanes](../examples/alternate/refused/unrolled.tide)
moved it to line 35. Six pointer/count pairs and a limit already
occupy 13 of 18 available integer registers. The checker does
not explain the live set. No Tide solver was executed or timed.
These refusals leave other possible programs open.

### Can the functions form a subsystem?

[observed] The [same K caller](../examples/alternate/compose.lsrk)
ran unchanged with portable, compact and authored implementations
on 2,211 inputs. Of these, 63 failed after entering the decoder,
498 completed and 1,650 failed before decoding. The harness checked
both output buffers. K refused the repeated edit with `LSR1003`
and a missing function with `LSR0102`. This exercises one module.
It does not prove separate compilation or cross-module reuse.

[observed] The [Tide caller](../examples/alternate/refused/caller.tide)
failed with `unknown operation carry` for either decoder, including
with direct unsliced arguments and with the same edit passed twice.
A standalone call to unfold failed as well. A
[prefix passed to an expression helper](../examples/alternate/refused/slice.tide)
reported `unsupported expression Slice`. Tide has no entry-to-entry
calls. Its expression helpers have no stores. A host can combine
the functions but then owns this permission check. The doubled
edit rejection therefore scores as unsupported. Both external
interfaces require real storage and disjoint edits. The Rust
harness establishes those conditions with safe borrows before FFI.

### Can the author change the machine decision?

[observed] The [alternate schedule](../examples/alternate/tide/carry.lock)
moves two length extensions and vector setup between a comparison
and its conditional branch, groups four loads before the bit clears,
changes temporary registers and preserves the ordered edits.
Tide accepted the schedule and checked the final instructions
inside the named functions. The author could remove the lock
without changing a caller. In [an additional test](../examples/alternate/tide/linear.lock)
the author chose fused multiply-add and multiply-subtract. This
does not require every change to be a permutation.

[observed] Change the decoder's carry from x2 to
[x9](../examples/alternate/refused/x9.lock) across the seed and
decode blocks. Tide refused at the first boundary, reporting
`different x2 at block boundary`. The original x2 lock passed.
[K](../examples/alternate/carried.lsrk) proved the XOR in x2.
A separate x9 request also passed K's model proof. The object
contained the seed load, XOR and store in x9. Only the XOR was
demanded in K. The surrounding choices are observations. There
is no evidence here that K can enforce that entire placement
through a future relink.

[observed] In each variant the evaluator changed six linked
instructions or instruction pairs in memory. Tide diagnosed the
source register, load base, branch sense and store order at their
words. It refused the new zeroing and return encodings as unknown.
An external K pin on all 50 words of the authored carry symbol
caught all six changes and refused an exchanged load request.
Changing a source result invalidated Tide's stamp. Independently,
Tide's [author tests](../examples/alternate/tide/test.py) refused all
1,984 one-bit changes to the two alternate functions and a stale
source with unchanged code. K refused an incorrect vector operand
during Lean replay. No changed image was run. The external pin
is specific to this Clang output. K's build report sets
`caller_verified` and `linked_verified` to false.

[inferred] A precise distinction matters here. When the author
likes the automatic register assignment, Tide makes it easy to
demand the surrounding loop operations in the final image.
When the author wants to change that assignment across blocks,
requiring equality of every register at every boundary defeats
the request. K can direct the XOR while leaving the loop to Clang.
Neither shows full control over a composable system.

## Where the complexity went

[observed] Tide's three compiler files total 1,059 lines or
44,136 bytes. Python supplies the parser, clang the assembler
and the system linker the final image. Tide handles placement,
checks and decoding. K uses a dedicated frontend, typed operations,
a checker and Lean replay, a C emitter, runtime headers, Clang,
and separate machine extraction and model checks. Comparing total
repository sizes would charge K for unrelated features. Instead
count the handwritten source for the same tasks. The [driver](../examples/alternate/experiment.py)
counts word runs, operators and punctuation, including assembly,
without comments or quote marks. This is a lexical proxy.

| Three-task source | Window and carry | Decoder | Total |
| --- | ---: | ---: | ---: |
| Tide automatic | 208 | 53 | 261 |
| K portable with record helper, assembly line removed | 505 | 70 | 575 |
| K compact recurrence | 201 | 70 | 271 |
| Tide with both locks | 356 | 114 | 470 |
| K with SIMD and XOR requests | 658 | 129 | 787 |

[observed] The K portable build uses the dual source. The
575-token row counts only its portable text. The authored Tide
row includes offsets and words in both lock files. The K row
includes inline machine requests. The evaluator's 50-word K
symbol pin, compilers, generated adapters and test harnesses are
outside the table. One common handwritten Rust caller and the
Tide FFI declarations and wrappers are visible in
[trial.rs](../examples/alternate/trial.rs). The composition
attempt and graph tasks are outside the original thresholds.

[inferred] The factor of two appears against one portable K
formulation. The compact K control almost erases it but costs
more at runtime. The authored three-task total misses the
threshold. More importantly, the tasks do not carry equal
guarantees. Tide avoids the correspondence proof between an
independent scalar definition and the chosen vector computation.
The author expresses pairs directly. K pays for a separate
portable meaning and for checking the requested vector step
against it. The token result cannot establish an architectural
simplification at equal guarantees.

### Build cost

[observed] Single observations on the same machine. Each command
includes process startup. First means a fresh output and experiment
cache with installed tools. Host caches were warm. The third
command changed one return value. Maximum RSS is the largest
Darwin `time -l` reading across those three commands in bytes.
Output is retained files for the first build. See [replay details](../examples/alternate/README.md#replay-against-k).

| Source | First ms | Same ms | Edit ms | Max RSS | Output bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Tide automatic | 126.4 | 111.9 | 104.0 | 34,881,536 | 920 |
| Tide locked | 115.2 | 116.4 | 127.8 | 34,947,072 | 936 |
| K portable | 551.7 | 266.0 | 238.9 | 95,944,704 | 85,950 |
| K authored | 2,291.2 | 3,215.2 | 2,976.9 | 703,856,640 | 115,732 |

[observed] K archives alone were 1,320 and 1,336 bytes. The
authored first build reported 1,872.5 ms of machine proof. Tide
rechecked all three entries in the linked executable in 63.7
and 71.0 ms automatic, 75.9 and 74.8 ms locked. These costs
exclude the common Rust build and final link. Tide emits fewer
artifacts and provides different evidence. No sum of simultaneous
process memory, temporary disk high water or multi-worktree
incremental result was measured.

## Native cost

[observed] [Raw pairs](../examples/alternate/times.csv) cover
15 processes for each of two configurations and two link orders.
The ratio is Tide elapsed divided by the named control in the
same process. Each cell below gives the median and a descriptive
95% interval from 5,000 resamples of process pairs. Each batch
uses the same valid, hot input. Reverse order changes the link
inputs. Both rotate calls. These are full entry calls, including
the adapters. The graph caller is outside the timing.

| Tide and order | Carry / authored K | Carry / Rust NEON | Window / authored K |
| --- | ---: | ---: | ---: |
| Automatic forward | 1.010 [0.997, 1.013] | 1.008 [0.993, 1.015] | 15.57 [12.00, 17.47] |
| Automatic reverse | 1.012 [0.999, 1.019] | 1.011 [0.981, 1.021] | 14.97 [13.19, 17.35] |
| Locked forward | 1.014 [0.972, 1.023] | 0.997 [0.988, 1.024] | 14.45 [12.92, 16.83] |
| Locked reverse | 1.006 [0.992, 1.021] | 1.015 [0.994, 1.022] | 12.77 [12.32, 16.31] |

[observed] On carry, Tide medians were 245–247 ns per 1,024
words per column, rounded to whole ns. K authored medians were
243–247 ns. The identical Rust control's paired medians ranged
from 0.989 to 1.033, with one interval excluding one. Tide took
0.762–0.785 times the safe Rust iterator time and 0.411–0.455
times compact K. The Rust NEON comparison removes this apparent
lead. No parity claim. The 256-byte equal window took Tide
84–103 ns against 6.5–6.7 ns for authored K. Tide used a scalar
byte loop. K's generated C delegates the comparison to `memcmp`.
The measured cost includes that library. The K instruction
comparison does not cover it.

[observed] The carry input and output columns occupy 32,768
bytes together. The two window buffers occupy 512 bytes. They
are caller storage. Neither loop requests heap storage. Tide's
two entry bodies have zero local stack and occupy 152 and 96
bytes for carry and window respectively. K's authored bodies
occupy 200 and 108 bytes. Its wrapper passes the return address
of a result slot on the stack for carry. The window uses a
32-byte frame around the call. These are static observations.
The test does not measure stack or allocations inside the system
library, the surrounding application or the OS.

## Decision

[inferred] **Keep the clean-slate line independent.** Tide makes
a useful design possible. A person can give a loop a concise
meaning, take control of a block, inspect its cost, then drop
the schedule. The same decision to preserve *all* physical state
makes an unwanted register difficult to change. The current
language cannot yet express a normal caller with two editable
callees or carry the full graph solver through allocation.
Neither the earlier checker trial nor this one decides the
value of starting over.

[inferred] The next experiment should start with the refused
caller, x9 request and full solver as the first three tests.
Give a fresh designer freedom to discard Tide's direct placement
as well as K's representations. Require an independently
executable meaning, explicit scratch and resource cleanup on
each exit, preservation of live values through calls and an
unchanged consumer. One candidate is to specify which *values*
must survive a boundary and let an author choose their locations.
Test it by exchanging two return destinations with the same
types and moving a self-edge read across an edit. A different
candidate could avoid machine blocks entirely. The evidence
justifies a broader architecture trial. It gives no basis for
replacing K or shipping Rust.

## Independent follow-up

[observed] [Five starts](0049.000-five-starts.research.md)
puts the previous refusals in the public requirements for all five
teams. The Tide submission above remains frozen.
