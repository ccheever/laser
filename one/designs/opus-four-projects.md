# Answer, knowing about the four systems

I know S from twelve small programs and one table, and I haven't seen the four systems. Everything about size below is judgment, not measurement.

## 1. What changes, what stays

**Stays:** one reader, a core one can print, exits written out, one table for the operations on words, checks left in what ships.

**Changes:**
- **The prover moves from the center to the edge.** Most of 2.6 million lines will only ever be checked and run. Blocks stay with today's prover: mine took some 30 times the CPU of a whole build.
- **"A list is a value" is no longer true everywhere.** A collector, drivers and page tables need raw memory. The core gets a marked raw part, about which nothing is proved, and a "proved" names each raw part it stands on.
- **Files get interfaces.** The core of a file may depend only on what other files declare, not on their bodies.
- **The surface can't stay as it is.** It needs functions that own what they bring along, and tables of functions. Loans still can't be kept.

## 2. The missing things

| | in my design | why |
| --- | --- | --- |
| C header, calls both ways | easier | Widths, layout and exits stand in the core, so C and Rust declarations are two more printers |
| one of several implementations | easier | One new kind of call, known by its facts. But each implementation has to be shown to keep them |
| functions that bring values along | easier | The reader makes a record and a plain function, and no other part sees anything new |
| waiting for files and network | easier to build, harder to prove | The reader writes the steps out once, but at each wait what was lent may have changed |
| other threads | harder | Shared memory contradicts "a list is a value". Only handing over owners is easy |
| no operating system | harder | Leaving out the runtime is simple, but device memory and interrupts are all raw part |
| debugger | harder | My core drops names and lines so that they change no key. They need a table beside it, kept right through every step |
| cheap building | easier | A function's core is the key for what is kept. Shown for a few small files only |

## 3. What breaks first at a million lines

**Building,** because there are no interfaces: a name may come from whichever file puts the program together, and a function for many types is only checked where it is used. So one edit can reach everything. My core has the same fault.

**In service, the stop.** A failed check ends the process. In a server with many connections, one wrong index ends all of them. S needs a border, a task whose memory is thrown away whole, before it holds any large part of the server or the UI.

## 4. The order

1. **The core as a witness.** Today's compiler builds everything as before. The new reader reads the same files, its walk runs them, and each difference from the finished program is a mistake in one of the two. What it can't read yet is counted. *Worth having even if we stop here:* it tests today's compiler and changes nothing that ships.
2. **Interfaces and declarations** for C and Rust, both ways, printed from the core. Then replace one real part inside a Rust program. This step decides question 5.
3. **New features only in the core:** functions with values, tables of functions, waiting, the border for stops. Both ways end in C, so old and new functions link together.
4. **C from the core for everything,** once the whole language is in it and no program is slower than my limits in DESIGN.md.
5. **The prover last,** and only after strangers have attacked it for a day without a false "proved". I found two holes in my first half hour.

## 5. Language or Rust?

**Rust with better tools, for the four systems as a whole. I am 75 sure.** The list of what S lacks is mostly a list of what Rust has, and these systems consist largely of just that. Laws, smallest inputs, a list of checks that can fail, and planted mistakes could be built for Rust too, though proofs would be harder there. I would keep S as a small language for parts called from Rust: tables, storage formats, parsers, inner loops. There its proofs pay, and the missing things hardly matter.

**What would change my mind:** one part of 10,000 to 20,000 lines from one of the four, with callbacks, waiting and several implementations. Agents write it once in S and once in Rust with those tools, under the same laws, with the limits fixed before. I would switch if S has at most half the mistakes found afterwards, or costs half as much, at equal speed, and if one edit in 100,000 lines of S runs at least five times sooner than in Rust. If S only wins on small kernels again, I would be 90 sure.
