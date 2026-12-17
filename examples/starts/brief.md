# Independent language and compiler trial, 2026-12-17

Build a real, usable language and native compiler to explore a better
systems programming foundation. Choose all internal designs freely.
No compatibility obligations. No reference sources, previous designs,
other entrants, external research, remote tools, agents, network or
dependencies beyond installed tools. Work only in the supplied scratch
directory on this Darwin Arm64 host. No git or installations. Keep each
source file below 1,500 lines. No generated artifacts in the submission.

## What success means

1. A person or agent can read, write, change and test ordinary reusable
   programs. Demonstrate real abstraction. Explain types, storage, failure,
   termination and arithmetic. Reject unknown operations. Test bad inputs.
2. A caller can safely lend, subdivide and recover access on every exit.
   No edit may overlap any other argument, reads can overlap. Reject an
   actual pair of conflicting edits within a program. Preserve partial
   results. Distinguish checked obligations from host promises.
3. An expert can control representation, memory traffic, locations,
   instruction choice and ordering, including flags, SIMD, branches and
   exact encodings, without rewriting callers. Specifically demand x9 as
   the running decoded word across iterations of unfold. Refuse a demand
   that cannot be satisfied. Try two schedules or strategies for one
   meaning. Show the real instructions, including the cost of transitions.
4. Inspect the actual linked code. Distinguish byte identity, source
   correspondence, safety and tested outcomes. Explain what is trusted
   and how stale evidence, a different destination or an incorrect
   instruction is refused. Never execute corrupted code. Keep verification,
   compilation and disk costs low. Aspire to beat optimized Rust.
5. Generality matters more than cleverness on a single task. A new author
   will attempt an undisclosed program with the frozen compiler after
   all designers finish. Document the language and how to use it. State
   what you think Laser K fundamentally gets wrong based only on the
   failed behaviors below. Mark conjecture. Include negative examples,
   costs, false starts and limitations.

Independent evaluation compares behavior first, then ownership, transfer,
control and evidence, source and trusted complexity, build and storage
costs, and native time against frozen K, Rust and expert assembly. Missing
features stay visible. No single score. One wrong answer or false
certificate disqualifies that build from timing. No production switch.

## Lessons from previous trials

A dynamic operand silently became empty. Two backends could agree about
the same wrong translation. A helper lost a caller's bound. A loop with
permission used a count as an address. Equal types on two return paths
hid different live state. Moving a read across an edit changed the answer.
A harmless instruction between comparison and branch frustrated checking.
A register could be pinned but changing it across a boundary was refused.
A function compiled in isolation but could not be called from another.
A real solver ran out of registers with six buffers and nested loops.
One slow scalar loop dominated a fast build. Beating original Rust lost
its significance against independently tuned Rust. Do not assume a
specific remedy for any of these.

## Common interface

Use installed Python 3 as the following command interface only. Language,
implementation technology, internal syntax and tools are open. No setup.
From your directory, 'python3 -B build.py public.src /absolute/path/out.o'
must compile a text file of genuine user programs into a self-contained
relocatable Mach-O object, linkable by clang with an ordinary C driver.
Also accept arbitrary other input and output paths. No entry-name
special cases, algorithm recognizers, hardcoded workloads, canned output
or host implementations of user algorithms. The only public symbols
required are below. No main. Standard runtime functions are fine if
disclosed. No allocator, system calls, interpreter or unbounded stack
in these functions. Build invalid input to a fresh path with nonzero
exit and a useful diagnostic. Supply 'python3 -B check.py public.src
/absolute/path/linked-executable' for an unstripped clang-linked program.
A checker must fail closed on unsupported inputs. State exactly what
it verifies. Supply a self-contained local test, a short README.md and
the source of the compiler, examples and tests. Run native tests yourself.
Keep all temporary output outside the submitted files.

Ordinary C ABI, little endian. Each buffer argument consists of its pointer
followed by a uint32_t element count, including zero. Assume live,
initialized, non-null naturally aligned storage for the duration of the
call, disjoint edits supplied by the host. Arguments in listed order.
All entries return uint64_t. No additional scratch arguments.

## Public programs

* 'carry(defs, uses, incoming, after)' takes four u64 buffers. Only the last
  two are editable. Require equal counts divisible by four, otherwise
  return 0 without edits. Start four independent u64 carries at zero.
  Visit rows of four words from last to first. For each lane let
  m = its carry AND (bitwise complement of defs[i]), write after[i] = m,
  then carry = m OR uses[i] and incoming[i] = carry. Return 1 even for
  empty input. Dirty outputs are legal.
* 'unfold(data)' takes one editable u64 buffer. The seed at index zero
  stays unchanged. For i from 1 through the last index return 0 before a
  zero input word, leaving that word and suffix unchanged. Otherwise set
  data[i] to itself XOR the already decoded data[i-1]. A zero result is
  legal. Preserve previous edits. Return 1 on success including lengths
  zero and one.
* 'compose(src, incoming, after)' takes three u64 buffers with the last
  two editable. If src is empty return 2. Lend the first and last n words
  of src (n = src count minus one) as defs and uses to carry with the
  two edits. If carry fails return 2. Else unfold incoming and return its
  status. Preserve both outputs. Compose actual definitions, no copying
  the bodies into the caller. Present a negative version passing the
  same edit twice, as bad.src.
* 'solve' below is the full-scale test. Prioritize a real compiler and
  correct native code even if some controls remain open. If an entry is
  unsupported, omit it from public.src and retain the refused attempt.

Graph geometry for solve consists of four-word graph rows. At word
index i the row contains two ordinary successor word offsets and the
half-open interval [start, stop) of word indices into edges. Intervals
partition edges in order with no gaps or overlaps, endpoints even,
including the final endpoint. Each pair of edge words is a target
word offset and a register. Empty graph requires empty edges.

* 'solve(graph: read32, edges: read32, defs: read64, uses: read64,
   incoming: edit64, after: edit64, limit: u64)' computes liveness.
   Before any edit return UINT64_MAX on malformed geometry, limit
   UINT64_MAX, a count in the four u64 columns different from the graph
   word count, a nonzero starting edit word, or invalid targets. Valid
   targets are multiples of four strictly below the graph word count.
   A successor of UINT32_MAX means absent and is valid for either of
   the two ordinary successors only.

   For at most limit passes visit graph rows in descending order.
   Before changing a row, OR the 256-bit incoming rows of the ordinary
   successors, then clear the bits in the defs row. Into that result OR
   each edge target's incoming row after clearing its specified bit
   (register 0..255, little endian, ignore register numbers outside
   the range, preserve all other bits). Write this result to after
   and the same result OR uses to incoming. Read the latest available
   data including earlier edits in this pass. A self edge reads the
   row before the current update. Return the 1-based count at the first
   pass with neither column changed. Return 0 on exhaustion retaining
   all edits, including for limit zero. Empty graph follows the same rule.
