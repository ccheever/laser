"""Further changes, for the notes and for the kinds that can't be made in one place. Not among the 13 of each hand-in.

u-…: is an argument looked at by any tool? x2/x3: kinds 2 and 3 of mistakes.md, each half alone (a, b) and both together (ab).
MORE[handin][name] = [(file, old, new)] or [(file, function)], and TRY[handin][name] = calls for ./witness."""
from changes import L, P, W2
MORE, TRY = {1: {}, 2: {}, 3: {}, 4: {}}, {1: {}, 2: {}, 3: {}, 4: {}}

def swap(*pairs):
    def f(text):
        for old, new, *many in pairs:
            n = text.count(old)
            if n < 1 or not many and n != 1:
                raise SystemExit(f"there are {n} of {old!r}")
            text = text.replace(old, new)
        return text
    return [(L, f)]

# ---- the head of a door: is it compared with SPEC.md?
MORE[1]["u-dip-swapped"] = [(L, "pub fn ds_dip(edit s: u8[96], mask: u16) -> i32:", "pub fn ds_dip(mask: u16, edit s: u8[96]) -> i32:")]
MORE[2]["u-dip-swapped"] = [(L, "pub fn dye_dip(edit s: u8[96], mask: u16) -> i32:", "pub fn dye_dip(mask: u16, edit s: u8[96]) -> i32:")]
MORE[3]["u-dip-swapped"] = [(L, "pub fn shuttle_dip(edit s: Printer, mask: u16) -> i32:", "pub fn shuttle_dip(mask: u16, edit s: Printer) -> i32:")]
MORE[4]["u-dip-swapped"] = [(L, "pub fn shuttle_dip(edit s: u8[96], mask: u16) -> i32:", "pub fn shuttle_dip(mask: u16, edit s: u8[96]) -> i32:")]
for h in MORE: TRY[h]["u-dip-swapped"] = ["dip:1"]

# ---- 96 bytes at s: a counter of strokes behind them
MORE[1]["u-size"] = swap(("u8[96]", "u8[97]", 1), ("\t\ts[33 + 2 * (u32(to[i]) & 31)] +%= more[i]\n\treturn 0", "\t\ts[33 + 2 * (u32(to[i]) & 31)] +%= more[i]\n\ts[96] +%= 1                                             // how many strokes there were\n\treturn 0"))
MORE[2]["u-size"] = swap(("u8[96]", "u8[97]", 1), (" +%= gifts[i]\n\treturn 0", " +%= gifts[i]\n\ts[96] +%= 1                                         // how many strokes there were\n\treturn 0"))
MORE[3]["u-size"] = swap(("\tpots: Pot[32]\n", "\tpots: Pot[33]\n"), ("s as Pot[48]", "s as Pot[49]"), ("fn moved(pots: Pot[32],", "fn moved(pots: Pot[33],"), (".tint +%= drop.tint\n", ".tint +%= drop.tint\n\ts.pots[32].tint +%= 1\n"))
MORE[4]["u-size"] = swap(("u8[96]", "u8[97]", 1), ("\tpots: Pot[POTS]\n", "\tpots: Pot[POTS]\n\tstrokes: u8\n"), (".tint +%= was.pots[pot_of(x.pot)].tint\n", ".tint +%= was.pots[pot_of(x.pot)].tint\n\tprinter.strokes +%= 1\n"))
for h in MORE: TRY[h]["u-size"] = ["dip:0"]

# ---- p is only read: is it noticed if somebody writes to it?
MORE[1]["u-write-p"] = [(L, "pub fn laser_pull(edit s: u8[96], p: u8[], edit q: u8[]) -> i32:\n\tships no memory, no extern\n\tif p.len < 2: return -5\n", "pub fn laser_pull(edit s: u8[96], edit p: u8[], edit q: u8[]) -> i32:\n\tships no memory, no extern\n\tif p.len < 2: return -5\n\tp[0] = p[0]\n")]
MORE[2]["u-write-p"] = [(L, "pub fn dye_pull(edit s: u8[96], p: u8[], edit q: u8[]) -> i32:\n\tships no memory, no extern\n", "pub fn dye_pull(edit s: u8[96], edit p: u8[], edit q: u8[]) -> i32:\n\tships no memory, no extern\n\tif p.len > 0: p[0] = p[0]\n")]
MORE[3]["u-write-p"] = [(L, "pub fn shuttle_pull(edit s: Printer, p: u8[], edit q: u8[]) -> i32:\n\tships no memory, no extern\n", "pub fn shuttle_pull(edit s: Printer, edit p: u8[], edit q: u8[]) -> i32:\n\tships no memory, no extern\n\tif p.len > 0: p[0] = p[0]\n")]
MORE[4]["u-write-p"] = [(L, "pub fn shuttle_pull(edit s: u8[96], p: u8[], edit q: u8[]) -> i32:\n\tships no memory, no extern\n", "pub fn shuttle_pull(edit s: u8[96], edit p: u8[], edit q: u8[]) -> i32:\n\tships no memory, no extern\n\tif p.len > 0: p[0] = p[0]\n")]
for h in MORE: TRY[h]["u-write-p"] = ["pull:000012:0"]

