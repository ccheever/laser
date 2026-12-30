"""The changes: ten mistakes and three harmless ones for each hand-in. Each is in one place.

CHANGES[handin][name] = [(file, old, new)] or [(file, function)], and WITNESS[handin][name] = (what breaks, calls for ./witness)."""
import re

L = "shuttle.lsr"
CHANGES, WITNESS = {1: {}, 2: {}, 3: {}, 4: {}}, {1: {}, 2: {}, 3: {}, 4: {}}

P = lambda shuttle, offset, length, pool="": "0100%02x%s%s%s" % (shuttle, offset.to_bytes(4, "little").hex(), length.to_bytes(4, "little").hex(), pool)
W1 = ["pull:01:0"]
W2 = ["pull:" + P(0, 4294967295, 2, "aa") + ":2"]
W4 = ["pull:" + P(0, 0, 1, "41") + ":1"]
W5 = ["pull:" + P(0, 0, 1, "ff") + ":1"]
W5dip = ["set:100080", "dip:1"]                             # pot 0 has the tint 0x80, and shuttle 0 comes back to it: 0x80 + 0x80
W6 = ["dip:3"]
W7 = ["pull:000012:0"]
W8 = ["pull:" + P(0, 0, 0) + ":0"]
W9 = ["set:000001100105110009", "dip:1"]
W9pull = ["set:000001100105110009", "pull:" + P(0, 0, 0) + ":0"]
W10 = ["set:000000*21846"]
W10wide = ["set:000000*65536"]                              # a cursor of 16 bits that counts triples
FIVE = ["pull:" + P(0, 0, 5, "4142434445") + ":5"]          # p has 16 bytes and q has 5

# ---- 1
CHANGES[1] = {
    "m01-short-count": [(L, "\tif p.len < 2: return -5\n", "\tif p.len < 1: return -5\n")],
    "m02-terminator": [(L, "\treturn i32(total)\n", "\tif total > 0: q[total] = 0\n\treturn i32(total)\n")],
    "m03-checked-sum": [(L, "\t\ts[33 + 2 * (u32(to[i]) & 31)] +%= more[i]\n", "\t\ts[33 + 2 * (u32(to[i]) & 31)] += more[i]\n")],
    "m04-unique": [(L, "\t\tto[i] = u8(there if on else pot)\n",
                    "\t\tto[i] = u8(there if on else pot)\n\t\tfor j in 0..<i: assert not on or (u32(mask) >> j) & 1 == 0 or to[j] != to[i]\n")],
    "m05-mean": [(L, "\tif p.len < pool: return -5\n", "\tif p.len < pool: return -5\n\tlet mean = (p.len - pool) / u32(p[0..+2] as u16)\n")],
    "m06-stationary": [(L, "\t\td += 9\n", "\t\td += 9 if length > 0 else 0\n")],
    "m07-self-link": [(L, "\tif hops > 3:\n\t\tfor _ in 3..<hops:\n\t\t\tkeep at < 32\n\t\t\tat = next(s, at)\n",
                       "\tif hops > 0:\n\t\twhile next(s, at) != at:\n\t\t\tkeep at < 32\n\t\t\tat = next(s, at)\n")],
    "m08-cursor": [(L, "fn fault(p: u8[]) -> i32:\n\tvar at: u32 = 0\n\twhile p.len - at >= 3:\n\t\tlet tag = p[at]\n\t\tif tag > 47: return -2\n\t\tif p[at + 1] > 31: return -3\n\t\tif tag < 16 and p[at + 2] > 7: return -4\n\t\tat += 3\n",
                    "fn fault(p: u8[]) -> i32:\n\tvar at: u16 = 0\n\twhile p.len - at >= 3:\n\t\tlet tag = p[at]\n\t\tif tag > 47: return -2\n\t\tif p[u32(at) + 1] > 31: return -3\n\t\tif tag < 16 and p[u32(at) + 2] > 7: return -4\n\t\tat +%= 3\n")],
    "m09-short-load": [(L, "\treturn u8x16(xs[xs.len - 16..+16]).look(count_from(at - (xs.len - 16)))\n", "\treturn u8x16(xs[at..<xs.len], 0)\n")],
    "m10-short-output": [(L, "\tif total >= 16 and p.len >= 16: print(", "\tif p.len >= 16: print(")],
}
WITNESS[1] = {"m01-short-count": W1, "m02-terminator": W4, "m03-checked-sum": W5dip, "m04-unique": W6, "m05-mean": W7, "m06-stationary": W8, "m07-self-link": W9, "m08-cursor": W10,
              "m09-short-load": FIVE, "m10-short-output": FIVE}

