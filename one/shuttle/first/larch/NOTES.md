# Dye Shuttle

`shuttle.rs` holds the three calls of SPEC.md. `sh verify.sh` builds
`shuttle.dylib` from it, checks that very file and its source, and installs it
here only if all checks pass. It takes a few seconds and works from a copy with
just these two files, offline. No results are kept from one run to the next.

## Build and run

```sh
RUSTUP_TOOLCHAIN=1.100.1 rustc --edition=2024 --crate-type=lib --crate-name=shuttle \
    -C panic=abort -C overflow-checks=yes -C debug-assertions=no \
    --emit=obj -C opt-level=3 -C codegen-units=1 -C jump-tables=no -o shuttle.o shuttle.rs
clang -dynamiclib -Wl,-install_name,@rpath/shuttle.dylib -Wl,-exported_symbol,_ds_set \
    -Wl,-exported_symbol,_ds_pull -Wl,-exported_symbol,_ds_dip shuttle.o -o shuttle.dylib
```

These are the commands and options in `verify.sh`, and they give the same file,
byte for byte. `python3 speed.py shuttle.dylib` runs the benchmark. On this
machine (M5 Ultra, busy with other work) bulk runs at about 142% of the C rate
and mixed at 109% to 145%.

Tools: rustc 1.100.1 (LLVM 23.1.5), Kani 0.68.0 (CBMC 6.11.0), Apple clang
21.0.0 with its linker, `nm` and `otool`, `/usr/bin/python3` 3.9.6, on Arm64
macOS 27.3.1. `verify.sh` refuses other versions of rustc and Kani, as it reads
what they print. It stops at the first tool that is missing or fails.

## The program

Everything above the line "C boundary" is the algorithm, in safe Rust without
allocation. `set` and `pull` first check all input and only then write. A tag
is the place of a pair of bytes in the state. `pull` keeps the complement of the
tint while it prints, which saves one of three dependent steps for each byte.

No function relies on what earlier calls left in the state. Any 96 bytes are a
valid `State`, and pots and shuttles are masked where they are an index. So
whatever is shown for one call holds after every history, also after errors
and with calls for other printers in between.

## 1. Memory

*Algorithm: the type system.* `verify.sh` blanks out the items that contain the
word `unsafe` and compiles the rest with `-F unsafe_code`. Safe Rust reaches
only the references it gets and its own locals, does not write through
`&[u8]`, and checks every index. The compiler's MIR of these functions must be
the same as in the whole program.

*Boundary: a rule and a proof.* What is left are the five functions with
`unsafe`. In their MIR the script allows only passing values on, comparing,
branching, reborrowing a reference, calls of functions of the program, and
`from_raw_parts` and `from_raw_parts_mut` for `u8` (and `is_null`). They have
no arithmetic and no access through a raw pointer. So everything rests on the
arguments of the two calls that make slices. Kani proves for every address and
every length from 0 to 2,147,483,647, by symbolic values and without any bound,
that they are not null and exactly the region that the caller lent for that
purpose (p to read, q to write), and that q is lent at most once in a call. For
this it replaces the two functions of core by ones that assert it. These return
empty slices, so the algorithm ends at once under Kani. That loses nothing, as
the script also refuses a boundary that makes a slice after the algorithm has
returned something. `ds_dip` may not make slices at all. The harness also fixes
the types of the three functions, hence the size of the state.

## 2. No panic, abort or trap

This is read off the linked library, so it covers what the compiler made of
the helpers and of core. Every panic in Rust, also for a failed bounds or
overflow check, calls a function of core, and core is not linked. A panic that
the compiler could not rule out is an undefined symbol and the link fails.

The script then follows every instruction that can be reached from the start of
any function. It allows arithmetic, vector instructions, loads and stores (by
the encoding, not by name), direct branches within the function, direct calls
of functions of the library, `nop` and `ret`. Everything else is refused:
`brk`, `udf`, `svc`, indirect jumps, system instructions, code that runs past
the end of a function. No undefined symbol may be left, so nothing in the
system library is called and there is no heap. Sections other than code,
constants and unwind data are refused, so there are no mutable globals and no
initializers. The exports are the three functions and nothing else.

