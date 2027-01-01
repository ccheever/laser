"""A loop that adds to a list in each turn asks each time if there is room, and a list that has none moves. Because of that C
can't keep the list in registers, and makes no vectors.

So the turns are written twice. The first copy does nothing but ask if there is room before it does anything, and goes to the
second one if not. The second one is the turn as it was written. It makes room, and goes back to the first. All checks stay in
both. C sees that some of the first can't fire. So this may be wrong about nothing: whichever copy does a turn, it is the same.

@ref LLP 0068.007#lists-that-grow-in-a-loop
"""
import re

from rows import filled
from syntax import Wrong

LINES = 24                                                  # a longer turn has other things to do


def lists(b, body):
    """The places of the lists that each turn adds to, how often, and what is in them."""
    found, kinds = {}, {}
    for s in body:
        e = s[2] if s[0] == "do" else ()
        if e[:1] == ("call",) and e[2][0] == "dot" and e[2][3] == "add" and len(e[3]) == 1:
            who = e[2][2]
            while who[0] == "dot":
                who = who[2]
            if who[0] != "name":
                continue
            try:
                p = b.dry(lambda: b.place(e[2][2]))
            except (Wrong, KeyError):                       # it is made in the turn, or gone after it
                continue
            if p.mode in ("var", "edit") and p.t[0] == "list" and re.fullmatch(r"[\w.*()]+", p.c):
                found[p.c], kinds[p.c] = found.get(p.c, 0) + 1, p.t[1]
    return found, kinds


VALUE = r"([lp]\d*_\w+|\(\(\w+\)\d+u?ll\))"
SAME = re.compile(rf"(?:\w+ (t\d+) = {VALUE}; )?\w+ \*(\w+) = &([\w.*()]+); if \(FULL\(\3, 1\)\) stops\(\w+\); \3->p\[\3->len\+\+\] = (?:(t\d+)|{VALUE});")


def same(turn, i):
    """If a turn does nothing but add a value that is the same in each turn: the list and the value."""
    lines = [re.sub(r"#line .*\n", "", line).strip() for line in turn]
    m = SAME.fullmatch(" ".join(line for line in lines if not line.startswith(("HIT(", "FACT("))))
    value = m and (m[2] if m[5] and m[5] == m[1] else m[6])
    return (m[4], value) if value and value != i else None


def roomy(b, body, begin, go, last):
    """Look at a loop that has just been written, and put the first copy into it."""
    first, kinds = lists(b, body)
    text = b.out[begin:]
    if not first or len(text) > LINES + 5 or any(x in line for line in text for x in ("&&step", "__asm__")):
        return
    at = next((k for k, line in enumerate(text) if line.endswith("    {")), None)
    if at is None:                                          # there is a mistake in it, which is told already
        return
    turn, names = text[at + 1:-1], {go: b.fresh("go")}
    if any(re.search(r"\bgoto (?:top|go)\d+;", line) and not re.search(rf"\bgoto {go};", line) for line in turn):
        return                                              # a loop in a loop
    if any(re.search(rf"\breturn\b|\bgoto (?!{go};)", line) for line in turn) or any(f"{x}.p[" in "".join(turn) or "".join(turn).count(f"= &{x};") > n for x, n in first.items()):
        return                                              # it can be left, or does more with the list, so C makes no vectors, and two copies are only more code
    for line in turn:
        for x in re.findall(r"\b([a-z]+\d+(?:_\d+)?):;", line):
            names[x] = b.fresh("on")
    copy = [re.sub(r"\b[a-z]+\d+(?:_\d+)?\b(?=:;)|(?<=\bgoto )\w+", lambda m: names.get(m[0], m[0]), line) for line in turn]
    enter, slow, most, i = b.fresh("top"), b.fresh("slow"), b.fresh("most"), re.search(r"(\w+)\+\+;", text[0])[1]
    few = [f"({x}.room - {x}.len){f' / {n}' * (n > 1)}" for x, n in first.items()]
    b.out[begin:] = text[:2]
    b.put(f"near {most} = 0; if ({i} < {last}) {{ {most} = (near)((u64){last} - (u64){i}); {' '.join(f'if ({most} > {x}) {most} = (near)({x});' for x in few)} }}")
    fill = same(turn, i)
    if fill:                                                # C doesn't always see that, and then reads the value again each time
        b.put(f"{{ {filled(b.g, kinds[fill[0]], fill[1])} FILL({fill[0]}, {most}, one); }} {i} += {most};")
        b.out += text[2:]
        return
    b.put(f"goto {enter}; {names[go]}:; {i}++; {most}--; {enter}:;")
    b.put(f"if (!{most}{''.join(f' || {x}.room - {x}.len < {n}' for x, n in first.items())}) goto {slow};")
    b.out += [*text[2:at - 1], text[at], *copy]
    b.put(f"}} goto {names[go]}; {slow}:;")
    b.out += text[2:]