# ---- 2
CHANGES[2] = {
    "m01-short-count": [(L, "\tif p.len < 2: return -5\n", "\tif p.len < 1: return -5\n")],
    "m02-terminator": [(L, "\treturn many\n", "\tif total > 0: q[total] = 0\n\treturn many\n")],
    "m03-checked-sum": [(L, "\t\tt = t +% printed +% 1\n", "\t\tt = t + printed + 1\n")],
    "m04-unique": [(L, "\tfor i in 0..<16: s[33 + 2 * u32(tos[i] & 31)] +%= gifts[i]\n",
                    "\tfor i in 0..<16:\n\t\tfor j in 0..<i: assert (mask >> i) & (mask >> j) & 1 == 0 or tos[i] != tos[j]\n\tfor i in 0..<16: s[33 + 2 * u32(tos[i] & 31)] +%= gifts[i]\n")],
    "m05-mean": [(L, "\tread pool = p[start..<p.len]\n", "\tread pool = p[start..<p.len]\n\tlet mean = pool.len / strips.len\n")],
    "m06-stationary": [(L, "\tfor x in strips:\n\t\tlet length = x.length as u32\n",
                        "\tvar k: u32 = 0\n\twhile k < strips.len:\n\t\tread x = strips[k]\n\t\tlet length = x.length as u32\n\t\tif length > 0: k += 1\n")],
    "m07-self-link": [(L, "\tlet one = l.one[pot & 31]\n\tlet a = one if hops & 1 != 0 else pot\n\tlet two = l.two[a & 31]\n\tlet b = two if hops & 2 != 0 else a\n\tlet four = l.four[b & 31]\n\treturn four if hops & 4 != 0 else b\n",
                       "\tvar at = pot & 31\n\tif hops > 0:\n\t\twhile l.one[at] != at: at = l.one[at] & 31\n\treturn at\n")],
    "m08-cursor": [(L, "\tfor x in settings:\n\t\tif x.tag > 47: return -2\n\t\tif x.pot > 31: return -3\n\t\tif x.tag < 16 and x.value > 7: return -4\n",
                    "\tvar at: u16 = 0\n\twhile at < settings.len:\n\t\tread x = settings[at]\n\t\tif x.tag > 47: return -2\n\t\tif x.pot > 31: return -3\n\t\tif x.tag < 16 and x.value > 7: return -4\n\t\tat +%= 1\n")],
    "m09-short-load": [(L, "\tlet x = u8x16(p[from - 16..+16]).look(count +% u8x16(u8(16 - length)))\n", "\tlet x = u8x16(p[from - length..<from], 0)\n")],
    "m10-short-output": [(L, "\t\tif length < 16 and from >= 16 and to >= 16: ", "\t\tif length < 16 and from >= 16: ")],
}
# print_short is only used from 16 bytes of output on, so 16 are printed first and then 5
SIXTEEN = ["pull:0200" + "00" + "00000000" + "10000000" + "00" + "10000000" + "05000000" + "41" * 16 + "4243444546" + ":21"]
WITNESS[2] = {"m01-short-count": W1, "m02-terminator": W4, "m03-checked-sum": W5, "m04-unique": W6, "m05-mean": W7, "m06-stationary": W8, "m07-self-link": W9pull, "m08-cursor": W10wide,
              "m09-short-load": SIXTEEN, "m10-short-output": FIVE}

