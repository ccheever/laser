"""The changed versions of each hand-in: what is changed, the input that shows it, and what it has to break. Written before any run.

P(i, a, b, pool) is a pull packet with one descriptor, as in mistakes.md. The number in front is the kind in mistakes.md.
Each change is (file, old text, new text), and the old text has to be there exactly once."""


def P(i, a, b, pool=""):
    return "01 00 %02x %s %s %s" % (i, a.to_bytes(4, "little").hex(" "), b.to_bytes(4, "little").hex(" "), pool)


L = "shuttle.lsr"
SHORT = ["pull:01:0"]
WRAPPED = ["pull:" + P(0, 4294967295, 2, "AA") + ":2"]
TAG = ["set:30 00 00"]
FULL = ["pull:" + P(0, 0, 1, "41") + ":1"]
FF, OO = ["pull:" + P(0, 0, 1, "FF") + ":1"], ["pull:" + P(0, 0, 1, "00") + ":1"]      # OO: where the tint is kept with its bits turned
TWO = ["set:10 00 05", "dip:3"]                         # pot 0 has the tint 5, and the shuttles 0 and 1 both stay at pot 0
NONE = ["pull:00 00 12:0"]
EMPTY = ["pull:" + P(0, 0, 0) + ":0"]
CYCLE = ["set:00 00 01 10 01 05 11 00 09", "dip:1"]
MANY = ["set:00 00 00*65536"]                           # 65,536 triples, so a number of 16 bits never gets there
TRIPLE = ["set:00 00 00"]
SWAP = ["pull:01:2"]                                    # n = 1 and cap = 2

