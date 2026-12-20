# What may a vector loop read?

[LLP 0049.017.014](../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts)
development experiment on the frozen Ibex JSON workload. No production
code or independent entry changed. The [next trial](schedules.md)
extends O5 through the wider loop, return and caller sign test.
The narrower claims here describe the earlier experiment.

[observed] A scanner returning zero at a leading quote can have read
one byte, sixteen, or more. The previous [scalar theorem](RunScan.lean)
fixed an exact byte trace. That contract would reject a single full
load even when the caller grants the entire block. [Window](Window.lean)
now splits this question from the result. For an input `xs` let `need`
be the smaller of its length and the JSON prefix length plus one.
`Licensed a xs extra log` requires a nonwrapping input and a log equal
to visiting a prefix of at most `need + extra` bytes, bounded by the
input length. Every byte counts. Repeated, skipped and reordered visits
are excluded. The log is newest first. Its length counts bytes. It excludes
instruction cost, cache transactions and speculation.

## Claims by implementation

| Frozen images | Coverage for every permitted input in the model | Extra bytes allowed |
| --- | --- | --- |
| K and matched Rust | Entire scalar body, exact packed answer and one output store. The allowance applies to the reads before that store. | 0 |
| O4 mixed | Entry through consecutive full blocks to the first hit or scalar cleanup | 15 |
| O5 delegate | Entry through consecutive full blocks to a hit, tail dispatch or transfer to the wider loop | 15 |

[observed] The vector proofs start **at the leaf** with a live immutable
byte view in the shared little-endian cell memory. They require 16 or
more bytes, fewer than 2³¹, a nonwrapping span and the length in W4
(O4) or X1 (O5). X0 is the base. Unaligned loads must be legal.
All other incoming register contents are arbitrary. [Chunks](Chunks.lean)
specifies five local equations per layout and schedule. Lean reduces the
actual fetched words to those equations. [Glide](Glide.lean) carries
constants, permissions, cursor, summary and exact trace through the loop.
[Traverse](Traverse.lean) proves that a finite instruction budget suffices.
Each modeled load checks the full span before supplying bytes. This
check is in the model and adds no instructions to the images.

[observed] [Limits.exactly](Limits.lean) predicts the precise exit PC,
number of complete bytes passed and number of bytes read. O4 consumes
complete blocks until the first control byte, quote or backslash. High
bytes affect its accumulated ASCII flag. O5 uses signed comparison, so
a high byte is also a trigger. A clean block means something different
in these programs. At a hit, [Digits](Digits.lean) recovers the absolute
first trigger from the prefix length and X11 or X3. O4 also retains the
loaded bytes in Q0 and a summary of preceding blocks in Q19. Earlier
bytes and the unconsumed suffix compose to the mathematical JSON answer.

With a quote at offset 16 and no earlier trigger the O5 cut changes
when the length changes.

| Length | Next instruction, indexed from zero | Prefix passed | Bytes read |
| ---: | --- | ---: | ---: |
| 79 | 74, hit | 16 | 32 |
| 80 | 28, wider loop | 16 | 16 |
| 81 | 28, wider loop | 16 | 16 |

**Boundary.** On 4,096 clean bytes the O5 result covers only the first
16. O4 reaches cleanup after 4,096. Neither proof executes the destination
instruction. Computing the first position in Lean leaves the real
`RBIT`, `CLZ` and subsequent uses to check. Short entries, wider loops,
overlapping tail reads, final ASCII and return values, ABI preservation,
ownership at entry and caller reachability remain open for the vector
entries. No statement licenses repeated reads by the O5 suffix.
The scalar [handoff](handoff.py) separately reaches two caller
observations. It does not verify the VM.

## What can be reused

[observed] The [graph interpreter](Route.lean) supports an optional
single fallthrough instruction. The graph supplies PC, branches and
fuel. Existing policies reject extension steps. A new policy must show
the step commutes with its state translation for [Transport](Transport.lean).
This is an interface for proving an interpretation, with no automatic
guarantee about arbitrary hooks. A hook can model an incorrect ISA or
access an unreported memory source. The concrete [Wide](Wide.lean)
interpretation contains one read operation and checks permission there.
Its full Q registers are authoritative. [Limits.separate](Limits.lean)
excludes legacy D pairs and synthesized D writes here. Mixing this
dialect with a caller using those slots requires an explicit bridge.

[observed] The [mask lemmas](Masks.lean) and four-bit unpacking work
for arbitrary Boolean lanes. The prefix allowance and log composition
rules work without SIMD. Register numbers, branches, trigger rules and
the five equations still depend on each implementation. This trial
extended the interpreter once. It earns no frozen-author credit and adds
no new K syntax, compiler optimization or build authorization.

## Reproduction and checks

