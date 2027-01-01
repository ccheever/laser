# Blocks

[The guide](../README.md) comes first.

A loop that is too slow can have a faster version beside it, which ships only if it is proved to be the same.

## Many turns at once

If a loop is too slow, write some of its turns at once, and nothing else:

```
pub fn find(text: u8[]) -> u32:                         // the first quote, backslash or control character
	for i in 0..<text.len:
		if text[i] == '"' or text[i] == '\\' or text[i] < 32: return i
	return text.len
fast find 16:                                           // turns i to i + 15
	let v = u8x16(text[i..+16])
	let hit = v.eq(u8x16('"')) | v.eq(u8x16('\\')) | v.lt(u8x16(32))
	if hit.any(): return i + hit.first()
```

A block starts with everything as it is before turn `i`, and ends in one of three ways. It comes to its end, and has done what these 16
turns do. It returns what one of them returns. Or something in it fails, an `assert`, an index, a sum: then **it gives up**, and the
plain loop does these turns. It must not have changed anything by then, and never what the loop itself only reads. What is left at the end is done by the plain loop too, or by the
last block once more if the loop only reads.

**`build` ships blocks only after a proof.** A solver looks for a state in which the block and the 16 turns differ, any state at all, and a
small checker judges its proof that there is none. That checker is proved itself, in Lean: `blocks/Blocks/Claims.lean` says what. Without a
proof the plain loop ships, and `build` says why. So the plain loop is what the function means, and `ask` and `stops` only look at that.

- Build the checker once: `cd r/blocks && lake build`. A first proof takes seconds. What it said is kept in `LASER_CACHE`, a few KB for each loop. `LASER_PROOFS=folder` keeps the proofs too, up to 100 MB each.
- *Any state* is meant as it stands: a counter may be nearly full before turn `i`. So add with `+`, which gives up, and not with `+%`.
- A function may have blocks of several sizes, `fast find 64:` and `fast find 16:`. The largest one goes first.
- It stops in the statement where the loop would. If two things are wrong in there, it may tell of the other one, and if `i + 16` in `xs[i + 16]` doesn't fit a `u32`, it says that there is no such element.
- **What fits:** a function with one `for` that counts with `u32`, over arrays that it was given, with elements at a fixed distance from `i`.
  Words without a sign, `bool`, records of up to 8 bytes, `if`, `assert`, `return`, and calls of small functions that only work something out.
- **Long sums are cheap to prove.** The checker sorts them itself, without a solver, so a block may add up 1,024 turns in 64 lanes. What is multiplied, or compared with anything but a limit, is for the solver.
- A block is not always faster. `time` races two files.

## Instructions in the place of a block

If you know better than C which instructions to use, write them. They ship after the same proof as any other block, and otherwise not:

```text
pub fn count(text: u8[]) -> u32:
	var n: u32 = 0
	for i in 0..<text.len:
		if text[i] == '\n': n += 1
	return n
fast count 16 * 255 arm64:                              // a block is 16 turns, and at most 255 of them run in a row
	enter:                                          // once, before the first of these
		movi nl.16b, #'\n'
		movi a.2d, #0
		mov t.w, #0xfff00000
		cmp n.w, t.w                            // n may be nearly full, and only the plain loop can stop for that
		b.hi out
	keep a.16b <= done and n.w <= 0xfff00000        // so before and after each block. `done` is how many there were
	ldr v0.q, [text], #16
	cmeq v0.16b, v0.16b, nl.16b
	sub a.16b, a.16b, v0.16b
	leave:                                          // once, after the last one: now n is what the plain loop would have
		uaddlv v0.h, a.16b
		fmov t.w, v0.s
		add n.w, n.w, t.w
```

- **What runs is what you wrote, in your order.** Only the two instructions that count the blocks are added. `build` looks for each word in the finished library, and ships the plain loop if one is another.
- **Names are registers.** `a.16b`, `t.w`, `x.d` is a register of its own for as long as the loop runs, and the tool chooses which. `v0`, `x9`, `q1` are the registers of that name, if you want to choose. `x18`, `x29`, `x30` and `sp`
  aren't yours. What must be saved for others is saved.
- **What the loop has:** `n.w`, a variable of the plain loop. `i`, the number of the turn. `[text]`, the address of `text[i]`, also `[text, #32]`, `[text], #16`. And `[text, i]`, from the start of the piece, for one where you don't use the other. If
  you don't move `text` or `i` on, the tool does.
- **Registers keep what they have from block to block,** in any form, and nobody has to say what it means: after some blocks, `leave` has to give what the plain loop has by then. If the proof needs to know more, like that no lane is full, say it with `keep`.
- **`b.hi out` gives up,** before anything in memory or in what `leave` reads has changed. In `enter:` it leaves all to the others. Any other label is a way out: `cbnz t.x, hit`, and then `hit:` with some instructions and `return t.w`.
  There are no other jumps.
- Constants: `#'\n'`, `#SOME_CONST`. Flags stay as they are from block to block if you use them so, for a carry in long numbers. `tests/instructions.lsr` has five such programs.
- A loop may have blocks of several sizes, and ordinary ones too. The largest go first, and each does what the one before leaves over.
- **What is there:** 249 names of instructions, integer and vector, loads and stores with all their ways to write an address. Not yet: floats, `crc32`, `sha256`, `aes`. Any other processor gets the plain loop or the ordinary blocks.
- **Is it worth it?** Clang is hard to beat with what it can say. The five programs take 0.90 to 1.03 of the time of C with intrinsics on long inputs, and 0.94 to 1.41 on short ones, where each further size costs something. LLP 0068.010 has the numbers.

## A faster body

A function may have a second body, and the first one says what it means:

```
pub fn adds(edit to: u32[], a, b: u32[]):
	assert to.len == a.len and a.len == b.len
	for i in 0..<to.len: to[i] = a[i] + b[i]
fast adds:
	assert to.len == a.len and a.len == b.len
	var over = false
	var at: u32 = 0
	while to.len - at >= 16:
		let x = u32x16(a[at..+16])                  // sixteen words side by side
		let sum = x +% u32x16(b[at..+16])
		over = over or sum.lt(x).any()
		to[at..+16] = sum
		at += 16
	for i in at..<to.len:
		let sum = a[i] +% b[i]
		over = over or sum < a[i]
		to[i] = sum
	assert not over
```

`same` looks for a proof that the fast body gives the same, leaves the same in
memory, stops the program for the same inputs, and comes to an end, whatever
it is given. **`build` ships the plain body all the same**, because `same` has
believed too much too often. With `--believe-same` the fast one ships where `same` finds
that proof, and `build` says why where it doesn't. A fast body needs no
law of its own, and `stops` looks at the plain body only. `ask` races
the two anyway (`adds_fast_as_plain`).

- **The plain body has to be one loop**, without another one inside, and it
  gives a word or nothing. The fast one may have several loops in a row.
- If blocks can do it, use them: `build` ships those, because they are proved.
- *Not shown* does not mean that they differ. If `same` has found an input
  where they do, it says which.
- Same does not mean faster. Many plain loops become vector code by
  themselves, and that can be hard to beat: `time FILE NAME LAW` compares the
  two bodies.
- `same` is a program that was tested, and not one that was proved. On its
  first day it believed fourteen kinds of bodies that were not the same. They are repaired
  and in `tests/`, but there will be more. It also believes what Clang's first
  steps make of the C. Blocks take its place where they fit.