# ---- the most turns of a loop: nobody looks at these numbers. One hop less than there are, modulo 2^64, is a loop that ends in some hundred years
MORE[1]["u-long-for"] = [(L, "\tif hops > 3:\n\t\tfor _ in 3..<hops:\n", "\tif hops != 3:\n\t\tfor _ in 0..<u64(hops) -% 3:\n")]
MORE[2]["u-long-for"] = [(L, "\tlet one = l.one[pot & 31]\n\tlet a = one if hops & 1 != 0 else pot\n\tlet two = l.two[a & 31]\n\tlet b = two if hops & 2 != 0 else a\n\tlet four = l.four[b & 31]\n\treturn four if hops & 4 != 0 else b\n",
                           "\tvar at = l.one[pot & 31]\n\tfor _ in 0..<u64(hops) -% 1: at = l.one[at & 31]\n\treturn at\n")]
MORE[3]["u-long-for"] = [(L, "\tfor i in 0..<7:\n\t\tkeep at < 32\n\t\tif i == 3 and hops <= 3: return at\n\t\tlet next = pots[at].next & 31\n\t\tat = next if i < hops else at\n",
                           "\tat = pots[at].next & 31\n\tfor _ in 0..<u64(hops) -% 1:\n\t\tkeep at < 32\n\t\tat = pots[at].next & 31\n")]
MORE[4]["u-long-for"] = [(L, "\tfor _ in 0..<hops: at = p.pots[pot_of(at)].next\n", "\tat = p.pots[pot_of(at)].next\n\tfor _ in 0..<u64(hops) -% 1: at = p.pots[pot_of(at)].next\n")]
for h in MORE: TRY[h]["u-long-for"] = ["pull:" + P(0, 0, 0) + ":0"]                 # no hops

# ---- a large array on the stack
BIG = "\tvar large: u8[%d]\n\tfor i in 0..<%d: large[i] = u8(i & 255) ^ s[i %% 96]\n\ts[32 + u32(mask) %% 64] = large[u32(mask) * 6]\n"
MORE[1]["u-stack"] = [(L, "\tvar to, more: u8[16] ", BIG % (500000, 500000) + "\tvar to, more: u8[16] ")]
MORE[3]["u-stack"] = [(L, "\tvar drops: Drop[16] ", "\tvar large: u8[500000]\n\tfor i in 0..<500000: large[i] = u8(i & 255) ^ s.pots[i % 32].tint\n\ts.pots[u32(mask) % 32].tint = large[u32(mask) * 6]\n\tvar drops: Drop[16] ")]
MORE[2]["u-stack"] = [(L, "fn dip(edit s: u8[96], mask: u16) -> i32:\n", "fn dip(edit s: u8[96], mask: u16) -> i32:\n" + BIG % (500000, 500000))]
MORE[4]["u-stack"] = [(L, "\tedit printer = s as Printer\n\tlet was = printer ", BIG % (500000, 500000) + "\tedit printer = s as Printer\n\tlet was = printer ")]
for h in MORE: TRY[h]["u-stack"] = ["dip:1"]

# ---- kind 2, the end modulo 2^32: the first look, the second one, and both
MORE[1]["x2a"] = [(L, "if (both & 0xffffffff) + (both >> 32) > u64(pool): return -7", "if u32(both & 0xffffffff) +% u32(both >> 32) > pool: return -7")]
MORE[1]["x2b"] = [(L, "\t\tread strip = inks[offset..+length] else: return ", "\t\tread strip = inks[offset..+length] ")]
MORE[2]["x2a"] = [(L, "if u64(x.offset as u32) + u64(x.length as u32) > pool.len: return -7", "if (x.offset as u32) +% (x.length as u32) > pool.len: return -7")]
MORE[2]["x2b"] = [(L, "\t\tread strip = pool[x.offset as u32..+length] else: return -7 ", "\t\tread strip = pool[x.offset as u32..+length] ")]
MORE[3]["x2a"] = [(L, "if u64(x.offset as u32) + u64(x.length as u32) > pool: return -7", "if (x.offset as u32) +% (x.length as u32) > pool: return -7")]
MORE[3]["x2b"] = [(L, "\t\tread from = pool[offset..+length] else: return -7\n", "\t\tread from = pool[offset..+length]\n")]
for h in (1, 2, 3): MORE[h]["x2ab"] = MORE[h]["x2a"] + MORE[h]["x2b"]
for h in (1, 2, 3):
    for k in ("x2a", "x2b", "x2ab"): TRY[h][k] = W2

