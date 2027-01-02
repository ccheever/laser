# Building

[The guide](../README.md) comes first.

`doubt` matters more than it seems to. *Not found in 85,000 runs* says
nothing if the law does not look, and that is easy to miss. It has little
time for each mistake, so one that it lists may still be noticed by a
longer `ask`.

While `ask` looks, 16,384 calls inside each other count as one that *does not
end*. What ships has no such limit, only its stack.

`build` writes over what it has written, and over nothing else. If a `.c`,
`.h`, `.rs` or `.mjs` of somebody else has the name of something that it would
make, that stays, nothing is built, and it says so.

<a id="names"></a>
**Names.** Two files may both have a `leave`. In each file a name means the first of these that there is:

1. what the file declares
2. what a file declares that it uses itself
3. what is open, `open FRAMES, read`: that is for the file that puts the program together to say. It declares it, or uses the file that does
4. what the language has
5. if the file uses no other files of the program: what only one of them has, but for a capital letter alone. And what only one file of the library has, if anybody uses that one

If two files that it uses have the name, or one of them and the language, it is refused where it is said, and `use iter as i` makes it
`i_leave`, in this file only. So a new name in one file never changes what a word means in another: it is the same as before, or refused.

**A file is in a program once,** whatever those who use it call it: `i_Thrown` here and `Thrown` elsewhere are the same type, and `as` adds nothing to the C. Only a file that is given something,
`use ring as r with N = 4`, is there once for each thing that it is given. If it is given several, their order says nothing.

**A file can't declare what the same words could mean elsewhere.** If a file that it uses, or the language, has a `clamp` that takes as many things of
the same kinds, a second one is refused where it is declared. So is a second constant, or a second type. It stays allowed where a call shows which one is meant: another number of things, a list
and not a number, a record first and the language's `take`. If such a call could still be the language's, `take(edit b)`, it is refused, and `b.take()` is right. What C has
to know by such a name, `extern fn floor`, goes to a file of its own: who says `use math as c` calls it `c_floor`. Files of the library offer what stands behind `// For others` at their top, and as `x.f()` also what follows `By a dot`.

What a function takes comes before all of these, but not where only a declaration can stand: as a type, as a length, or as what is
called. So `fn go(min: u32) -> u32: return min(min, 3)` calls `min`. `x.f()` is the `f` in the file of the record. If the file that says it
has or uses another `f` that takes such a record too, it is refused, and `f(x)` says which one is meant. What a file is given, `use ring with N = cap`,
keeps the meaning that it has where that stands, so in `ring` nothing else may be called `cap`.

`pub fn` and `extern fn` keep their name for C, so there is one of each in a program. Headers, JavaScript and Rust never see that
a name is there twice. If two files have a constant or a type `REPEAT`, a header made with `--names S_` has `S_one__REPEAT` and `S_two__REPEAT`, and C that says `S_REPEAT` hears that from Clang. In `ask`, `check`, `stops`, `show`, `same` and `time`, `leave` is all of them, and `iter.leave` is one.
With `--old`, a function is compared with the one in the file of the same name, or with the only one that is called so. If there was none, it says that.

`show --ran` counts instructions, so its numbers are the same every time, however busy
the machine is. That finds where the work goes. It does not know how long an instruction
waits, so use a clock before you believe that something got faster. A library that is
run this way has a function `count_from_here`, for a command that wants to leave out
what it does to get ready.

`show` also says when a function **saves registers also where nothing is called**, because another way
through it does call. `show FILE NAME` names those calls. If they are rare, let that arm `return` what a function of
its own gives, one that `ships` and does the rest of the work too. Adding a property then took 16 instructions and not 26.

`time NEW.lsr lookup few_keys --old OLD.lsr` is that clock. It runs the law `few_keys` of both
files in turn, 41 times and each time with new luck, and counts only the time inside of
`lookup`. The old one runs twice, to show how much is noise, and it says *faster* only if noise
cannot be the reason. The law has to call the function with what a program usually has, and in an
`assert`, because a `note` works out nothing here. If a call takes less than a few microseconds,
time a function that calls it many times.

