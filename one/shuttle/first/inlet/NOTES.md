# Dye Shuttle in Rust

| File | |
| --- | --- |
| `shuttle.rs` | the library: safe module `printer`, three C functions |
| `build.sh` | the release build |
| `verify.sh` | builds, checks the three properties, installs `shuttle.dylib` |
| `test.py` | compares a library with a model of SPEC.md |
| `attack.py` | runs `verify.sh` on 99 small changes of `shuttle.rs` |

## Build, check, run

    sh build.sh                      # shuttle.dylib, about a second
    sh verify.sh                     # the same library, checked, about 10 seconds
    python3 speed.py shuttle.dylib
    python3 test.py shuttle.dylib 60
    python3 attack.py                # about 2 minutes, works in tmp/mut

The build is

    RUSTUP_TOOLCHAIN=1.100.1 rustc --edition=2024 --crate-name=shuttle --crate-type=lib \
        --emit=obj --target=aarch64-apple-darwin -C opt-level=3 -C codegen-units=1 \
        -C panic=abort -C overflow-checks=yes -C debug-assertions=no shuttle.rs -o shuttle.o
    clang -target arm64-apple-macos13 -dynamiclib -Wl,-install_name,@rpath/shuttle.dylib \
        shuttle.o -o shuttle.dylib

`verify.sh` needs only `shuttle.rs`, works offline and keeps no cache. It
makes the library with these commands. If `build.sh` is there, its library must be
the same byte for byte. `shuttle.dylib` is deleted first and comes back only
if everything is shown. Any other outcome is a nonzero exit: a missing tool or
another version, a failed command, output that the script does not know, a
failed or unfinished proof.

Tools: rustc 1.100.1 and the clippy-driver of the same release (used only as a
compiler that prints full names), Kani 0.68.0 with CBMC 6.11.0, clang 21.0.0,
nm and otool of Xcode, and /usr/bin/python3 3.9.6, on macOS 27.3 (Arm64).

## Why the three properties hold

They hold for *any* content of the 96 bytes, so for every history. Numbers
of shuttles and pots are used as an index only modulo 16 and 32, which changes no
valid number. No invariant of the state is needed. The validation in `set` and
`pull` matters for the results, not for safety.

### 1. Memory

* **All but the three exported functions is safe Rust.** The compiler reports
  every use of unsafe code (`--force-warn unsafe-code`, which no `allow` can
  silence). `verify.sh` refuses any outside of the three functions. In safe Rust the
  type system confines every access to the borrowed slices and to local values, and
  forbids writing through `&[u8]`, which is what `p` becomes.
* **The three functions lend exactly the caller's regions.** Kani proves it with
  `n` and `cap` symbolic over all of 0 to 2,147,483,647. The printer and the
  buffers are separate allocations of exactly 96, `n` and `cap` bytes with any
  content. An empty buffer is null or a pointer to a live byte. The functions
  have no loop, so this is no bounded proof (a loop there would have to end
  within the unwinding limit or the proof fails). The safe functions they call are
  replaced by stand-ins that read or write *any* byte of every slice they get
  and return any number. By the type system the real ones can do no more. Kani
  also shows that no slice starts at null, that writable slices overlap no other
  and that `p` is unchanged. Covers show that the proof includes the
  longest and the null buffers. The stand-ins are made from the signatures in the
  compiled source, so renaming is no problem.

### 2. Nothing stops the process

This is read off the finished library, helpers and generated code included.

* A panic in Rust, from an index, a slice, an overflow (checks are on) or an
  `unwrap`, is a call to a function of `core` that is not linked. One that the
  compiler cannot rule out leaves an undefined symbol and the link fails.
  The library may need nothing but memcpy, memmove, memset and bzero of the
  system. It currently needs none.
* `verify.sh` decodes every instruction. It knows integer instructions, loads,
  stores, arithmetic on vector registers, direct branches into the code and `ret`.
  Anything else is refused, such as `brk`, `udf`, `svc` or an indirect branch.
  None of the known ones trap on valid memory (integer division does not on Arm64).
