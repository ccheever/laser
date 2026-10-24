Only synchronous code with at most the trap effect can enter fragment-v1.

Move allocation, I/O, async work and capability setup into the host wrapper.
For example, allocate token buffers before calling the entry, then pass them
as borrows and assign their existing scalar fields inside the entry.

[observed] `showcase/FRAGMENT.md` §§2, 4 require checking the entire static call
closure, including unreachable branches. Hiding an effect behind `if false`
does not make the closure admissible.

Related: `E_FRAGMENT_TYPE`, `E_FRAGMENT_CALL`.