`build` writes some `for` loops twice, because a check is a way out of a loop, and a
loop with a way out never gets vector instructions. The first copy does up to 64
turns at a time. A check only raises a flag there, and so does a `return`, a `break`
or a false `assert`. If a flag is up after a block of turns, these turns have never
happened, and the loop as you wrote it goes on from there. It leaves or stops where it
should, with the same words. So write the plain loop, with its checks.

- It has to be a loop that uses elements by the number of its turn, `xs[i]`, changes
  words or such elements, and calls nothing but small functions that only work
  something out. `show FILE` lists the loops that stay as they are, and why.
- **Only these loops have vectors.** Any other one does one turn after the other, also a `while` that counts, because Clang makes mistakes in some of the loops that it turns into vectors by itself. LLP 0068.007.000 lists them.
  So write a copy as one: `h.b[to..+n] = h.b[from..+n]`, also within one list. A loop that moved bytes there one by one has lost its vectors, and took twice as long.
- `ask`, `doubt` and `stops` look at the loop as you wrote it. That blocks of turns do the same as the turns is
  proved in Lean, for all loops at once. How a turn is written down for the proof is tested with random loops. LLP 0068.007 says what that means.
- It is for loops of 32 turns and more. A loop of 16 that is called often can lose a few percent. Without `lake build`
  in `r/blocks` plain loops ship, without vectors. `LASER_TURNS=1 python3 -B laser.py build …` ships them in any case, to compare.
- A loop with `xs.add(…)` in each turn has no vectors, but it asks for memory only when the list is full, and keeps the rest in registers, if it does little else. `xs.room(n)` before it still helps.

`build FILE --target MACHINE -o OUT` builds for `x86_64-linux`, `arm64-linux`, `x86_64-macos`, `arm64-macos` or `wasm32`. For Linux that takes `ld.lld` for a `.so`,
and nothing for a `.o`. Who links one of them there adds `-lm` if the program takes `fmod` or the like from C, as `run` and `ask` do by themselves.

- Where processors differ, the library has several versions of everything, and each `pub` function takes the best one that this processor can run. On x86-64 these are: any
  processor, one with AVX2 (`x86-64-v3` with AES), and one that has SHA, too. On Arm Linux: any, and one with CRC, AES, SHA, atomics and `dot`. So no instruction runs where it
  isn't there, and you don't have to say anything.
- `LASER_LEVEL=0` takes the version for any processor, to test it. It never gives you more than there is.
- With `-m…` in `--flags` there is one version, for just that processor, and then you have to know where it runs. The same goes for a `.c`, where your C compiler decides.
- **Who compiles a `.c` gives Clang `-mllvm -vectorize-slp=false -fno-builtin-memset -DNO_SLP`,** and with `-flto` the linker has to hear it as well: `-Wl,-mllvm,-vectorize-slp=false`, or on Linux `-Wl,-plugin-opt=-vectorize-slp=false`. `build` does that by itself, and the file says so if they are missing. But whoever links an object that `build` made with `-flto` has to say it, and nobody can tell if they don't. Clang makes mistakes when it makes vectors of code without a loop: of four `u32(x) else: 7` beside each other a check was gone. `-fno-slp-vectorize` isn't enough, as Apple's Clang forgets it if an `-O3` stands behind it. So Clang makes vectors of loops only. Where you work with `x` and `y` side by side, write `f64x2([x, y])`: that took up to 1.7 times as long otherwise. And `u8x16(x)` is made where it stands, so write it before the loop.
- Where there are several versions, a build starts from nothing each time, and keeps nothing.
- `wasm32` is a module that brings its memory, and a stop is a trap. It needs nothing from outside, but for one thing: `secret()`, and with it `unique()`, a map and a pool, asks for the function `laser.secret`, which gives 64 random bits. After one, make a new instance, because the lists of that call stay behind. Whoever calls it puts what it lends into pages of its own: `memory.grow` gives them, and the module takes only those that it has asked for itself. For JavaScript there is `--wasm`. Both have a stack of 8 MB, as the first thread of a program has. A function that needs more than is left stops, and one that needs more than 8 MB for itself isn't built. So a `var` of many megabytes belongs to whoever calls: `edit buffer: u8[0x1000000]`.
- **In WebAssembly, a loop has vectors only if its turns just add, multiply, join bits, calculate with floats, or look for the least or the largest,** and can't stop: write `+%`. A shift, a comparison, a choice, a division or `high` takes them away, since Clang gets some of those wrong there. Such loops over bytes take up to ten times as long. Write the lanes by hand where that matters: those are right.