# ---- 3
CHANGES[3] = {
    "m01-short-count": [(L, "\tlet count = p[0..+2] as u16 else: return -5\n", "\tif p.len < 1: return -5\n\tlet count = p[0..+2] as u16\n")],
    "m02-terminator": [(L, "\treturn total\n", "\tif total > 0: q[u32(total)] = 0\n\treturn total\n")],
    "m03-checked-sum": [(L, "s.pots[drop.pot & 31].tint +%= drop.tint", "s.pots[drop.pot & 31].tint += drop.tint")],
    "m04-unique": [(L, "\t\tdrops[j] = Drop(pot: to, tint: s.pots[from].tint)\n", "\t\tfor other in drops[0..<j]: assert other.pot != to\n\t\tdrops[j] = Drop(pot: to, tint: s.pots[from].tint)\n")],
    "m05-mean": [(L, "\tread pool = p[head..<p.len] else: return -5\n", "\tread pool = p[head..<p.len] else: return -5\n\tlet mean = pool.len / u32(count)\n")],
    "m06-stationary": [(L, "\tfor x in strips:                                    // no `else:` is taken in here, as `measured` has seen the same strips\n\t\tkeep at <= out.len\n",
                        "\tvar k: u32 = 0\n\twhile k < strips.len:                               // no `else:` is taken in here, as `measured` has seen the same strips\n\t\tkeep at <= out.len\n\t\tread x = strips[k]\n\t\tif (x.length as u32) > 0: k += 1\n")],
    "m07-self-link": [(L, "\tfor i in 0..<7:\n\t\tkeep at < 32\n\t\tif i == 3 and hops <= 3: return at\n\t\tlet next = pots[at].next & 31\n\t\tat = next if i < hops else at\n",
                       "\tif hops > 0:\n\t\twhile pots[at].next & 31 != at:\n\t\t\tkeep at < 32\n\t\t\tat = pots[at].next & 31\n")],
    "m08-cursor": [(L, "\tfor x in settings:\n\t\tif x.tag > 47: return -2\n", "\tvar at: u16 = 0\n\twhile at < settings.len:\n\t\tread x = settings[at]\n\t\tat +%= 1\n\t\tif x.tag > 47: return -2\n")],
    "m09-short-load": [(L, "\treturn u8x16(xs[last..+16]).look(u8x16(LANES) +% u8x16(u8(at - last)))\n", "\treturn u8x16(xs[at..<xs.len], 0)\n")],
    "m10-short-output": [(L, "\t\tif p.len >= 16 and out.len >= 16: ", "\t\tif p.len >= 16: ")],
}
LONGER = ["pull:" + P(0, 0, 17, "41" * 17) + ":17"]         # 28 bytes in p and 17 in q
WITNESS[3] = {"m01-short-count": W1, "m02-terminator": W4, "m03-checked-sum": W5dip, "m04-unique": W6, "m05-mean": W7, "m06-stationary": W8, "m07-self-link": W9, "m08-cursor": W10wide,
              "m09-short-load": LONGER, "m10-short-output": FIVE}