From this directory, with Lean 4.36.0 and Python 3, run
`python3 -B chunks.py` for fixture replay. For a live check on Darwin
Arm64 run `python3 -B chunks.py "$work"` against the original
[frozen builds](README.md#reproduce). That command uses `otool` to
locate text, checks image digests, body bytes and caller windows against
the archived records, and runs a separate hardware test. A different
rebuild can fail identity even when it computes the same results.
Extraction, tooling, the instruction definitions and host conditions
remain assumptions.

* Both runs audit 56 named statements for the earlier axiom allowlist
  and require a deliberately unproved statement to fail that audit.
  There are 18 [local examples](ChunkChecks.lean), five schedule
  examples and 50 generated executable guards. A guard is a test.
* Per vector image, 4,680 single-byte cases vary the changed position
  through one past the last valid index. Another 192 cases cover
  multiple triggers, exact traces, budgets one instruction short,
  grants one byte short and every alignment. A 24-byte grant on a
  32-byte input permits the first block only. A separate stopped run
  captures its trace before refusal. Failure itself returns no log.
  The 32-byte check at `2^64 - 33` reaches the tail. The next base is refused because
  the exclusive end must itself fit in 64 bits.
* Across the four images, 22 altered instructions produce a wrong
  observation at a reached cut and six fail to reach an accepted cut.
  Four width mutations preserve the full mask for a quote in lane eight
  while changing the branch outcome. Mutations run in the interpreter
  only. Twelve altered body or address fixtures also fail their pins.
* A register grid runs each linked schedule in the model on 4,224
  vectors per image, comparing the entire 64-bit mask. On Arm64,
  [lanes.c](lanes.c) computes both masks with a different register
  assignment. It crosses every byte in every lane with all 16
  alignments, including eight additional patterns per lane for clean,
  isolated, adjacent and all-trigger inputs. This yields 67,584 pairs.
  A separate scalar calculation and the Lean arithmetic supply the
  comparisons. This exercises hardware
  in isolation. The executable guards do not run inside the native VM.

## Review and decision

[observed] Independent code review proceeded in four rounds.

1. [Astra](../../../llp/reviews/0049-blocks258.astra.md) and
   [Neon](../../../llp/reviews/0049-blocks258.neon.md) challenged
   retrospective permission, missing Q0 at a hit and performance
   attribution. I added the pre-load check, carried Q0 and split the
   mutation outcomes. The scalar result covers specific caller paths.
   I do not adopt the characterization of whole-program verification.
2. [Astra](../../../llp/reviews/0049-blocks258r.astra.md) found that
   the earlier postcondition admitted an impossible immediate exit on
   80 clean bytes. [Neon](../../../llp/reviews/0049-blocks258r.neon.md)
   questioned the split vector state. I proved the exact schedule
   and exclusion of both legacy D forms, added the second-read
   refusal and compared complete mask registers to the lane model.
3. [Astra](../../../llp/reviews/0049-blocks258s.astra.md) and
   [Neon](../../../llp/reviews/0049-blocks258s.neon.md) saw a draft
   with stale guard and hardware row counts. My live run failed at the
   row assertion. I fixed both counts and reran both modes. The first
   grid forced high bytes elsewhere in the block. I added eight
   patterns per lane and ran at the maximum granted address and its
   first refused neighbor.
4. [Astra](../../../llp/reviews/0049-blocks258t.astra.md) and
   [Neon](../../../llp/reviews/0049-blocks258t.neon.md) found no
   blocker for this scope. After review I added the branch-width
   controls for both layouts and schedules, and included ReplayLeaf
   in the fresh dependency build. [Packet regressions](tally/producer.py)
   run separately. Portable fixture replay still needs no Arm64 CPU.

[observed] Editing just the generated A equations and theorem with
dependencies built, I changed the 34 constant to 35 in the setup
instruction and restored it five times per image. Fresh Lean 4.36.0
processes used `-j2 -M1500 -DwarningAsError=true` during other replays.
The changed instruction occurs in `Launch`. Wall times in seconds follow.

| Body | Reject | Accept |
| --- | --- | --- |
| O4 | .90, .65, .62, .48, .53 | .85, .58, .78, .55, .54 |
| O5 | .55, .46, .53, .48, .51 | .58, .60, .45, .51, .51 |

Peak RSS samples from `/usr/bin/time -l` ranged from 427,917,312 to
435,503,104 bytes. These development measurements predate the final
schedule and test revisions. They omit author time, dependency builds,
hardware checks, and the regression grid.

[observed] Both final commands passed, including the width controls.
With fresh dependency builds and both commands running concurrently,
the live check took 57.53 seconds and fixture replay took 56.61.
Peak resident sizes reported for the two commands by `/usr/bin/time -l`
were 1,019,150,336 and 1,108,934,656 bytes respectively. These are
single observations of proof and test costs.

[observed] The unchanged native [Ibex driver](results/answers.json)
reproduced the answers, errors and cursors of 13 VMs on 13 inputs.
The [scanner comparison](results/cases.json) reproduced 4,731,009
cases per arm, including repeated inputs. The four linked packet
images passed 58 statements and 114 controls apiece. The two native
packet builds matched the oracle and five Rust implementations on
540,174 cases each.

[inferred] **Keep** the grant, exact exits, counters and individual
instruction interpretations. **Revise** the approach to transferring
them. A width, a predicate and a prefix summary should suffice to use
one traversal law, with distinct schedule proofs for each lowering.
A reusable policy also needs an explicit account of unauthorized
accesses and a single view of partial registers at call boundaries.
**Withdraw** any inference from these cuts to a verified runtime win.
The [prior comparison](results/placement/ratios.csv) on plain4096
still puts scalar K at 3.83–3.93 times shipping Rust. Both matched
scalar intervals include one. O5 includes an uncovered wider path
and Rust fallback. No timing identifies which covered instructions
cause an advantage. Keep shipping Rust.