A `.dylib` costs only what you changed since the last one. A program of more than some 4,000 lines becomes several C
files, compiled side by side, and what the compiler found out is kept in `~/Library/Caches/laser-s`,
at most 64 MB (`LASER_CACHE`, `LASER_CACHE_MB`). Small functions still go into their callers across these files, large ones don't. `build --whole` makes one C file
instead, if a clock says that this matters.

`-o x.o` and `-o x.c` are one piece. Laser S only looks at what you changed, but Clang starts from nothing. While you work on a program that you link yourself, take **`-o x.o --parts`**, which costs as little as a `.dylib`.
For 7,000 lines a change took 0.8 seconds of work, where the whole takes 6. Two programs that we measured ran as fast in parts, and one of 75,000 lines took 1 % more cycles, because Clang sees less at once. So ship the whole. For a release, `--whole` also leaves alone what was kept from builds before.

**To look at values** while you search for a mistake, write `note "after the loop", at, xs`. It speaks in `run`, and in what `ask` shows. A `note` may only look. What you build says nothing, unless you
`build` with `--notes`: then it speaks on the error output, and all loops run turn by turn.

**A jump that stays.** `if guess(c):` stays a jump, so the processor guesses `c` and doesn't wait. That pays if it is nearly always right.

**The loop of an interpreter** runs as fast as one in C with a function for each instruction (`control/loop`), if you
- **fetch first, and end the loop with the `match`.** Then each arm goes straight to the next one with a jump of its own, and a processor guesses those much better. With anything behind the `match`, all arms share one jump.
- keep its state in numbers. A record that is handed whole to a function that `ships` lies in memory from then on, everywhere in the loop, and so does a number that it gets with `edit`.
  If that is rare, hand over a copy: `var t = s`, `slow(edit t)`, `s = t`. In a small loop a usual turn then took 11 instructions and not 13, and no longer loaded or stored its state.
- write `if guess(c): pc +%= far` and `else: pc +%= 8`. With `pc +%= far if c else 8` the next fetch waits for `c`. `guess` keeps a jump and no more: it doesn't say that something is rare, and in front of a rare arm it only makes the usual way longer.
- write `match op & 255`. Then no number can miss, and nobody looks if it does.
- give a function `edit r` and the numbers `i.a, i.b`, not `i`, if code and registers are pieces of one heap. With two pieces S looks each time if they lie apart.

**Pieces of one list.** `xs[to..+n] = xs[from..+n]` copies within a list, also if the two overlap. A function that is lent two pieces, of which one may change, stops if they overlap:
`let r = put(edit h.b[a..+n], h.b[b..+k]) else: …` goes on there. And don't read by 16 bytes what was written by 8 a moment ago: the processor waits until both are in memory.

**Constants that count themselves.** `const LOST = "\u{fffd}"` and `const SIZES: u16[] = [1, 2, 300]` are as long as what stands there, and `SIZES.len` is a number that is known now, as in `var seen: bool[SIZES.len]`. A text is UTF-8: `\u{20ac}` is a character, `\xe9` one byte, and any other `\` than `\n \t \r \0 \" \' \\` is refused. `'…'` is a number made of single bytes, so it takes no `\u{…}`.

**Two ways out of a loop over vectors** are two `if`s, `if ends.any(): …` and `if odd.any(): …`, and not one `if (ends | odd).any():` that asks again inside. So the processor guesses each of them.

**Blocks that jump to each other**, as a compiler or a scanner has them, don't have to become loops first. Each is an arm, and says which comes next:

```text
while true:
	match go:
		0:
			if at(s) == end: return n
			go = 2 if digit(at(s)) else 1               // not known yet: through a table
			continue
		1:
			go = 0                                      // known: straight to that arm
			continue
		2: …
		_: return n
```

If a number stands right before each `continue`, and nothing between `while true:` and `match`, this costs what `goto` costs in C: 1.006 of the cycles of nested loops, in eight programs that a compiler wrote. So write `if c:`, `go = 2`, `continue` rather than `go = 2 if c else 1`. A loop may have several ways in.