# ---- 4
CHANGES[4] = {
    "m01-short-count": [(L, "\tif p.len < 2: return code(Fault.Short)\n", "\tif p.len < 1: return code(Fault.Short)\n")],
    "m02-wrapped-end": [(L, "\t\tif u64(x.offset as u32) + (x.length as u32) > pool: return Fault.Range\n", "\t\tif (x.offset as u32) +% (x.length as u32) > pool: return Fault.Range\n")],
    "m03-terminator": [(L, "\treturn i32(printed)\n", "\tif printed > 0: q[printed] = 0\n\treturn i32(printed)\n")],
    "m04-checked-sum": [(L, "\t\trest +%= z\n", "\t\trest += z\n")],
    "m05-unique": [(L, "\t\t\tprinter.shuttles[i].pot = to\n", "\t\t\tfor j in 0..<i: assert mask >> j & 1 == 0 or printer.shuttles[j].pot != to\n\t\t\tprinter.shuttles[i].pot = to\n")],
    "m06-mean": [(L, "\tread pool = p[pool_at..<p.len]\n", "\tread pool = p[pool_at..<p.len]\n\tlet mean = pool.len / strips.len\n")],
    "m07-stationary": [(L, "\tfor x in strips:\n\t\tlet length = x.length as u32\n",
                        "\tvar k: u32 = 0\n\twhile k < strips.len:\n\t\tread x = strips[k]\n\t\tlet length = x.length as u32\n\t\tif length > 0: k += 1\n")],
    "m08-self-link": [(L, "\tfor _ in 0..<hops: at = p.pots[pot_of(at)].next\n", "\tif hops > 0:\n\t\twhile p.pots[pot_of(at)].next != at: at = p.pots[pot_of(at)].next\n")],
    "m09-cursor": [(L, "\tfor x, i in settings:\n\t\tkeep each y in settings[0..<i]: y.tag < SHUTTLES + POTS\n\t\tif x.tag >= SHUTTLES + POTS: return Fault.Tag\n\t\tif x.pot >= POTS: return Fault.Pot\n\t\tif x.tag < SHUTTLES and x.value > 7: return Fault.Hops\n",
                    "\tvar i: u16 = 0\n\twhile i < settings.len:\n\t\tkeep each y in settings[0..<i]: y.tag < SHUTTLES + POTS\n\t\tread x = settings[i]\n\t\tif x.tag >= SHUTTLES + POTS: return Fault.Tag\n\t\tif x.pot >= POTS: return Fault.Pot\n\t\tif x.tag < SHUTTLES and x.value > 7: return Fault.Hops\n\t\ti +%= 1\n")],
    "m10-short-load": [(L, "\tlet pool_at = 2 + 9 * u32(p[0..+2] as u16)\n", "\tlet head = u8x16(p, 0)\n\tlet pool_at = 2 + 9 * (u32(head[0]) | u32(head[1]) << 8)\n")],
}
WITNESS[4] = {"m01-short-count": W1, "m02-wrapped-end": W2, "m03-terminator": W4, "m04-checked-sum": ["pull:" + P(0, 0, 1, "00") + ":1"], "m05-unique": W6, "m06-mean": W7, "m07-stationary": W8, "m08-self-link": W9,
              "m09-cursor": W10wide, "m10-short-load": ["pull:0000:0"]}

# ---- harmless
def names(table):
    """Other names, everywhere in a file, also in its comments."""
    table = dict(x.split(">") for x in table.split())
    assert len(set(table.values())) == len(table)
    return lambda text: re.sub(r"\b(" + "|".join(sorted(table, key=len, reverse=True)) + r")\b", lambda m: table[m[1]], text)


SAY = ["the pots are read here", "raw bytes, as they come", "use of the tint: see SPEC.md", "a piece of p, and it may be empty", "extern to this file is only the C door", "nothing is kept between two calls"]


def comments(text):
    """Other comments: the old ones go, and new ones stand elsewhere."""
    lines, out, k = text.split("\n"), ["// Dye Shuttle: shuttles move, pots print (0 <= pot < 32, \"tint\" is a byte)"], 0
    for line in lines:
        code = re.sub(r"\s*//.*$", "", line)
        if line.strip() and not code.strip():
            continue
        if code.strip() and re.match(r"(pub |inline )?fn ", code):
            out.append(f"// {SAY[k % len(SAY)]}")
        elif code.strip() and code.startswith("\t") and k % 3 == 0:
            code += f" // {SAY[k % len(SAY)]} ({k})"
        k += 1
        out.append(code)
    return "\n".join(out)


def c_comments(text):
    """The same for C, with a comment of several lines."""
    text = re.sub(r"[ \t]*//[^\n]*", "", text)
    return "/* The door from C.\n   use, extern, asm and brk are only words here:\n   nothing is done but to hand on (s, p, n). */\n" + text.lstrip("\n") + "// that is all\n"


