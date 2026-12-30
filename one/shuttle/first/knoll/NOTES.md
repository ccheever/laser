# Dye Shuttle in Rust

* `shuttle.rs` is the whole library, written in the part of Rust that the prover Verus reads.
* `verify.sh` builds `shuttle.dylib` and exits 0 only if all three guarantees are shown (3 seconds).
* `tests/` has the tests of rightness and of `verify.sh` itself. `verify.sh` does not need them.

## Build, run, check

```sh
sh verify.sh                       # builds, checks, and only then leaves shuttle.dylib
python3 speed.py shuttle.dylib
```

This is the release build alone. `verify.sh` runs the same two commands (it adds only a report in
JSON), and both give the same bytes.

```sh
/Users/Shared/dye-tools/verus/verus --crate-type=lib --compile shuttle.rs --emit=obj -o shuttle.o \
    -C opt-level=3 -C panic=abort -C codegen-units=1 -C overflow-checks=no -C jump-tables=no
clang -arch arm64 -dynamiclib -Wl,-install_name,@rpath/shuttle.dylib shuttle.o -o shuttle.dylib
```

Overflow checks are off because Verus proves that no sum, difference or product overflows, so the
checks could only add ways to panic. The checks of indices and slices are on, as always in safe
Rust. The compiler can see that none fails and removes them, which step 3 confirms.

## What verify.sh does

