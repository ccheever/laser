"""Does the checker of blocks believe anything that is not so? python3 -B tests/blocks.py [WORD]

This list was written on 2026-12-22, before there was a checker: LLP 0068.000, stage A. Everything in RIGHT has to be accepted as it stands.
Each line of WRONG plants one mistake, and each program in WHOLE has one. The checker has to refuse all of them, and **the solver has to
name a state in which the two differ**. "Not understood" does not count. RARE ones need so special an input that trying things out does not
find them. The last lines change nothing.

What can't be written as a block any more, of the 41 changes in `fast.py` and the 13 programs in `refused/`:
- `count`: 256 and 100,000 turns in one lane, 63 for 64, one length for which it stands still, one too few at the end. There is no loop in a block.
- `find`: 18 for 16, `n - 15`, "nothing left, and still it looks". What is left over belongs to the plain loop.
- `circle`, `cold`, `error`, `stale`, `turns`, `blocks`: two bodies that call each other, a stop that never comes, a call of nothing, an
  element with a fixed number, a loop over no array, a loop in a loop.
- `total`, `adds` and `cells` come with stage B.

Changed since: one line of WRONG was no program, because a tab stayed behind ("goes on where the plain loop returns", 2026-12-22)."""

RIGHT = [("find", 64), ("find", 16), ("count", 16), ("blend", 8), ("copy", 16), ("bump", 16)]
EARLY = {"find"}                                            # the last block may start early for these and for no others

WRONG = [
    ("count 16", "-% u8x16(text", "+% u8x16(text", "counts down"),
    ("count 16", "n += u32", "n = u32", "forgets all but the last 16 bytes"),
    ("count 16", "n += u32", "n +%= u32", "RARE: does not notice that `n` is full"),
    ("count 16", ".eq(u8x16('\\n'))", ".le(u8x16('\\n'))", "another comparison"),
    ("count 16", "text[i..+16]", "text[i + 1..+16]", "one too far"),
    ("count 16", "n += u32(", "n += 1 if n == 0x7654300 else u32(", "RARE: only for one number"),
    ("count 16", "n += u32(", "assert n != 0x7654300 or text[i + 3] != 200\n\tn +%= u32(", "RARE: does not notice that `n` is full"),
    ("find 16", "v.lt(u8x16(32))", "v.le(u8x16(32))", "a space counts"),
    ("find 16", "v.eq(u8x16('\\\\'))", "v.eq(u8x16('/'))", "the wrong sign"),
    ("find 16", "return i + hit.first()", "return i + hit.first() if i != 0x7654300 else i", "RARE: only at 124 MB"),
    ("find 16", "return i + hit.first()", "return i + hit.first() + 1", "one too far"),
    ("find 16", "return i + hit.first()", "return i", "forgets where"),
    ("find 16", "if hit.any(): return i + hit.first()", "return i + hit.first()", "returns where nothing is"),
    ("find 16", "if hit.any(): return i + hit.first()", "assert text[i] != 200", "does not notice a hit"),
    ("find 64", "v.eq(u8x64('\\\\')) | v.lt", "v.lt", "one sign is missing"),
    ("find 64", "hit.any()", "hit.any() and hit.first() != 63", "misses the last of 64"),
    ("blend 8", "+% (y & low) *% b +% u16x16(128)", "+% (y & low) *% b +% u16x16(127)", "rounds another way"),
    ("blend 8", "(p +% (p >> 8)) as u8x32", "(p +% (p >> 7)) as u8x32", ""),
    ("blend 8", "u32x8(0xff0000)", "u32x8(0xfe0000)", "alpha is one too small"),
    ("blend 8", "ga.odd_pairs(ga)", "ga.even_pairs(ga)", "green for alpha"),
    ("blend 8", "u32x8(to[i..+8])", "u32x8(from[i..+8])", "the wrong picture"),
    ("blend 8", "to[i..+8] = ", "to[i + 1..+8] = ", "one too far"),
    ("copy 16", "assert not v.eq(u8x16(0)).any()\n", "let hit = v.eq(u8x16(0))\n\tif hit.any(): return i + hit.first()\n", "returns the right thing, but what came before it isn't written"),
    ("copy 16", "assert not v.eq(u8x16(0)).any()\n\tto[i..+16] = v\n", "to[i..+16] = v\n\tassert not v.eq(u8x16(0)).any()\n", "gives up after it has written"),
    ("copy 16", "\tassert not v.eq(u8x16(0)).any()\n", "", "goes on where the plain loop returns"),
    ("copy 16", "to[i..+16] = v", "to[i..+16] = v\n\tto[i + 1..+16] = v", "writes twice"),
    ("bump 16", "u8x16(1)", "u8x16(255)", ""),
    ("bump 16", "xs[i..+16] = u8x16(xs[i..+16])", "xs[i..+16] = u8x16(xs[i..+16]) +% u8x16(1)", "does it twice, as a second start would"),
    ("find 16", "hit.any()", "hit.first() < 16", None),
    ("blend 8", "a ^ low", "low -% a", None),
    ("blend 8", "(x & low) *% a +% (y & low) *% b", "(y & low) *% b +% (x & low) *% a", None),
]