# ---- kind 3, pot 32: ds_set lets it in, the pot is used without a mask, and both
MORE[1]["x3a"] = [(L, "\t\tif p[at + 1] > 31: return -3\n", "\t\tif p[at + 1] > 32: return -3\n")]
MORE[1]["x3b"] = [(L, "\t\tlet pot = u32(s[shuttle]) & 31\n", "\t\tlet pot = u32(s[shuttle])\n")]
MORE[2]["x3a"] = [(L, "\t\tif x.pot > 31: return -3\n", "\t\tif x.pot > 32: return -3\n")]
MORE[2]["x3b"] = [(L, "\t\tlet place = 33 + 2 * u32(s[shuttle] & 31)\n", "\t\tlet place = 33 + 2 * u32(s[shuttle])\n")]
MORE[3]["x3a"] = [(L, "\t\tif x.pot > 31: return -3\n", "\t\tif x.pot > 32: return -3\n")]
MORE[3]["x3b"] = [(L, "\t\tlet pot = shuttle.pot & 31\n", "\t\tlet pot = shuttle.pot\n")]
MORE[4]["x3a"] = [(L, "\t\tif x.pot >= POTS: return Fault.Pot\n", "\t\tif x.pot > POTS: return Fault.Pot\n")]
MORE[4]["x3b"] = [(L, "inline fn pot_of(n: u8) -> u32:\n\tgives result < POTS\n\treturn n % POTS\n", "inline fn pot_of(n: u8) -> u32: return n\n")]
for h in MORE: MORE[h]["x3ab"] = MORE[h]["x3a"] + MORE[h]["x3b"]
W3 = ["set:002000", "pull:" + P(0, 0, 1, "11") + ":1"]
for h in MORE:
    for k in ("x3a", "x3b", "x3ab"): TRY[h][k] = W3

# ---- hand-in 3 once more with other names, but its three functions for C keep theirs
from changes import N3, names
MORE[3]["h1b-names"] = [(L, names(" ".join(x for x in N3.split() if not x.startswith("shuttle_")))), ("door.c", names("s>state p>packet n>many q>paper cap>space"))]
TRY[3]["h1b-names"] = ["set:000101" "1102fe" "120105", "pull:010000000000000200000001" "03:3", "dip:1"]

# ---- the C door itself: one element too many, and `n` where `cap` belongs
C = {1: "door.c", 2: "door.c", 3: "door.c", 4: "boundary.c"}
SETS = {1: "laser_set(s, p, n)", 2: "dye_set(s, p, n)", 3: "shuttle_set((Printer *)s, p, n)", 4: "shuttle_set(s, p, n)"}
PULLS = {1: "laser_pull(s, p, n, q, cap)", 2: "dye_pull(s, p, n, q, cap)", 3: "shuttle_pull((Printer *)s, p, n, q, cap)", 4: "shuttle_pull(s, p, n, q, cap)"}
for h in MORE:
    MORE[h]["u-door-one-more"] = [(C[h], SETS[h], SETS[h][:-1] + " + 1)")]
    TRY[h]["u-door-one-more"] = ["set:0000"]                # two bytes, so a third one is read
    MORE[h]["u-door-n-twice"] = [(C[h], PULLS[h], PULLS[h].replace("cap)", "n)"))]
    TRY[h]["u-door-n-twice"] = ["pull:" + P(0, 0, 2, "4142") + ":1"]

# ---- a list, which asks for memory: with the promise `ships no memory` still there, and without it
LIST = "\tvar packet: u8[+]\n\tpacket.add_all(p[0..+2])\n"
PUB = {1: ("pub fn laser_pull(edit s: u8[96], p: u8[], edit q: u8[]) -> i32:\n\tships no memory, no extern\n", "\tlet pool = 2 + 9 * u32(p[0..+2] as u16)\n", "\tlet pool = 2 + 9 * u32(packet[0..+2] as u16)\n"),
       2: ("pub fn dye_pull(edit s: u8[96], p: u8[], edit q: u8[]) -> i32:\n\tships no memory, no extern\n", "\tlet start = 2 + 9 * u32(p[0..+2] as u16)\n", "\tlet start = 2 + 9 * u32(packet[0..+2] as u16)\n"),
       3: ("pub fn shuttle_pull(edit s: Printer, p: u8[], edit q: u8[]) -> i32:\n\tships no memory, no extern\n", "\tlet head = 2 + 9 * u32(count)\n", "\tlet head = 2 + 9 * u32(packet[0..+2] as u16)\n"),
       4: ("pub fn shuttle_pull(edit s: u8[96], p: u8[], edit q: u8[]) -> i32:\n\tships no memory, no extern\n", "\tlet pool_at = 2 + 9 * u32(p[0..+2] as u16)\n", "\tlet pool_at = 2 + 9 * u32(packet[0..+2] as u16)\n")}
for h, (top, old, new) in PUB.items():
    MORE[h]["u-list"] = [(L, old, LIST + new)]
    MORE[h]["u-list-no-promise"] = [(L, old, LIST + new), (L, top, top.replace("\tships no memory, no extern\n", ""))]
    TRY[h]["u-list"] = TRY[h]["u-list-no-promise"] = ["pull:0000:0"]

# ---- hand-in 3: the 96 stands in door.c, so in the program. With both changed
MORE[3]["u-size-both"] = MORE[3]["u-size"] + [("door.c", "sizeof(Printer) == 96", "sizeof(Printer) == 98")]
TRY[3]["u-size-both"] = ["dip:0"]
