# Changing a machine schedule under one return contract

[LLP 0049.017.014](../../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts)
development trial. Use the published [O5 scanner and Ibex3 VM](../README.md).
The author has seen the algorithm, assembly and existing proofs. This
is a transfer exercise. It cannot count as an independent discovery,
a frozen challenge win or evidence that either language should replace Rust.

## Plan before timing

1. Hold the compiler, instruction semantics, loop invariant, caller,
   memory representation and suffix contract fixed. Reproduce all 117
   scanner words with an ordinary K program at build time. Require a
   byte-identical executable text section including both callers at
   both placements. Keep this exact reproduction as the control.
2. Change scratch registers and scheduling in K. Delay scalar transfers
   in `late`. In `serial` also delay narrowing and reuse one vector.
   Demand the same public contract and the same executable text outside
   the scanner. Recheck each linked body before timing. An edit that
   changes the chosen quarter or clobbers a preserved register must fail
   even if the body identity check is bypassed in the model test.
3. Differentially check the prefix and both adapters, including short,
   malformed and unaligned inputs. Check integrated results, errors,
   cursors and VM charges. Preserve all 13 common corpora. Add valid
   strings with one escape at offset 16, 32, 48 or 64 in a 144-byte
   payload to drive each quarter of the first wide hit.
4. Use 21 paired groups per placement, seed 26057, with the existing
   randomized Ibex driver. Compare each variation with exact. The
   main contrast is offset 16, where either rewrite saves work.
   Offset 64 tests the cost of longer dependencies. Use plain4096,
   latin1 and repeated as cross-checks. Compare exact to O5, shipping,
   matched scalar and tuned Rust and the existing assembly control.
   Include ordinary scalar K. Report paired median time ratios,
   percentile intervals, resident bytes and the repeat control.
   These are exploratory estimates. Require a repeatable improvement
   beyond noise without a material regression to prefer a new schedule.

## Panel revision before any timing

[Astra](../../../../llp/reviews/0049-stages260.astra.md) asked us to
separate renaming from scheduling. Include `rename`, the original with
the same register changes as `late` and `serial`. Compare each against
`rename` too. [Neon](../../../../llp/reviews/0049-stages260.neon.md)
challenged the hard-coded dispatch address and branch polarity.
Include `split`, a shorter version using inverted tests and two
noncontiguous blocks. Demand an unchanged executable text section
outside a fixed 117-word slot. Pad the three unused words and check
the padding separately. Branch choices and addresses come from
fetched words. [Fable](../../../../llp/reviews/0049-stages260.fable.md)
flagged the training effect of fixed positions. Include `mixed64`,
an array of 64 strings with balanced shuffled quarters, as a second
primary contrast. This is a repeated permutation. It does not ensure
unpredictable branches.

Require both primary intervals below 1 by more than the larger of
2% and either control’s interval deviation from 1 at both placements
to credit a win. Also require the upper endpoints on the cross-checks
to stay within 2% of exact. No adoption on a noisy tie. An assembly
schedule shared with Rust measures the choice of instructions and
adapter. It cannot establish a K compiler advantage.

## What changed

[observed] [scanner.lsrk](scanner.lsrk) is a build-time program
written in ordinary K. Its first 239 lines are the writer and a small
set of Arm64 instruction constructors. The client uses loops,
`edit`, named registers and forward and backward labels. K chooses
all instruction words, including branch displacements. The writer
uses 128 words of output, 128 references and 32 label slots in a
fixed record. Empty output and failure both return zero. The
[host](emit.c) accepts only the requested sizes and checks sentinel
words over capacities 0 through 128 including a refused mode.
[Writer regressions](cases.txt) cover undefined, duplicate, zero,
out-of-range and one-past labels, bad operands, unsupported and
prefilled relocations, full capacity and overflow. Both extremes
of a 127-word displacement are [checked](cases.c).

[observed] The pinned K build approved 289 of 289 CheckIR sites
for the emitter, with no residual checks. It checks `no_alloc`
for `render`. This says nothing about the intended instruction
semantics. A generator can emit the wrong program with every array
access in bounds. The C host emits static data, Python packages
the words with `.inst` and Clang and Cargo produce a private VM.
The generator, assembler and packaging are outside the proof.
There is no runtime code generation, change to K compiler sources
or new public machine entry. In particular this bypasses the
restricted instruction vocabulary of
[the public inspector](../../../../crates/laser-pilot/src/region/entry/inspect.rs).
A request for a checked public implementation still cannot select
this function.