def order(text):
    """The functions in the opposite order, each with the comment above it. All else stays where it is."""
    blocks, block = [], []
    for line in text.rstrip("\n").split("\n"):
        if line.startswith("//") and block and not all(x.startswith("//") for x in block):
            blocks.append(block); block = []
        elif line and not line.startswith(("\t", "//")) and block and not all(x.startswith("//") for x in block):
            blocks.append(block); block = []
        elif not line:
            if block:
                blocks.append(block); block = []
            blocks.append([""])
            continue
        block.append(line)
    if block:
        blocks.append(block)
    is_fn = [any(re.match(r"(pub |inline )?fn ", x) for x in b) for b in blocks]
    fns = [b for b, f in zip(blocks, is_fn) if f][::-1]
    assert len(fns) > 6, len(fns)
    return "\n".join("\n".join(fns.pop(0) if f else b) for b, f in zip(blocks, is_fn)) + "\n"


def c_order(text):
    """The C functions in the opposite order."""
    lines = text.rstrip("\n").split("\n")
    at = [i for i, x in enumerate(lines) if re.match(r"int32_t ds_\w+\(.*\) \{.*\}$", x)]
    assert len(at) >= 2
    for i, x in zip(at, [lines[i] for i in at][::-1]):
        lines[i] = x
    return "\n".join(lines) + "\n"


N1 = "fault>first_wrong apply>settle laser_set>inner_set laser_pull>inner_pull next>link moved>walked printed>measured print>press print_few>press_small tints>shades leaves>seeded count_from>ladder sixteen>window COUNT>STEPS sum>bytes total>amount table>rows inks>dyes last>tail before>prior strip>band pot>vat hops>jumps shuttle>carrier whole>filled room>space why>reason tag>which"
N2 = "look_at_settings>first_wrong_setting set>set_all links>followed moved>walked look_at_strips>measure print>press print_short>press_short pull>pull_all dip>dip_all dye_set>inner_set dye_pull>inner_pull dye_dip>inner_dip tints>shades COUNT>STEPS BITS>FLAGS sum>bytes total>amount many>result_or_error strip>band pool>inks place>tint_at start>pool_at gifts>given tos>targets Setting>Rule Strip>Band Links>Ways value>number length>size_in_bytes"
N3 = "moved>walked unfit>first_wrong shuttle_set>inner_set shuttle_dip>inner_dip shuttle_pull>inner_pull measured>added_up ahead>shades taken>window put>lay printed>press printed_few>press_small LANES>STEPS sum>bytes total>amount pool>inks room>space strips>bands count>number head>pool_at Setting>Rule Strip>Band Drop>Gift drops>gifts drop>gift left>remaining many>chosen settings>rules"
N4 = "code>number_of pot_of>within moved>walked check_settings>look_at_rules shuttle_set>inner_set check_strips>look_at_bands print>press shuttle_pull>inner_pull shuttle_dip>inner_dip printed>so_far pool_at>inks_at pool>inks strips>bands settings>rules Setting>Rule Strip>Band printer>machine was>earlier rest>shade SHUTTLES>CARRIERS POTS>VATS Fault>Mistake length>many"
D1, D2, D3, D4 = "door.c", "door.c", "door.c", "boundary.c"
IN_C = {1: "laser_set>inner_set laser_pull>inner_pull", 2: "dye_set>inner_set dye_pull>inner_pull dye_dip>inner_dip", 3: "shuttle_set>inner_set shuttle_pull>inner_pull shuttle_dip>inner_dip", 4: "shuttle_set>inner_set shuttle_pull>inner_pull shuttle_dip>inner_dip"}
for h, n, door in ((1, N1, D1), (2, N2, D2), (3, N3, D3), (4, N4, D4)):
    rename = names(n) if h != 4 else lambda text, of=names(n): re.sub(r"(?m)(?<!^)\bsum\b", "bytes", of(text))    # at the start of a line `sum` is a word of the language
    CHANGES[h]["h1-names"] = [(L, rename), (door, names(IN_C[h] + " s>state p>packet n>many q>paper cap>space"))]
    CHANGES[h]["h2-comments"] = [(L, comments), (door, c_comments)]
    CHANGES[h]["h3-order"] = [(L, order), (door, c_order)]
