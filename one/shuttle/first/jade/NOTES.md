# Dye Shuttle in Rust

`shuttle.rs` is the whole library. `verify.sh` builds it, shows the three
properties and then puts `shuttle.dylib` in place.

## Build, run, check

In this folder, on Arm64 macOS (`rust-toolchain.toml` selects Rust 1.100.1):

```sh
rustc --edition=2024 --crate-type=lib --crate-name=shuttle --emit=obj \
    -C opt-level=3 -C llvm-args=-unroll-runtime=false -C codegen-units=1 \
    -C overflow-checks=yes -C debug-assertions=no -C panic=abort \
    -C jump-tables=no shuttle.rs -o shuttle.o &&
clang -dynamiclib -arch arm64 -Wl,-install_name,@rpath/shuttle.dylib \
    shuttle.o -o shuttle.dylib
```

`sh verify.sh` runs these same two commands, and the result is the same file
byte for byte. It takes about 15 seconds, needs no network and leaves nothing
else behind. `python3 speed.py shuttle.dylib` times the library: about 130% of
the C rate for bulk and 110% to 170% for mixed on the busy M5 Ultra used here.

Two things are there for speed only. Short strips are common, so LLVM may not
unroll loops whose length it doesn't know. And `black_box(1)` in `print` keeps
LLVM from adding the 1 last, so that a byte waits for two instructions and not
for three.

## What is shown, and how

Nothing here depends on the history of a printer. Each step holds for any
content of the 96 bytes, so it holds for all reachable states, after errors
too, and for calls on several printers in any order.

### 1. Memory

**The algorithm** is safe Rust. It can only reach its own frame, constants and
what the references given to it cover, and rustc's type and borrow checks
refuse anything else. `verify.sh` has rustc list every piece of unsafe code
(`-F unsafe_code`, after macros are expanded). It accepts `unsafe` blocks only
in the three exports, or in helpers of theirs that take no reference and that
the algorithm doesn't use. Unsafe traits, imports, linker attributes and
so on are refused everywhere. The `forbid` in the source is for readers.

**The references** come from the exports. Kani runs the exports themselves, with
the lengths as unknowns from 0 through 2,147,483,647 and any alignment and
content, on allocations that end after exactly the bytes the caller owns. A
zero-length buffer is null or points to a live byte. The functions that the
exports call are replaced by ones that check that no reference is null and then
read and, where the type allows it, write a byte at any index of what they got.
So this covers whatever safe code could do there. It isn't a small bound: this
code has no loop, and Kani fails if one appears that runs more than once.

**Permissions.** `p` becomes a `&[u8]`, which safe code can't write to. The script
refuses to have a `*const` made into a `*mut`, and Kani checks that no byte of `p`
has changed. Pointers in the unsafe code may only point to bytes or arrays of
bytes, so alignment can't go wrong.

### 2. Nothing stops the process

The script reads the finished library, not a listing of it. It classifies every
instruction word by the top-level encoding tables of the Arm manual and accepts
only arithmetic (Arm division doesn't trap), plain loads and stores, `nop`,
`ret` and direct branches and calls. A trap, system call, indirect jump, atomic
or unknown word is refused. Control has to stay inside each function or go to
the start of another one. There may be no undefined symbol, initializer,
writable segment or export beyond the three.

A Rust panic needs a call into `core`, so it can't be in such a library. Overflow
and bounds checks are on, thus LLVM has proved each of them unneeded. If it can't,
linking fails and so does the check.

The script also follows `sp` through every path. Each instruction has one stack
depth, returns are at depth zero and calls don't recurse. This gives a bound for
the frames, now 96 bytes in all.

### 3. Every call ends

The script reads the compiler's MIR of the same source, before optimization.
There macros are expanded, all loops are plain jumps, and every callee and
iterator has its full type.

* The call graph has no circle. Function pointers, `dyn`, `impl` and `trait` are
  refused, so there are no calls it doesn't see.
* Every circle of jumps passes through `next` of an iterator of `core` that
  ends: a range with an end, a slice iterator, or adapters of these. Nothing else
  in the circle may touch this iterator, and `None` has to leave the circle.
  What remains without this step is checked again, for nested loops.
* Each function of `core` that is called is of a kind that returns. Methods that
  run through an iterator need one that ends, so `repeat(0).count()` is refused.

| Line | Loop | At most |
| --- | --- | --- |
| 26 | hops of one move | 255 for any state, 7 for reachable ones |
| 37, 50 | triples | n / 3 ≤ 715,827,882 each |
| 72 | bytes of one strip | its length, for all strips together `cap` |
| 91, 106 | descriptors | 65,535 each |
| 126 | selected shuttles | 16 |

`cfg` is refused in the source, so all steps see the same program.

## Lines at the boundary

Kani checks the extent of each reference below. What is left to argue by hand:

* **142–143, 152–153, 162–163** export the names with the C ABI. The types match
  the prototypes in SPEC.md, and the script insists on them. The names belong to
  this library.
* **144, 154, 164** make a `&mut [u8; 96]` from `s`. SPEC.md gives each printer 96
  initialized, readable and writable bytes at `s` for its lifetime.
* **145, 155** make a `&[u8]` from `p` and `n` if `n` isn't zero. SPEC.md gives `n`
  initialized readable bytes within one allocation.
* **156** makes a `&mut [u8]` from `q` and `cap` if `cap` isn't zero, with `cap`
  initialized readable and writable bytes.

For all of them, the references are exclusive where they have to be: SPEC.md says
that the state, `p` and `q` are disjoint, that calls don't overlap and that nobody
else touches the memory during a call. No reference outlives the call, as the
functions return an `i32` and there are no globals. A zero-length pointer, which
may point into a live state, is never used.

The algorithm has no exemptions. `wrapping_add` on tints is the byte arithmetic of
SPEC.md. On `total` it can't wrap, with at most 65,535 lengths below 2^32, and
`left.wrapping_sub(1)` runs only while a bit is left. A mistake there would be a
wrong result, not an unsafe one.

## Trusted

Versions: rustc 1.100.1 (LLVM 23.1.5) with its `core`, Kani 0.68.0 with CBMC
6.11.0, Apple clang 21.0.0 with its linker, and the system's Python 3.9. The script
stops if rustc or Kani has another version, because MIR is not a stable format.

I trust these tools, the rules inside `verify.sh`, the C caller, the system
loader and the processor. In particular I trust that rustc compiles the MIR
that it prints, that its safe language is sound, and that functions of `core`
keep to their documentation. As the task allows, there is enough stack for the
frames.

The check doesn't show that results are right. For that I compared the library
with a model in Python written from SPEC.md: 480,000 random calls on four
interleaved printers, over a third of them errors, with each buffer against
an inaccessible page and `p` read-only. Also the worked calls, lengths that add
up to more than 2^32 and inputs of 2,147,483,647 bytes. That is `tmp/model.py`.

## When the source changes

The names of functions and variables, layout, comments and order don't matter, and
most rewrites pass. I ran the check on 63 unsafe variants (all refused) and 38
harmless ones (36 accepted), listed in `tmp/mutants.py`. It errs on the safe side: a loop has to be over an
iterator, and a runtime check that never fires is refused if LLVM can't see that.
The two harmless ones it refused were of that kind, namely `total += length` and
`&pool[offset..offset + length]` in the second pass.
