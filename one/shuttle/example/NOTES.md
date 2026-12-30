# Rises

Run `sh verify.sh` here. It uses Laser (`../r/laser.py`, Python 3.9), the
prover CBMC 6.11 that it brings along, Apple Clang (Xcode 27.3) and nm on
Arm64 macOS. Nothing from an earlier run is used. Only a successful run
puts the newly built `rises.dylib` here.

Call `uint64_t rises(const uint8_t *p, uint32_t n)`. For each pair of
consecutive samples the low half counts increases and the high half counts
decreases. Empty input gives zero.

## What the check establishes

`stops` asks the prover about each function by itself, for every input of
every length that C may hand over, and lists each check that some input can
fail: an index, a piece, a sum that doesn't fit, an `assert`, a loop or a
call that may go on for ever. It ends with 0 only if nothing is left on that
list and it could ask about all functions.

1. *Bounded access.* Memory is only reached through `xs`. Each index and
   each piece of it is a check. All are shown.
2. *No stop.* No check can fail. `up += 1` and `down += 1` can't overflow,
   as the loop has at most `xs.len - 1` turns. The prover finds that by itself.
   The function asks for no memory, or `build` refuses it (`ships no memory`).
3. *An end.* `for x in` a piece has as many turns as that has elements. There
   is no other loop, and no function calls itself.

`build` makes the library from the same file, with every check left in. So if
the prover were wrong, a wrong index would stop the program and not read
foreign memory.

## What is trusted

* The caller keeps the contract. `rises` gets one readable, initialized,
  unchanging region of n bytes, and may get a null only with n = 0. In front of
  `rises` the library looks at the pointer and the length, and stops at a null
  with n > 0 and at more than 2,147,483,647 bytes. The contract excludes both.
* The compiler, the prover, Clang, the linker and the platform.
* No line of `rises.lsr` is taken on its word. `verify.sh` refuses `extern`
  functions, `raw` instructions and other files.