[observed] [Live extraction](trial.py) checked all ten final bodies,
two direct call sites per image and identical executable text outside
the slot against the original at the same placement. The exact arm
reproduced the complete `__text` section in each layout. No claim
about equality of data sections or entire files. The assembler pads
`split` with three NOPs that are checked separately and absent
from the proof input. The proof must reach a modeled return without
falling into that padding.

| K choice | Change at the wide hit | Entry word | Words |
| --- | --- | ---: | ---: |
| exact | Original mask schedule and X3–X6 | 105 | 117 |
| rename | Original schedule with X3 and X10–X12 | 105 | 117 |
| late | Move each scalar mask just before use | 105 | 117 |
| serial | Narrow into V7 and move one at a time | 105 | 117 |
| split | X3 for all masks, inverted tests, cold half after the short scanner | 79 | 114 |

## What the proof can reuse

[observed] The previous proof described the exact intermediate
scratch state. [Switch](../Switch.lean) instead checks the PC, saved
registers, result and ordered read log **at return**. Its straight
segment equation quantifies over registers, vector state, memory
and remaining fuel. Lean infers the actual state transformation
from the fetched words. A branch splits the obligation, including
the case where swapping successors inverts the guard. A path must
return within 20 modeled steps for every starting state. It cannot
fail a grant check and silently disappear.

[observed] [Quad](../Quad.lean) requires a dispatch entry justified
by the branch at word 55. The dispatch picks the first nonzero mask
or defaults to the last quarter. [Ordered](../Ordered.lean) uses
the incoming nonempty-hit fact to justify that last choice. The
[proof generator](../schedules.py) follows successive `CBZ` or
`CBNZ` tests and suggests straight segments. Every equation is
checked by Lean. It knows how to follow this ordered chain with
straight hit exits. It does not construct a proof for an arbitrary
graph. Words 28–60, the quarter order, mask interpretation and
execution allowance are still specific to this example. A return
projection can drop scratch registers. An internal join must
preserve every value its continuation can observe.

