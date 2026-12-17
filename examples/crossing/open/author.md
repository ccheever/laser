# Author report

Created four standalone sources exporting `braid(edit64) -> u64`, whose
documented C ABI is `uint64_t braid(uint64_t *, uint32_t)`.
Compiled plain.src first, then placed.src, swapped.src and conflict.src using
`python3 -B build.py NAME.src "$PWD/probe.o"`.

Diagnostics, in that order:

```text
plain.src: exit 0
built probe.o
placed.src: exit 0
built probe.o
swapped.src: exit 0
built probe.o
conflict.src: exit 1
error: conflicting register demand
```

The algorithm uses only scalar locals and the supplied buffer. The length guard
precedes both seed reads; iteration starts at 2. A zero word returns before any
update for that word. XOR precedes wrapping addition and the store. Seeds are
never overwritten. By source inspection, the example writes 9 and 15 and then
returns 0. No native code was run and no behavioral test was performed.

The placed version pins a to x9 and b to x12 for their enclosing lifetimes;
the swapped version changes only those two placement annotations. The rejected
conflict version is retained unchanged. These are variable-level requests for
loop-carried values, not register preferences or constraints on one instruction.
README promises materialization at initialization, assignments and loop heads,
and permits expression temporaries. Thus the documented contract covers both
values at loop boundaries; it does not establish uninterrupted physical
residency at every intervening instruction. I did not inspect generated code.

As a new user, the checked buffer API, wrapping arithmetic and placement syntax
were sufficient and straightforward for these requests. The conflict diagnostic
would be more useful with the register, variable names and source locations.
No missing syntax blocked this task; a stronger continuous-residency guarantee,
if required, is not stated in the available documentation. Only task.md,
README.md and example source programs were read. Removed probe.o only.