An answer comes in two steps. A build without optimization looks for 0.2
seconds while the better one is still being made, and if that breaks a law,
it is all you wait for.

## A parser

What was worth it in a parser for JavaScript, which then took 1.1 to 1.25 times the instructions of the same design in C:

- **Let it own its text**, `text: u8[+]`, with 64 zeros behind it. No record can hold a loan, so otherwise each function takes the text beside the parser. The zeros say where
  the end is, and `text[at..+16]` always fits. Together that won 4 %, although it copies the text first.
- **Ask what a byte is with a `match`.** An arm may say a piece, and if every arm gives a constant back, a table ships that nobody had to write:

```python
fn class_of(c: u8) -> Class:
	match c:
		'a'..+26, 'A'..+26, '_', '$', 128..+128: return Class.Letter
		'0'..+10: return Class.Digit
		' ', '\t': return Class.Space
		_: return Class.Other
```

- **Put the cases of a sum in an order that answers questions**, as `u32(kind) >= u32(Kind.Name)` for all words at once.
- **Count down how deep it may go**, in every function that can come back to itself: [how](proofs.md). Else a long row of `((((` takes all of the stack.
- **Nodes lie in one list and name each other by number.** Then a node has no memory of its own, and all of them end together. A sum without parts takes one byte there.

## C and Rust

- `build FILE -o OUT.rs` writes a module for Rust, and `-o OUT.h` a header for C and C++. Then nobody writes a declaration by hand, for neither side. `-o OUT.c -o OUT.h` writes both at once. OUT.h has the constants that the `pub` functions speak of. `--names S_` puts `S_` in front of every type and constant there, and functions keep their names. Then nothing can clash, so all constants of the program that are whole numbers are in it. That is good for more than names that C has twice: a constant `REC` here and a switch `-DREC` there are the same word to C, and whoever then writes `#undef REC` has switched something off without a word. Link both with the `.o`, `.dylib` or `.c` of the same FILE.
- **`--flags` adds to what ships.** Another `-O` in it stands in place of `-O3`. `-ffast-math` and its like do nothing, as how floats are computed is no matter of taste here. What stands behind `-Xclang` or `-mllvm` goes past Clang's own look at it, and past ours, so it can break anything. So can a file that you `-include`: it is C in front of ours.
- **Names of C's library are taken:** no `pub fn` is called `remove`, `index` or `abs`, and no function in the C beside a program. Clang goes by such a name, and counts on what C's own does. Calling that one is fine, `extern fn cos(x: f64) -> f64`.
- `u8[96]` is `uint8_t s[static 96]` in OUT.h, so Clang warns whoever hands over less.
- **Constants that C has already** come from C: `laser.py from-c vm.h -o world.lsr T_done 'I_*' EPOCH:u32='offsetof(struct World, epoch)' -- -Isrc`. `I_*` is every enum and macro
  that begins so and is a whole number, and behind `--` stand C's own flags. Compile `world_check.c`, which lies beside it then, with the rest of your C: it is an error as soon as a number is another one.
- In Rust a `pub` function takes `&[u8]`, `&mut Row`, `Kind`, and there is nothing `unsafe` left to write. What owns a list is given back by itself, may go to another thread, and
  begins with `Tree::new()`. What threads share, `shared r: Ring`, is a `&SharedRing` made of atomics.
- An `extern fn` without a `.c` beside FILE is asked of the module that says `mod OUT;`: `fn found(kind: Kind, text: &[u8]) -> bool`. Another type is an error there. A `.c` with an `extern fn` in it
  includes OUT.h, and then C looks too. What S lends to C or Rust has to begin at a multiple of its size, and the program stops if it doesn't: words made of bytes, `xs[1..+8] as u32[]`, or a part behind a `u8` in a record. Lend a copy of those. `stops FILE` names each line where that may happen.
- A record is the same record in all three, and both compilers check where its parts lie. `build` says where it has gaps that nobody wrote, and what to write there: `_: u8[3]`. `==` and the keys of a map count what lies in there, so C has to clear it.
- If the numbers of a sum aren't 0, 1, 2, then `Shade` is what a function takes, and `ShadeAt` is what stands in memory.
- For whoever links with it, a `pub` function has its own name, and with `-flto` Clang can make it part of C that calls it. On a Mac that doesn't go for a name in Apple's headers, like
  `time`. In the `.c` write `DOOR(NAME)` for it, and compile that file on its own.