It works on a private copy, in a clean environment, and removes an old `shuttle.dylib` first. A
missing tool, an error, a time limit (10 minutes, and Verus's own limit for each proof) or
anything that it does not know makes it print `NOT SHOWN` with the reason and fail.

1. **The source leaves nothing out of the proof.** A small reader of Rust tokens demands that all
   code is within `verus! { }` and that the C boundary is the one below, apart from names,
   comments, layout and `#[inline]`. Everywhere else it refuses `unsafe`, `assume`, `admit`,
   `external_body` and the like, axioms, statics, `extern`, `dyn`, macros and attributes other
   than a few harmless ones (so no `cfg`, no `exec_allows_no_decreases_clause`), and other files.
2. **Verus proves the source and compiles it in the same run.** Its obligations are that each
   index and slice is in bounds, no arithmetic overflows or divides by zero, no shift is too far,
   nothing that panics can be reached, each call meets what the called function requires, and each
   loop and recursion has a measure that decreases. The script reads the report: no errors, the
   entire crate, the expected version.
3. **The finished library is followed instruction by instruction** from the three exported
   functions along every branch, straight from the bytes of the file. Allowed are arithmetic,
   ordinary loads and stores, direct branches that stay in the function, direct calls and `ret`.
   Everything else is refused: `brk`, `udf`, `svc`, system instructions, indirect branches, atomic
   and authenticated accesses. The stack pointer moves only by constants, is the same on all paths
   to an instruction and is back at each return. Calls may not recurse, and may leave the library
   only for `memcpy`, `memmove`, `memset` and `bzero`, which compilers insert (now there are none).
   The library exports exactly the three functions, loads only libSystem, and has no section for
   writable data or for code that runs at loading.

## Why the three guarantees follow

They hold for every length up to 2,147,483,647 and for **every** content of the 96 bytes. So no
argument about histories is needed: each reachable state is one of those.

**1. Memory.** Module `dye` has `#![forbid(unsafe_code)]`, and `verify.sh` refuses `unsafe` outside
the boundary. Safe Rust reaches memory only through its references: the 96 bytes, p read-only,
q, and its own local variables. Verus shows each index in bounds, and Rust checks it anyway. What
is left is that those three references are right, which is the boundary below.

**2. No stop.** Verus shows that no panic can be reached. Independently of it, step 3 shows that
the finished library contains no way to panic, abort or trap: no such call, no such instruction.
Only a bad address could stop a call, and guarantee 1 excludes that. A call uses 32 bytes of
stack at most, and `verify.sh` allows 16384, one page.

**3. Every call ends.** Verus accepts a loop only with a `decreases` measure that it proves to fall
and to stay at or above zero. There is no recursion. These are all loops:

| line | loop | at most |
|---|---|---|
| 93 | `walk`, next links of one move | hop count, 255 for any byte, 7 in reachable states |
| 108 | `print`, bytes of a strip | its length, all strips of a call together at most cap |
| 125, 140 | `set`, check and apply | n / 3 triples each |
| 169, 190 | `pull`, check and print | k, at most 65,535 descriptors each |
| 214, 221 | `dip`, copy of the tints, shuttles | 32 and 16 |

## What rests on an argument by hand

Only the C boundary in `shuttle.rs`, lines 239 to 319. `verify.sh` compares these lines with its
own list, so that a change in them is refused until a person has looked at it. The bodies of the
three exported functions are not believed but proved.

* **Lines 241, 244, 247** (`printer`, `readable`, `writable`) name what the caller promises. They
  say nothing by themselves. Only an exported function gets such a promise, for its own arguments,
  so that `borrow_input(p, n + 1)` or `borrow_output(q, n)` cannot be proved.
* **Line 256**, `&mut *s.cast::<[u8; 96]>()`. SPEC.md: each printer has its own 96 readable and
  writable bytes at s, initialized, contiguous, in one live allocation, so s is not null. One byte
  is the alignment of `[u8; 96]`, and each content is a valid value.
* **Line 268**, `from_raw_parts(p, n)`, only for n > 0. SPEC.md: p supplies n readable, initialized,
  contiguous bytes in one live allocation, and only a zero-length p may be null. n is far below
  `isize::MAX`. For n = 0 the pointer is not used at all.
* **Line 280**, `from_raw_parts_mut(q, cap)`, only for cap > 0. The same, for readable and writable.
* **No aliases** on lines 256, 268, 280. SPEC.md: live states, p and q are pairwise disjoint, one
  thread makes all calls without overlap or reentry, and nobody else has access during a call.
  `verify.sh` makes sure that a call borrows each buffer at most once and only in the exported
  functions. They return numbers, so no borrow outlives the call.
* **Lines 284 to 290, 296 to 304, 310 to 314** are the three names, the C ABI and the types of
  SPEC.md, with its contract as `requires`. The caller keeps it. Verus does not know
  `#[unsafe(no_mangle)]`, therefore `assume_unsupported_attributes`. The attribute only names the
  symbol, and step 3 checks the names. The object is linked alone, so nothing can clash.
* **Line 9**, `usize` has 8 bytes. True on Arm64, and checked by the compiler, too.

There are no other trusted operations and no exemption in the algorithm. The four facts on bits in
module `bits` are proved.

## Tools and assumptions

Verus 0.2026.12.27.fb52791 with its Z3 and its library `vstd` (specifications of slices, arrays,
`split_at_mut`, `wrapping_add`), which uses rustc 1.100.1. Apple clang 21.0.0 as linker, system
Python 3.9.6, macOS 27.3.1. Trusted are these tools, `verify.sh`, the platform, the contract of
SPEC.md, and 32 bytes of stack. That loops of the source end carries over to the library because
the compiler is trusted to translate them correctly.

Not shown by `verify.sh`: that results are right (see the tests) and fast (see `speed.py`). A
change that is safe but prints other bytes is accepted. Behavior is not promised if a caller
breaks the contract.

When you change the source: a loop needs its `decreases`. If the link fails with an undefined
`core::panicking`, Verus knew that an index is in bounds but the compiler did not. Then write the
bound into the code, with a remainder or an `if`, as the present code does.

## Where the specification leaves room

* Bytes in a state that no call can produce (pot above 31, hop count above 7) are outside of the
  contract. Such a pot counts modulo 32, and hops are walked as they are. It stays safe.
* An empty strip with an offset beyond the end of the pool is error −7, as offset + length is
  greater than the pool size.
* On an error q stays unchanged as well, not only the state.

## Tests

```sh
python3 tests/worked.py shuttle.dylib          # the worked calls, and lengths up to 2^31 - 1 (needs 4 GB)
python3 tests/model.py shuttle.dylib 1 40      # random calls against a model, seed 1, 40 seconds
python3 tests/changes.py                       # 142 changed programs, unsafe and harmless
python3 tests/library.py                       # step 3 on 114 libraries with one changed instruction
```

`model.py` is written from SPEC.md alone. It interleaves five adjacent printers with p directly
behind them and q directly behind p, and compares result, output, the bytes behind the output, the
input and all five states after each call. 495,000 calls of the final library agreed, with every
error code. Of the programs in `changes.py`, `verify.sh` refuses all unsafe and accepts all
harmless ones.

`speed.py` on this Mac (M5 Ultra), ratios to C in four runs of the final library: bulk 1.40 to
1.42, mixed 1.00 to 1.23. Bulk is faster since `print` keeps the inverted tint and so needs two dependent steps for a
byte in place of three.