[observed] The same proof covers all five schedules, including
two caller slices at two placements each. See the
[full assumptions](../schedules.md#evidence-by-boundary).
The linked-word model requires immutable initialized readable
storage with a nonwrapping end, the calling convention and the
specified VM entry state. It checks the chosen instruction
semantics, successful loads, exact byte order and permitted
lookahead through the caller sign test. The machine proof stops
there. [Bridge](../Bridge.lean) still needs correct suffix behavior
from Rust. VM ownership, Rust compilation, hardware conformance,
physical memory traffic and parser correctness remain outside it.

[observed] [Counterexamples](witness.py) change the proof input
only. Lean proves a negation of the dispatch law on a concrete
state for a wrong branch destination, stale vector, reversed
guard and two register clobbers. X19 and Q8 change together with
all their uses. Each witness shows the changed saved register. X17 and Q23 instead satisfy the universal
linked block law. An earlier experiment waiting for an attempted
proof to fail hit a heartbeat limit. A timeout is inconclusive.
The replacement uses kernel reduction on the witness and requires
a successful proof of the negation.

## Integrated evidence

[observed] The two Rust call sites in the archived Ibex3 parser
scan after the opening quote and after an escape. Each `hit` case
has 145 bytes after the opening quote including the closing quote.
The initial 16-byte probe is clean. The first 64-byte read therefore
sees the escape at byte 0, 16, 32 or 48 of that read. This follows
from the [constructed inputs](bench.py) and the proven search order.
There are no branch counters in the timed parser.

[observed] For **each** of the five bodies, 4,731,009 inputs matched
a bytewise position oracle, the two Rust continuations and shipping
Rust. The test also directly checked the returned index before either
continuation. It includes all byte pairs, all 16 alignments over
selected widths, high bytes before and after delimiters, malformed
sequences and long high-byte suffixes. At both placements all 12
entries including a duplicate matched all 18 [VM cases](results/answers.json)
on values or errors and cursors. The [9,072 timed observations](results/timings.csv)
from 504 processes agreed on success counts, before/after VM charges
and collection counts. The input allocation, VM JSON builtin and
adapters are included. Formatting and the cursor oracle are separate.

[observed] The [paired ratios](results/ratios.csv) use median time
ratios over 21 groups per layout, 10,000 paired bootstrap draws
and unadjusted 95% intervals. Values below 1 favor the numerator.
The machine was shared with other work. A/A measures both shipping
against its own repeat and exact against the identical O5 text.

| Contrast | hit16 A | hit16 B | mixed64 A | mixed64 B |
| --- | --- | --- | --- | --- |
| exact / O5 | 1.036 [.959, 1.077] | 1.005 [.939, 1.024] | 1.048 [.924, 1.117] | 1.000 [.861, 1.069] |
| rename / exact | .977 [.910, 1.031] | 1.001 [.979, 1.047] | 1.031 [.872, 1.092] | 1.006 [.932, 1.105] |
| late / rename | .998 [.959, 1.047] | .986 [.970, 1.009] | .948 [.911, 1.041] | 1.028 [.984, 1.101] |
| serial / rename | 1.033 [1.005, 1.142] | .995 [.970, 1.072] | .966 [.927, 1.084] | .936 [.916, 1.013] |
| serial / exact | 1.019 [.979, 1.061] | 1.002 [.957, 1.068] | .967 [.855, 1.048] | .963 [.908, .989] |
| split / exact | .989 [.909, 1.027] | .991 [.946, 1.046] | .981 [.891, 1.058] | .960 [.929, 1.065] |
| Noise threshold | 12.50% | 12.76% | 11.66% | 13.85% |

[observed] The most tempting result, `serial` on mixed64 B,
falls well inside the duplicate variation. On hit64 the median
ratios of late, serial and split to exact ranged from .983 to
1.011. None of the new schedules met the decision rule.

| Exact divided by | plain4096 A | plain4096 B | repeated A | repeated B |
| --- | --- | --- | --- | --- |
| Shipping Rust | .897 [.857, .942] | .965 [.919, 1.011] | 1.131 [1.047, 1.200] | 1.050 [1.012, 1.097] |
| Scalar Rust | .244 [.219, .255] | .245 [.225, .260] | .940 [.915, 1.010] | .859 [.841, .892] |
| Tuned Rust | .944 [.892, 1.005] | .978 [.958, 1.011] | .737 [.663, .787] | .795 [.696, .827] |
| Assembly control | .997 [.938, 1.012] | .955 [.836, 1.025] | .759 [.712, .834] | .741 [.716, .776] |

[observed] On Latin-1 exact / shipping was 1.016 [.975, 1.077]
and 1.019 [.965, 1.117]. On plain4096 portable scalar K / shipping
was 3.789 [3.467, 4.073] and 3.925 [3.762, 4.209]. The corresponding
K / matched scalar Rust ratios were .973 [.911, 1.040] and
.982 [.925, 1.000]. The scalar controls match **each other**.
The assembly control and tuned Rust use the O4 bridge. The Rust
adapter calling O5 uses the exact same search and boundary as
the reproduction. The shipping parser has its own inlining and
suffix behavior. Repeated escapes favor shipping over exact even
as exact beats tuned Rust. Do not infer a language ordering,
a scalar compiler fix or an explanation of this reversal.

[observed] Median peak resident bytes over 42 processes per arm
were 9,011,200 exact and tuned, 9,052,160 late, 9,019,392 serial,
9,191,424 rename, 9,035,776 split, 9,060,352 O5, 9,068,544 expert,
9,027,584 shipping, 9,076,736 repeat, 9,158,656 portable K and
9,125,888 scalar Rust. Whole-process RSS varies even for duplicates.
The implementation keeps the same input slice and caller storage.
The generator runs only at build time.

## Rebuild and editing cost

[observed] The original VM builds used earlier revisions of the
writer. The final writer tightened its relocation checks and
reproduced every word. A separate [rebuild](repeat/build.json)
with that writer produced ten different whole-file hashes. In
each pair all bytes between offset 2,112 (end of load commands)
and 2,621,440 (start of `__LINKEDIT`) matched. File headers,
including UUIDs, and link metadata differed. The live checks
required both direct call sites, the same executable text and
fresh proofs before timing. Fixture replay pins both records
and requires identical scanner and caller proof inputs.

[observed] The [second run](repeat/timings.csv) repeated the seed,
protocol, bindings and correctness checks. Its 9,072 observations
matched all 18 VM answers and charges within the run. The
[recalculated ratios](repeat/ratios.csv) give `serial` / exact
on mixed64 B as 1.072 [.944, 1.253]. The apparent gain in the first
run did not repeat. The second run’s primary noise thresholds were
14–19%. On repeated, exact / shipping was .993 [.977, 1.042] and
1.006 [.970, 1.170]. The loss to shipping is uncertain too.
Exact / tuned was .738 [.675, .820] and .759 [.661, .802].
Median process peaks ranged from 9,150,464 to 9,265,152 bytes.
These are repeats on one busy host and one processor type.

[observed] The writer and scanner are 458 K lines together.
The second build reported 82 ms for K and 381 ms through C host
compilation and emission with a warm cache. This excludes Cargo
and linked verification. Single dispatch proof checks with compiled
imports took 3.67 and 3.92 seconds for successful register changes.
The five counterexamples took .48–.69 seconds each including
process startup. The first combined six-image replay took
229 seconds. Partitioning by image and using up to three Lean
processes brought the ten-image replay before the extra edit
checks to 145 seconds. Different loads and test sets preclude a
speedup estimate. Neither a proof cache hit nor a human editing
time was measured.

## Review and disposition

[observed] The initial design panel and the revision above changed
both the candidates and the tests. In code review,
[Astra](../../../../llp/reviews/0049-blocks260.astra.md) identified
an unpinned compiler and a possible substitution of an image and
its route checksum together. [Neon](../../../../llp/reviews/0049-blocks260.neon.md)
also found that the first statistics script used only the shipping
repeat for noise. The writer now checks compiler and checker
identities. Replay separately checks the frozen image and timing
records and refuses a substituted identity with a recomputed
route checksum. Recomputing the first run changed the noise column
alone. Both controls now contribute regardless of row order.
The follow-up by [Astra](../../../../llp/reviews/0049-proofs260.astra.md)
and [Neon](../../../../llp/reviews/0049-proofs260.neon.md)
led to separate replay instructions, successful-return witnesses
and a second build and timing run. The final witnesses require
each incorrect program to return, bind the dispatch entry to the
incoming edge and check the two clobber examples for the right
result in all four quarters.

[inferred] **Keep** the return law, kernel witnesses and static
K example as research artifacts. The five cases expose different
failure modes even without a speed win. Keep the controls as
fixtures. Do not promote the writer into the public language.
[Neon](../../../../llp/reviews/0049-choice260.neon.md) proposed
retaining just the laws. The short writer is worth retaining
because it makes exact author choices reproducible, while the
link check prevents credit for the wrong artifact.

[inferred] **Revise** the next transfer test.
[Astra](../../../../llp/reviews/0049-choice260.astra.md) pointed out
that an internal join may read a discarded register or flag.
Test a shared continuation reached from two different register
assignments in a different application. Give it an explicit live
state relation, a read history and a decreasing budget. Compare a
small graph proof with direct library lemmas, including the cost
of changing just one predecessor. A new trusted checker rule or a
lost read obligation is a failure. Keep the public compiler frozen
until this mechanism transfers.

[inferred] **Withdraw** the performance recommendation.
[Fable](../../../../llp/reviews/0049-choice260.fable.md) noted
that even a duplicate could fail the 2% cross-check criterion.
That makes this run inconclusive about small effects. It supplies
no evidence of parity or of no effect. A tighter comparison needs
a quieter machine and a matched suffix and calling convention.
Keep Rust in production.

## Reproduce

The proof and timing replays are separate. From this directory
with Python 3.9+ and Lean 4.36.0, replay the stored machine proofs
with `python3 -B trial.py`. The two runs have separate file
identities. The script requires identical proof inputs across
them, including addresses, words and caller slices. Passing the
original or repeated private archive directory also re-extracts
those inputs on Darwin. Fixture replay does not inspect a live VM.

The [internal boundary trial](../internal.md) strengthened the caller
proof between CMP and the branch. Current replay includes these checks.

For timing replay use the pinned archives in the [common
instructions](../README.md#reproduce). Run from this directory.

```sh
scratch=$(mktemp -d)
python3 -B ../compare.py "$scratch" --sources "$O4" "$O5"
python3 -B bench.py "$scratch" --replay
```

This checks both image records, schedules, charges, counts,
[answers](results/answers.json) and recalculated estimates. It
does not run Lean or retime the VMs.

For a fresh Darwin Arm64 build use the same machine and tools.
[The freeze](results/frozen.json) identifies the actual compiler,
checker, writer, host, tests, original records and raw data by
SHA-256. The private build below uses the common frozen controls.
Tool versions or layout changes can break their pins. Each path
should be absolute. The last command takes a few minutes.

```sh
work=$(mktemp -d)
export LASER_CACHE_DIR="$work/cache"
export LASER_LEAN_CHECK
python3 -B ../compare.py "$work" --init "$O4" "$O5" "$IBEX" "$LASER"
python3 -B ../compare.py "$work" --build
python3 -B ../placement.py "$work" --build
python3 -B prepare.py "$LASER" "$work/writer" "$work"
python3 -B bench.py "$work" --measure
```

For just the writer and operand controls, omit the final archive
argument to `prepare.py`. Each build requires a new output directory.
The VM rebuild keeps the original Rust parser, except for the two
scanner call sites and the private module import. The staged controls
run the published O5 adapter with an additional direct prefix check
outside the timed binary.