- A `pub` function is a door. It looks at what C hands it, and stops at a null (a length of 0 may have one), at two
  places that overlap if one of them may change (an empty one overlaps nothing), and at a case that the sum does not
  have (C itself cuts a number down to one byte before that, so 256 arrives as 0). What stands in the memory behind it has to be zeros, or what S wrote there, and no door looks: a `bool` of 4 in a record or a slice
  reads memory that isn't yours. For C a loan is a pointer and a `size_t` for its length, `const uint8_t *xs, size_t n_xs`, a record that is lent
  is a pointer, and a case of a sum without parts is its number. In memory it is which case it is, 0, 1, 2, in one byte, or in two if there are more than 256 cases. A `pub` function gives a word or nothing back, so it writes everything else into something that it was lent.
- **If C has a length of 32 bits,** `uint32_t n`, put a function in C in front: `int32_t put(const uint8_t *p, uint32_t n) { return take(p, n); }`. Don't declare `take` itself with a
  `uint32_t`. What stands in the upper half of that register is anything, and the door looks at all 64 bits, so it would stop at a call that is right.
- **Who compiles `OUT.c`** takes Clang 18 or newer, and gives it `-O3 -fno-strict-aliasing -mllvm -vectorize-slp=false -fno-builtin-memset -DNO_SLP`, as `build` does. For Linux, and with LLVM's own Clang on a Mac, it also takes `-Xclang -fstack-clash-protection`: without that, a function with a large array writes below a stack that is too small, into what belongs to somebody else. That is right, and slower than it has to be: on x86-64 each comparison is protected from a mistake of Clang, on Arm64 some between floats, and few files need it. So do as `build` does. Add `-DWATCHED`, which leaves this out, and ask `python3 r/joins.py OUT.o`. If it names the file, compile that one again without `-DWATCHED`. No function may keep more than 1 GB there, and no value more than 64 MB: whoever calls lends it, `edit x: Big`. A `FILE.c` beside FILE is only linked if FILE has an `extern fn`. Otherwise link it with `build FILE -o OUT.o`. And no flag may change how floats are computed: the C refuses `-ffast-math`, but can't see `-ffp-contract=fast`.
- **A door that can fail** says so like any other function: `pub fn half(x: u32) -> u64 or Thrown:`. What C gets then stands at the sum, once: `sum Thrown for C u64(1): Thrown`.
  One that gives nothing, `pub fn take(edit h: Heap, n: u32) or Thrown:`, gives C a `bool` that is true if all went well. Who calls it from S gets the failure and has to take it, so nobody writes
  `else: return 1` behind each line, but `try`. C can't tell a good answer from a failure with the same number, so take one that no good answer has.
- **C holds an owner by a handle**: 16 bytes for each list, zeros at first, and it never looks inside.
  `end_Tree(&t)` gives its memory back. A door looks whether something else
  that it was lent lies in one of the lists. It doesn't look into lists of lists,
  nor at two slices of owners against each other, so there whoever calls has to know.
- C and JavaScript know a copy by a name with its types: `Stack__u32`. You can't write a block (`fast push 16:`) or a faster body for a function for many types. A loop with blocks may call one.

## Repeated object builds

If you run many native object builds from the same checkout, precompile
the Python modules once using the same interpreter and the physical path
to this directory. Then use the ordinary incremental build.

```sh
python3 -m compileall --invalidation-mode checked-hash -f -q -l "$(cd r && pwd -P)"
python3 -B r/laser.py build r/examples/storage/journal.lsr --parts -o /tmp/journal.o
```

The first command writes optional Python bytecode in Python's own cache,
outside the Laser cache budget. The checked hashes let Python detect changes
even if a source file keeps its size and modification time. With `-B`,
Python can still read the cache. Run the first command again to warm it
after compiler edits. Use the ordinary whole build for release.

The [session experiment](../../llp/0068.031.000-edit-builds.rfc.md#result)
fell short of its target compared with this setup. The prototype is in
`one/compile` for reproducing the measurement.