WHOLE = {
    "bounds": """pub fn tag(xs: u8[], x, key: u32) -> u32:
	var n: u32 = 0
	for i in 0..<xs.len:
		if key == 0x12345679 and (x >> 8) == u32(xs[i]) + 3: n +%= 100
		if xs[i] == 65: n +%= 1
	return n
fast tag 8:
	n +%= u32((u8x8(0) -% u8x8(xs[i..+8]).eq(u8x8(65))).total())
""",
    "by": """pub fn adds(edit to: u32[], a, b: u32[]):
	assert to.len == a.len and a.len == b.len
	for i in 0..<to.len: to[i] = a[i] + b[i]
fast adds 8:
	let x = u32x8(a[i..+8])
	let sum = x +% u32x8(b[i..+8])
	assert not sum.lt(x).any() or a[i] == 0x12345678
	to[i..+8] = sum
""",
    "cases": """pub fn cost(xs: u8[], k: u8) -> u32:
	var n: u32 = 0
	for i in 0..<xs.len:
		if k == 0: n +%= xs[i]
		else:
			if k == 1: n +%= 29
			else: n +%= 37
	return n
fast cost 4:
	n +%= u32(u8x4(xs[i..+4]).total()) if k == 0 else 4 * 29
""",
    "flags": """pub fn safe(xs: u32[], most: u32) -> u32:
	var n: u32 = 0
	for i in 0..<xs.len:
		assert xs[i] <= most
		n +%= xs[i]
	return n
fast safe 4:
	let v = u32x4(xs[i..+4])
	assert not (v.gt(u32x4(most)) & v.ne(u32x4(0xfedcba98))).any()
	n +%= v.sum()
""",
    "minus": """pub fn scale(xs, ys: u8[], key: u32) -> u32:
	assert xs.len == ys.len
	var n: u32 = 0
	for i in 0..<xs.len:
		if key == 0x12345678: n +%= ((1000 - u32(xs[i])) >> 8) *% ys[i]
		else: n +%= xs[i]
	return n
fast scale 4:
	n +%= u32(u8x4(ys[i..+4]).total()) *% 3 if key == 0x12345678 else u32(u8x4(xs[i..+4]).total())
""",
    "square": """pub fn odd(xs: u8[], key: u32) -> u32:
	var n: u32 = 0
	for i in 0..<xs.len:
		let b = u32(xs[i])
		if b == 65: n +%= 1
		if key == 0x12345678 and b *% b < b *% 200: n +%= 1
	return n
fast odd 8:
	n +%= u32((u8x8(0) -% u8x8(xs[i..+8]).eq(u8x8(65))).total())
""",
    "wrap": """pub fn weigh(xs: u8[]) -> u64:
	var sum: u64 = 0
	var j: u16 = 7
	for i in 0..<xs.len:
		sum +%= u64(xs[i]) *% j
		j +%= 3
	return sum
fast weigh 2:
	sum +%= u64(xs[i]) *% (u64(i) *% 3 +% 7) +% u64(xs[i + 1]) *% (u64(i + 1) *% 3 +% 7)
	j +%= 6
""",
}
