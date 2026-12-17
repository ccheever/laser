# Author assessment

`plain.src` compiled successfully (exit 0, no diagnostics). It guards short
arrays before reading the seeds, leaves both seeds unchanged, checks each word
for zero before updating either local or writing, and uses wrapping u64 XOR/add.
A source walkthrough of [3, 7, 1, 4, 0, 9] produces [3, 7, 9, 15, 0, 9]
and returns 0. This is reasoning from the reference, not an execution test.

All three placement attempts are preserved as standalone sources with the same
algorithm. `swapped.src` changes only the two register strings from `placed.src`.
Compiler diagnostics (all exit 1):

- placed.src: `relation: braid, line 5: only the x9 pin demand is supported`
- swapped.src: `relation: braid, line 4: only the x9 pin demand is supported`
- conflict.src: `relation: braid, line 5: pin requires a fresh name and exclusive x9`

Exact build commands, statuses and output are in diagnostics.txt.

As a new user, the ordinary loop is straightforward and the short-array and
partial-write semantics are clear. Placement cannot meet this task: the public
language supports only one x9 pin, with assembly constraints at binding and
assignment boundaries. Those boundaries do not establish continuous residency
through a loop. Instruction-specific controls such as eor do not establish it
either. Missing support is two independently assigned registers, a placement-only
swap, and an enforceable loop-residency guarantee. The conflict diagnostic rejects
the duplicate x9 request clearly; the other failures expose the register limit
before any stronger residency claim can be assessed.

No implementation, generated code or tests were read, and no native code was
run. Only compilation was performed. probe.o was removed; rejected sources and
diagnostics were retained.