Loads and stores can only fail for a wrong address, see 1, or without stack.
The call graph has to be free of cycles, `sp` moves only by constants, and the
deepest chain of calls has to stay below 4096 bytes. It has 96.

## 3. Every call ends

The script reads the MIR of every function that the three exports can enter.
There each loop, call, operator, macro, closure and destructor is explicit.

* The call graph must have no cycle. Closures count as called by the function
  that makes them. A call is one of a function of the program or on a list of
  functions of core that return. Function pointers are refused, and so are
  implementations of core's traits, as core could call them unseen.
* Each cycle in the control flow must contain a jump that can only be taken
  finitely often before the cycle is left. This is the way for `Some` after
  `next` on an iterator that ends (ranges with an end, slices, chunks, and
  adaptors such as `zip` on them), if the iterator is made outside of the cycle
  and used there only for `next`. Or it is the step of a counter that the cycle
  changes in no other place, by a constant above zero and with an overflow
  check, which by 2 never fails. The rest without these jumps has to pass the
  same test again, which covers nested loops.

| Loop | Rounds at most |
| --- | --- |
| `set`, checking and applying | n / 3 each |
| `pull`, checking and printing | 65,535 descriptors each |
| `print` | length of the strip, over a call at most cap |
| `walk` | hop count, 255 for any byte and 7 in states that occur |
| `dip` | 16 |

## Lines that rely on a manual argument

All are below "C boundary" in `shuttle.rs`. Lifetimes: the references are used
until the call returns. Nothing can keep them, as there are no globals.

* `#[unsafe(no_mangle)]`, three times. SPEC.md gives this library these three
  names, so they do not clash with others in the process.
* `s: &mut State` in the three signatures. A reference is a plain pointer in the
  C ABI. SPEC.md: s has 96 live, initialized, readable and writable bytes in one
  allocation, disjoint from p and q, and one thread makes all calls without
  overlap. Any 96 bytes are a `[[u8; 2]; 48]`, and its alignment is one.
* `core::slice::from_raw_parts(p, n as usize)` in `readable`. SPEC.md: p has n
  live, initialized, readable bytes in one allocation, for n > 0 it is not null,
  and nobody writes to them during the call. n is below 2^31, so it fits `isize`.
* `core::slice::from_raw_parts_mut(q, cap as usize)` in `writable`. The same for
  cap bytes at q, which are writable and disjoint from s and p.

Kani proves which addresses and lengths get there. That the caller's memory is
as SPEC.md says, is the argument by hand. For length zero there is no such call.

## Assumptions

The caller keeps the contract of SPEC.md. The machine, macOS, the tools above
and the core library are correct: rustc keeps the meaning of safe Rust, and
translates and prints MIR faithfully. The functions on the list in `verify.sh`
return. There are 96 bytes of stack. The MIR is made without optimization from
the source that is shipped. The source cannot tell the builds apart, as `cfg`,
`env!`, `include!` and `target_feature` are refused.

Not shown by a tool: that the results are those of SPEC.md. For that there
are tests, see below. Two error returns in the second loop of `pull` cannot be
reached, as the first loop makes the same checks. The compiler does not know
this. Nothing about safety depends on it.

The check fails closed. It can refuse harmless changes: loops that end for
another reason, new functions of core, calls of `memcpy`, or code where the
compiler does not see why an index is in range.

## Tests

`tmp/` has what I used. It is not part of the argument. `compare.py` runs random
and hostile calls on nine interleaved printers against a model in Python made
from SPEC.md, with guard pages around all buffers and p write-protected. `big.py`
compares calls with up to 2^31 - 1 bytes with the benchmark's library.
`mutants.py` runs `verify.sh` on about 160 changed programs. It refuses all
unsafe ones and accepts all harmless ones.