* Frames have a fixed size, 112 bytes in all, at most 4096 are allowed. There is no
  recursion. The sections leave no room for mutable globals or initializers.

### 3. Every call ends

This is checked on the compiler's MIR of the same source, before
optimization, where loops, calls and types are explicit.

* The graph of calls between the functions has no cycle. Closures, function
  pointers, `dyn`, `impl` and unknown callees are refused.
* Every cycle in a function must take an item from an iterator of `core`
  that is finite by its type (a range of integers, a slice, and adaptors of these such
  as `Zip`), must leave when there is none, and must contain no other use of
  that iterator. Nested loops are checked the same way inside. So each entry into a loop
  takes at most as many turns as there are items.

| Loop | Turns at most |
| --- | --- |
| `follow` | hop count: 7, in any case 255 |
| `print` | length of the strip, all strips together `cap` |
| `set`, two | n / 3 triples |
| `pull`, two | 65,535 descriptors |
| `dip` | 16 |

`while` and `loop` are refused, also harmless ones. That is the rule for changes.

## Trusted lines at the C boundary (`shuttle.rs`)

Kani checks lines 148 to 185 for the caller contract as it is modeled in `HARNESS`
in `verify.sh`. What remains by hand is that this model is SPEC.md, and what a
memory model does not see:

* **145, 161, 182** `#[unsafe(no_mangle)]`: the names are those of SPEC.md. The library
  exports exactly these three, and the caller has no others.
* **146, 162, 183** the signatures: `int32_t`, `uint8_t *`, `const uint8_t *`,
  `uint32_t` and `uint16_t` are `i32`, `*mut u8`, `*const u8`, `u32` and `u16`, with the
  native C ABI.
* **148, 164, 185** `&mut *s.cast::<State>()`: "its own 96 readable and writable
  bytes", initialized, live. `State` is 96 bytes of `u8`, alignment one, any value
  valid. One thread, no reentry, no outside access during a call and disjoint
  regions make the borrow exclusive. It ends before the return.
* **153, 169** `from_raw_parts(p, n)`: only for n > 0, when p may not be null.
  p supplies n initialized bytes in one live allocation, alignment one, less than
  `isize::MAX`. Nobody writes them during the call.
* **175** `from_raw_parts_mut(q, cap)`: the same for cap > 0. The bytes are
  readable, writable and disjoint from p and all states, so the borrow is exclusive.

## Assumptions

The caller contract, normal machine operation, adequate stack, and correct tools:
rustc with LLVM and `core`, clang's linker, nm, otool, Kani with CBMC, Python and the
script in `verify.sh`. Its functions `ends` and `finite` list the functions and
iterators of `core` that are trusted to end. Its table of instructions names those
trusted not to trap. That machine code keeps the bounds and the termination of
the source is the compiler's correctness. Not covered: callers that break the contract,
and time as such (a finite loop may be long). The check shows safety, not right
results. A changed error code passes it, and `test.py` is for that.

A refusal can mean that the script or the compiler does not see that a program is
safe. An unneeded bounds check that LLVM keeps is refused, for example.

## Results

* `speed.py`: bulk 141% and mixed 105 to 147% of the C rate in several runs on a busy machine. The inner loop keeps the
  complement of the tint, which saves one of three dependent steps per byte.
* `test.py`: over a million calls in interleaved histories, with all error codes, like the
  model and `reference.o` (used for tests only). Buffers lie against pages without
  access, and `p` is read-only. Also inputs and outputs of 2,147,483,647 bytes.
* `attack.py`: 60 unsafe or unprovable changes refused, 39 harmless ones accepted.

## Where SPEC.md leaves something open

* A call that breaks the contract (a length above 2,147,483,647, say) has no special
  answer.
* On an error nothing is written at all. On success a byte may be written with the
  value it already has (the tint after an empty strip), which nobody can observe.
* The pointer of an empty buffer is never used, not even compared.
* `pull` divides the pool and output again when it prints. The two answers for a failure
  there (−7, −8) cannot be reached after the checks.