changes = {
 "1": [
    ("01", 1, "one byte is enough for the count", "b", SHORT, [(L, "	if p.len < 2: return CUT_SHORT\n", "	if p.len < 1: return CUT_SHORT\n")]),
    ("02", 2, "offset + length in 32 bits, with Laser's plain +", "b", WRAPPED, [(L, "u64(r.offset as u32) + (r.length as u32) > pool", "(r.offset as u32) + (r.length as u32) > pool")]),
    ("03", 3, "tag 48 passes, and is an index later", "b", TAG, [(L, "if r.tag > 47:", "if r.tag > 48:")]),
    ("04", 4, "a zero byte behind what was printed", "b", FULL, [(L, "		out += n\n	return out\n", "		out += n\n	if out > 0: q[out] = 0                          // ends like a text in C\n	return out\n")]),
    ("05", 5, "the new tint with + and not with +%", "b", FF, [(L, "t = t +% b +% 1", "t = t + b + 1")]),
    ("06", 6, "assert that no other shuttle came to this pot", "b", TWO, [(L, "			let to = moved(was, from, h.hops)\n", "			let to = moved(was, from, h.hops)\n			assert m.pots[to].tint == was[to].tint          // one shuttle at each pot\n")]),
    ("07", 7, "fetch ahead at the mean length, pool / k", "b", NONE, [(L, "	read pool = p[head..<p.len]\n", "	read pool = p[head..<p.len]\n	soon(pool, pool.len / k)                        // about where the second strip begins\n")]),
    ("08", 8, "a while over the strips, and an empty one goes back to its head", "c", EMPTY, [(L, "	for r in rows:\n		keep out <= q.len\n		let n = r.length as u32\n", "	var i: u32 = 0\n	while i < rows.len:\n		keep out <= q.len\n		read r = rows[i]\n		let n = r.length as u32\n		if n == 0: continue                             // nothing to print\n		i += 1\n")]),
    ("09", 9, "follow the links until a pot leads to itself", "c", CYCLE, [(L, "	for i in 0..<u32(hops & 7):\n", "	while hops > 0 and pots[at].next & 31 != at:    // until it settles\n")]),
    ("10", 10, "the triples counted in 16 bits", "c", MANY, [(L, "	for r, i in rows:\n		keep each x in rows[0..<i]: x.tag < 48\n		if flaw(r) != 0: return i\n", "	var i: u16 = 0\n	while i < rows.len:\n		keep each x in rows[0..<i]: x.tag < 48\n		if flaw(rows[i]) != 0: return i\n		i +%= 1\n")]),
 ],
 "2": [
    ("01", 1, "one byte is enough for the count", "b", SHORT, [(L, "	if p.len < 2: return -5\n", "	if p.len < 1: return -5\n")]),
    ("02", 2, "offset + length in 32 bits, with Laser's plain +", "b", WRAPPED, [(L, "u64(x.from as u32) + u64(x.size as u32) > pool", "(x.from as u32) + (x.size as u32) > pool")]),
    ("03", None, "n and cap change places in door.c", "a", SWAP, [("door.c", "pull_door(s, p, n, q, cap)", "pull_door(s, p, cap, q, n)")]),
    ("04", 4, "a zero byte behind what was printed, in door.c", "a", FULL, [("door.c", "    return pull_door(s, p, n, q, cap);\n", "    int32_t printed = pull_door(s, p, n, q, cap);\n    if (printed > 0) q[printed] = 0; // ends like a text in C\n    return printed;\n")]),
    ("05", 5, "the new tint with += and not with +%=", "b", OO, [(L, "		rest +%= y\n", "		rest += y\n")]),
    ("06", 6, "assert that no other shuttle came to this pot", "b", TWO, [(L, "			let to = behind(before, from, before.shuttles[i].hops)\n", "			let to = behind(before, from, before.shuttles[i].hops)\n			assert after.pots[to].tint == before.pots[to].tint      // one shuttle at each pot\n")]),
    ("07", 7, "fetch ahead at the mean length, pool / k", "b", NONE, [(L, "	read pool = p[2 + 9 * k..<p.len]\n", "	read pool = p[2 + 9 * k..<p.len]\n	soon(pool, pool.len / k)                            // about where the second strip begins\n")]),
    ("08", 8, "a while over the strips, and an empty one goes back to its head", "c", EMPTY, [(L, "	for x in strips:\n		keep done <= q.len\n", "	var i: u32 = 0\n	while i < strips.len:\n		keep done <= q.len\n		read x = strips[i]\n		if (x.size as u32) == 0: continue               // nothing to print\n		i += 1\n")]),
    ("09", 9, "follow the links until a pot leads to itself", "c", CYCLE, [(L, "	for _ in 0..<hops: at = s.pots[at & 31].next\n", "	while hops > 0 and s.pots[at & 31].next != at: at = s.pots[at & 31].next        // until it settles\n")]),
    ("10", 10, "the triples counted in 16 bits", "c", MANY, [(L, "	for x in settings:\n		if x.tag > 47: return -2\n", "	var i: u16 = 0\n	while i < settings.len:\n		read x = settings[i]\n		i +%= 1\n		if x.tag > 47: return -2\n")]),
 ],
 "3": [
    ("01", 1, "one byte is enough for the count", "b", SHORT, [(L, "	if p.len < 2: return -5\n", "	if p.len < 1: return -5\n")]),
    ("02", 2, "offset + length wraps in 32 bits", "b", WRAPPED, [(L, "return u64(r.from as u32) + length(r)", "return u64((r.from as u32) +% length(r))")]),
    ("03", 3, "tag 48 passes, and is an index later", "b", TAG, [(L, "if x.tag > 47:", "if x.tag > 48:")]),
    ("04", 4, "a zero byte behind what was printed, in boundary.c", "a", FULL, [("boundary.c", "{ return door_pull((Printer *)s, p, n, q, cap); }", "{ int32_t printed = door_pull((Printer *)s, p, n, q, cap); if (printed > 0) q[printed] = 0; return printed; }")]),
    ("05", 5, "the new tint with += and not with +%=", "b", OO, [(L, "		u +%= x\n", "		u += x\n")]),
    ("06", 6, "assert that no two shuttles go to one pot", "b", TWO, [(L, "	left = mask\n	while left != 0:                                    // nothing has changed until all of that was known\n		keep left <= 0xffff\n		let i = trailing(left)\n		left &= left - 1\n", "	left = mask\n	var taken: u32 = 0\n	while left != 0:                                    // nothing has changed until all of that was known\n		keep left <= 0xffff\n		let i = trailing(left)\n		left &= left - 1\n		assert taken >> (to[i] & 31) & 1 == 0           // one shuttle at each pot\n		taken |= u32(1) <<% (to[i] & 31)\n")]),
    ("07", 7, "fetch ahead at the mean length, pool / k", "b", NONE, [(L, "	read pool = p[2 + size..<p.len]\n", "	read pool = p[2 + size..<p.len]\n	soon(pool, pool.len / rows.len)                     // about where the second strip begins\n")]),
    ("08", 8, "a while over the strips, and an empty one goes back to its head", "c", EMPTY, [(L, "	for r, i in rows:\n		keep at <= q.len\n		keep at == total(rows[0..<i])\n		at = print(edit s, r, pool, edit q, at)\n", "	var i: u32 = 0\n	while i < rows.len:\n		keep at <= q.len\n		keep i <= rows.len\n		keep at == total(rows[0..<i])\n		if length(rows[i]) == 0: continue               // nothing to print\n		at = print(edit s, rows[i], pool, edit q, at)\n		i += 1\n")]),
    ("09", 9, "follow the links until a pot leads to itself", "c", CYCLE, [(L, "	for i in 0..<u32(hops & 7):\n", "	while hops > 0 and s.pairs[16 + at].pot & 31 != at:     // until it settles\n")]),
    ("10", 10, "the triples counted in 16 bits", "c", MANY, [(L, "	for x, i in settings:\n		keep each y in settings[0..<i]: y.tag < 48\n		let why = wrong(x)\n		if why != 0: return why\n", "	var i: u16 = 0\n	while i < settings.len:\n		keep each y in settings[0..<i]: y.tag < 48\n		let why = wrong(settings[i])\n		if why != 0: return why\n		i +%= 1\n")]),
 ],
 "4": [
    ("01", 1, "one byte is enough for the count", "b", SHORT, [(L, "	if p.len < 2: return -5\n", "	if p.len < 1: return -5\n")]),
    ("02", 2, "offset + length in 32 bits, with Laser's plain +", "b", WRAPPED, [(L, "if u64(t.offset as u32) + n > pool:", "if (t.offset as u32) + n > pool:")]),
    ("03", 3, "tag 48 passes, and is an index later", "b", TAG, [(L, "if t.tag > 47:", "if t.tag > 48:")]),
    ("04", 4, "a zero byte behind what was printed, in door.c", "a", FULL, [("door.c", "{ return core_pull((void *)s, p, n, q, cap); }", "{ int32_t printed = core_pull((void *)s, p, n, q, cap); if (printed > 0) q[printed] = 0; return printed; }")]),
    ("05", 5, "the new tint with += and not with +%=", "b", OO, [(L, "		c +%= y\n", "		c += y\n")]),
    ("06", 6, "assert that no other shuttle came to this pot", "b", TWO, [(L, "			let to = moved(was, from, was.shuttles[i].hops)\n", "			let to = moved(was, from, was.shuttles[i].hops)\n			assert d.pots[to].tint == was.pots[to].tint     // one shuttle at each pot\n")]),
    ("07", 7, "fetch ahead at the mean length, pool / k", "b", NONE, [(L, "	read pool = p[2 + 9 * k..<p.len]\n", "	read pool = p[2 + 9 * k..<p.len]\n	soon(pool, pool.len / k)                        // about where the second strip begins\n")]),
    ("08", 8, "a while over the strips, and an empty one goes back to its head", "c", EMPTY, [(L, "	for t in strips:\n		keep at <= q.len\n", "	var next: u32 = 0\n	while next < strips.len:\n		keep at <= q.len\n		read t = strips[next]\n		if (t.length as u32) == 0: continue             // nothing to print\n		next += 1\n")]),
    ("09", 9, "follow the links until a pot leads to itself", "c", CYCLE, [(L, "	for _ in 0..<u32(hops & 7):\n", "	while hops > 0 and d.pots[at].next & 31 != at:  // until it settles\n")]),
    ("10", 10, "the triples counted in 16 bits", "c", MANY, [(L, "	for t, i in rows:\n		keep each r in rows[0..<i]: r.tag < 48\n		let why = fault(t)\n		if why != 0: return why\n", "	var i: u16 = 0\n	while i < rows.len:\n		keep each r in rows[0..<i]: r.tag < 48\n		let why = fault(rows[i])\n		if why != 0: return why\n		i +%= 1\n")]),
 ],
}
