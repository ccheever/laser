# A short route through Laser

Read `r/README.md` first, and its chapters when you need them.{ `python3 -B
r/laser.py help WORD` finds the place.} Start with a tiny library and a C or
ctypes smoke call. Next make the errors and unchanged-on-error behavior
work. Write small laws for precedence, zero lengths, overlapping strips,
shared pots and cycles. Get `stops` to find nothing in one complete path
before investing in speed. Keep timing both workloads as you add paths.

**Make the boundary boring.** A `pub fn` is a C function. `u8[]` and
`edit q: u8[]` arrive as a pointer and a `size_t`, and `edit s: u8[96]`
as a pointer. If C has a `uint32_t` there, put a function in C in between
that hands it on. Before your code begins the library looks at them, and stops
at a null with a length above zero, at places that overlap and at more
than 2,147,483,647 elements. An empty piece may be null. All that is left
to justify is that the caller keeps the contract. Move the work into small
functions. A checked access can still stop.

Consider a read-only validation pass and a simple commit pass. Try places
and pieces with `else:`, `for x in xs`, arrays of fixed length and
`xs[i..+4] as u32`. An explicit `else:` is cheap when Clang sees the bound.
A wide accumulator can simplify both overflow proofs and hot loops.
Reserve the wrapping `+%` and `*%` for intentional modular arithmetic.

**Keep the proof close to the build.** `stops FILE` asks the prover about
the file that `build` turns into the library, and every check stays in
what ships. It ends with 0 only if no check in any function can fail, for
every input of every length, every loop and recursion ends, and nobody was
left out. 1 means that something is open, and 2 that the file is refused.
Its last lines say on what the answer stands. Nobody looks into `extern`
functions and `raw` instructions. With `ships no memory` at the start of a
function `build` refuses it if its machine code asks for memory. Inspect
`nm -m` too. Automate the argument and fail on anything unclassified. The
small example does all of that.

For termination, `for` over a list or a range always ends. A `while` needs
something that goes up or down in every turn. Try breaking each claim
yourself. Check the verifier still accepts a rename.

**Spend prover time selectively.** The prover takes each function by itself,
with anything that it may be handed, also a state that no earlier call
leaves behind. It looks through small functions without a loop. Of others
it only knows what they say with `gives`. If it lists what can't happen, say
why with `needs`, `gives` or `keep`, and keep functions small, with one
promise in each line.{ `stops --inputs` shows what breaks a check, and `stops
--within 10` tells what is known after ten seconds.} Answers are remembered.
`ask` runs the laws on many inputs and shrinks a failure to a witness. That
is no proof, but `check` tells which laws are proved for all lengths.

**Measure.** `where FILE` runs its `main` and lists the lines that take the
time. `show FILE NAME` says which checks are left in a loop, and if it has
vectors. Or use `sample PID 3` on a long-running native driver. With
speed.py sample the worker that runs the library. Check disassembly for
redundant checks, copies and missed inlining. Rerun the paired benchmark
after one change at a time. `doubt` makes small mistakes and lists those
that no law notices. Mutants surviving tests and mutants passing a safety
proof answer different questions.
