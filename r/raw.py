"""`raw NAME arm64:`, the instructions that ship in the place of a function, on their author's word. LLP 0068.004.000.

The function itself says what we believe that they do, for instance what a device does with a word that is written to it. That is what `ask`, `check`, `stops` and `run` see, so
they need to know nothing of this file, but that each answer names whom it takes at their word. Only `build` for a machine that the instructions are for takes them. They are the
whole function and are called as C calls. Nobody looks at what they do.

`raw record NAME at ADDRESS, BYTES:`, what we believe of a device. LLP 0068.004.001. Nobody makes one but laws. It comes in through a `pub fn` and can only be lent on, which `used` in share.py looks at for
each use of a place. In what ships it is the address of its registers. Instructions may call a `pub fn` at any time, so only one of them can have a device. It lends it to the others, by way of the `raw`
function that lets them in and that calls them in its plain body, for as long as the block of a `with` lasts: see within.py."""
import re
from struct import unpack_from

from joins import NO_SLP
from names import breaks, facts, nodes
from syntax import Wrong


OPERAND = re.compile(r"(?:[xwbhsdqvzp]\d+|w?sp|[xw]zr|lr|eq|ne|cs|hs|cc|lo|mi|pl|vs|vc|hi|ls|ge|lt|gt|le|al|nv|[us]xt[bhwx]|lsl|lsr|asr|ror|msl|sy|ld|st|(?:ish|nsh|osh)(?:ld|st)?)$")      # what means something else there


def as_inside(g):
    """Instructions say functions by the names that the linker has. In a file that is given something, `use disk as mine with AT = …`, these are others than the ones that stand there. So are its labels, as
    the same file may be there once more."""
    from asm import own as means
    for n, (*head, text, line) in g.raw.items():
        if front := g.plan.fronts.get(n):
            own = {w: x for w, x in means(g, head[1]).items() if x in g.raw or g.decls.get(x, " ")[0] in ("pub", "extern")}
            here = [x for m, x in g.raw.items() if g.first[x[1] >> 16] == g.first[head[1] >> 16] and g.plan.fronts.get(m) == front]
            own.update((w, re.sub(r"^(\.?L)?", lambda m: m[0] + front, w)) for x in here for w in re.findall(r"(?m)^\s*([A-Za-z_.][\w.]*):", x[4]))
            name = lambda w: own.get(w) or ("_" + own[w[1:]] if w[0] == "_" and w[1:] in own else w)
            put = lambda x, to="": re.sub(r"(?<![\w.])[A-Za-z_.][\w.]*", lambda m: m[0] if OPERAND.match(m[0]) and to.strip() not in ("b", "bl") else name(m[0]), x)
            steps = [re.match(r"((?:\s*[\w.]+:)*)(\s*[\w.]*)(.*?)(//.*)?$", x) for x in text.split("\n")]       # labels, what it does, with what, and what is said about it
            g.raw[n] = *head, "\n".join(put(m[1]) + m[2] + put(m[3], m[2]) + (m[4] or "") for m in steps), line


def settle(g):
    """After all files are there: each has a function to stand for, and one that instructions can be."""
    as_inside(g)
    for n, (_, at, _, _, text, line) in g.raw.items():
        d = g.decls.get(n, " ")
        steps = [x for x in (re.sub(r"//.*", "", x).strip() for x in text.split("\n")) if x]
        if d[0] != "fn" or d[6:]:
            g.errors.append(Wrong(at, f"there is no function {n} that says what these instructions do. Write it beside them, as `fn {n}(…)`" if d[0] == " " else f"{n} can't have instructions of its own: that takes a plain `fn`"))
        elif n in g.fast or n in g.turned or n in g.asm:
            g.errors.append(Wrong(at, f"{n} has a fast body as well, and only one of the two can ship"))
        elif not steps or not re.match(r"(ret|eret|b|br)\b(?!\.)", steps[-1]):
            g.errors.append(Wrong(line, "the last instruction is `ret`, `eret`, `b` or `br`, because nobody knows what comes after it"))
    g.moving = {n for _, moves in g.devices.values() for n in moves}
    who_has(g)


def no_device(g, t, at, how):
    """Nobody makes a device, so nothing can hold one or give one back."""
    if of := g.device(t):
        raise Wrong(at, f"{of} stands for a device, so it can't be {how}. It comes in through a `pub fn` and is only lent on, with `edit`, or with `shared`")


def surely(g, tree):
    """All that is called here for certain, and by those in turn. What is only named isn't in it, and `x.f()` only if nothing else is called f: nobody knows yet what x is, and this is what permits something."""
    from generic import meant_in, plainly
    from naming import behind_dots
    from program import all_called
    from syntax import own_names
    out, todo = set(), [tree]
    while todo:
        d = todo.pop()
        own = {n for n, what in own_names(d).items() if what == "function"} if type(d) is tuple else set()
        for f in all_called(d)[0] - own:
            those = meant_in(g, [f])
            if len(those) == 1 and not those & out and not (f[0] == "." and f[1:] in behind_dots()):
                out |= those
                todo += [x for x in map(plainly, map(g.decls.get, those)) if x[0] in ("fn", "pub")]
    return out


def leaves_it(b):
    """The instructions of this one have what is `edit` until something undoes them, and the plain body says what is in it then. If it says nothing of that, a proof would count on what was there."""
    for mode, n, t in b.g.params(b.d) if b.d[2] in b.g.raw and (ends := facts(b.d[5], "undone")) else ():
        if mode == "edit" and not b.g.device(t) and b.path[0].names[n].root not in b.assigned | {root for root, _ in b.edits}:
            b.fail(b.d[1], f"{b.d[2]} has {n} until {ends[0][2]}, and the plain body leaves it as it is, so a proof would count on that. Say there what may be in it afterwards, or leave out `edit` if nothing changes it")


def who_has(g):
    """Who gets a device from outside, and who from somebody in here. Nobody else may have it while one of them runs."""
    from generic import meant_in, plainly
    from program import called, say
    from share import fit_to_share
    wrong = lambda at, what: g.errors.append(Wrong(at, what))
    for k, (_, moves) in g.devices.items():
        for n, t in g.fields(("struct", k)):
            try:
                n in moves and fit_to_share(g, t, g.decls[k][1])
            except Wrong:
                wrong(g.decls[k][1], f"{k} changes {n} by itself, so that is a word, or a record or an array of words, and not {say(t)}")
    takes, leads = {}, lambda n: surely(g, plainly(g.decls[n]))
    for d in g.fns("pub") if g.devices else ():
        try:
            params = g.params(d)
        except Wrong:                                       # which is told where it is compiled
            continue
        for mode, n, t in params:
            if k := g.device(t):
                mine = takes.setdefault(d[2], {})
                if mode == "read":
                    wrong(d[1], f"{k} stands for a device, and {d[2]} can only lend it on, so write `edit {n}`, or `shared {n}`")
                elif k in mine:
                    wrong(d[1], f"{d[2]} takes {k} twice, and there is one. If several lie side by side, take them as `{k}[2]`")
                elif t[0] != "struct" and (t[0] != "array" or t[1][0] != "struct"):
                    wrong(d[1], f"{d[2]} has to say how many of {k} there are, as in `{n}: {k}[4]`")
                elif t[0] == "array" and not g.devices[k][0]:
                    wrong(g.decls[k][1], f"{k} doesn't say where it is, so nobody knows where the next one would be: `raw record {k} at 0x09000000, 4096:`")
                mine[k] = mode, t
    halves = {k: there for k, (there, _) in g.devices.items() if type(there) is str}         # each lies where another one does, and its author says that neither changes what we believe of the other
    for k, of in halves.items():
        there = of not in halves and g.devices.get(of, " ")[0]
        g.devices[k] = there if type(there) is tuple else None, g.devices[k][1]
        if not g.devices[k][0]:
            wrong(g.decls[k][1], f"`at {of}` is where another `raw record` lies, and that has to say its address itself: `raw record {of} at 0x09000000, 4096:`")
    many = lambda k: max((t[2] for x in takes.values() for j, (_, t) in x.items() if halves.get(j, j) == k and t[0] == "array"), default=1)
    g.regions = sorted((there[0], there[0] + there[1] * many(k), k) for k, (there, _) in g.devices.items() if there and k not in halves)
    for (start, end, a), (at, _, b) in zip(g.regions, [*g.regions[1:], (1 << 64, 0, "")]):
        if at < end:
            wrong(g.decls[b or a][1], f"{a} begins at {start:#x} and ends at {end:#x}, " + (f"so {b} would lie in there, and a proof takes them to be two devices" + f". If they are two halves of one, and neither changes what you believe of the other, write `raw record {b} at {a}:`" * (at == start)
                                          if b else "and no address is so large"))
    names = lambda tree: set().union(*(g.reach(n, True) for n in meant_in(g, called(tree))))
    may = {r: names(g.decls[r][5]) & takes.keys() for r in g.raw if g.decls.get(r, " ")[0] == "fn"}         # whom instructions let in, as their plain body says
    within, lets = {r: leads(r) & takes.keys() for r in may}, set().union(*may.values())
    runs = set().union(*(leads(d[2]) for d in g.fns("pub") if d[2] not in lets))         # or else nobody ever asks if what they need is there
    g.let_in = set().union(*(x for r, x in within.items() if r in runs)) - ({"stopped"} if "start" in g.raw else set())
    for r, lets in may.items():
        d = g.decls[r]
        ends = facts(d[5], "undone")
        if lets and not ends:
            wrong(d[1], f"{r} lets {min(lets)} in, so say in {r} how that ends: `undone by NAME`. Until then {min(lets)} has the devices that {r} is lent, and the program has the block of `with {r}(…):`")
        elif once := names([s for s in d[5] if not any_number(s, {x[2] for x in d[5] if x[0] == "var"})]) & lets:
            wrong(d[1], f"{min(once)} may come again and again after {r}, so its call stands in a `while` in here that only somebody else ends, as in `while g.more.load() != 0:`, with `keep` for what it `needs`. Nothing leaves that loop, and nothing counts how often")
    for k in g.devices:
        those = [n for n in takes if k in takes[n] and not (n == "stopped" and "start" in g.raw)]
        led, might = ({n: {n}.union(*(which.get(r, ()) for r in all_of(n))) for n in those} for which, all_of in ((within, leads), (may, lambda n: g.reach(n, True))))
        if len(types := {takes[n][k][1] for n in those}) > 1:
            a, b = (next(n for n in those if takes[n][k][1] == t) for t in sorted(types, key=str)[:2])
            wrong(g.decls[b][1], f"{b} takes {say(takes[b][k][1])} and {a} takes {say(takes[a][k][1])}, and nobody could tell which one of them that is. So both take the same")
        elif any(takes[n][k][0] == "edit" for n in those) and not any(led[n].issuperset(those) for n in those):
            a = max(those, key=lambda n: len(led[n].intersection(those)))
            b = next(n for n in those if n not in led[a])
            by = next((r for n in those if might[n].issuperset(those) for r in g.reach(n, True) if b in may.get(r, ()) or a in may.get(r, ())), None)
            wrong(g.decls[b][1], f"{a} and {b} both take {k}, and instructions may call one while the other runs. So one of them has it and lends it to the other, with a `raw` function that lets that one in: the plain "
                                 "body calls it, and the block of a `with` says how long. Or both take it as `shared`, or it was two devices"
                                 + f". If {by} does that here, call it by its name and not as in `x.{by}()`, because something else may be meant by that" * bool(by))


def any_number(s, counts):
    """Does this statement of a plain body let somebody in any number of times, for all that the program can know? Or a proof would only speak of the first time."""
    others = lambda e: e[0] == "bin" and (all(map(others, e[3:])) if e[2] in ("&&", "||") else any(x[0] == "call" and x[2][0] == "dot" and x[2][3] == "load" for x in e[3:]))
    return s[0] == "while" and others(s[2]) and not breaks(s[3]) and not any(x[0] == "return" or x[0] == "name" and x[2] in counts for x in nodes(s))


def symbol(g, d, head):
    """C that knows the function by its name, and the instructions themselves. For Clang it is somebody else's, so it takes nothing for granted."""
    from program import loan
    _, _, n, begins, text, line = g.raw[d[2]]
    for mode, p, t in g.params(d):
        if mode == "read" and not loan(t) and isinstance(t, tuple):
            raise Wrong(d[1], f"{p} would come in registers or not, as C likes. What has instructions takes words, slices, and what is `edit` or `shared`")
    if isinstance(d[4] and g.type(d[4], d[1]), tuple):
        raise Wrong(d[1], "what has instructions gives a word or nothing")
    steps = [x for x in (re.sub(r"//.*", "", x).strip() for x in text.split("\n")) if x]
    code = "".join('    "' + x.replace("\\", "\\\\").replace('"', '\\"') + '\\n"\n' for x in steps)
    return f'extern {head} NAMED("{n}");\n__asm__(".text\\n.globl " NAME_1(__USER_LABEL_PREFIX__) "{n}\\n.balign {begins}\\n" NAME_1(__USER_LABEL_PREFIX__) "{n}:\\n"\n{code});'


BARE = ["--target=aarch64-none-elf", "-ffreestanding", "-mgeneral-regs-only", "-mstrict-align", "-fno-pic", "-ffunction-sections", "-fdata-sections", *NO_SLP]


def lacks(g, text):
    """What a system or its registers would be needed for, and who uses it. Or nothing, and then it was something else that Clang didn't like."""
    from generic import said
    ours = {g.cname(d): d for d in g.fns("fn", "pub")}
    for head, name, rest, body in re.findall(r"(?ms)^static ([^\n;(]*?)\b(\w+)\(([^\n;]*) \{\n(.*?)^\}", text):
        for has, why in ((r"\bG_\w", "has a list, and that takes memory from a system"), (r"\b(f32|f64|V\d+_\w+)\b", "calculates with floats or with vectors, and nobody saves their registers when an interrupt comes")):
            if name in ours and re.search(has, head + rest + body):
                return f"{g.where(ours[name][1])}: {said(ours[name][2])} {why}. So there is nothing of that with nothing under it"


def bare(tool, g, text, out, flags, at):
    """A program with nothing under it, for `--target arm64-bare`: it begins at `raw start`, and lies in memory from `at` on."""
    import subprocess as sp
    import tempfile
    from pathlib import Path
    from targets import tool_for
    if "start" not in g.raw or g.decls.get("stopped", " ")[0] != "pub":
        raise tool.Mistakes("a program with nothing under it needs `raw start arm64:`, which sets the stack and goes on, and `pub fn stopped(why: u8[])`, which is called when a check fails")
    here = Path(__file__).resolve().parent
    text = "#define STOPPED(code) bare_stop_(WHY_OF(code), PLACE_OF(code))\n_Noreturn void bare_stop_(const char *, const char *, unsigned);\n" + text + '\n#include "bare/bare.h"\n'
    with tempfile.TemporaryDirectory() as d:
        c, o = Path(d, f"{out.stem}.c"), Path(d, "o.o")
        c.write_text(text)
        done = sp.run(["clang", *BARE, "-nostdlibinc", "-isystem", str(here / "wasm"), "-I", str(here), *tool.SHIP(flags), "-w", "-c", "-o", str(o), str(c)], capture_output=True, text=True)
        if not done.returncode:
            done = sp.run([tool_for(tool, "ld.lld"), "-e", "start", "-T", str(here / "bare/bare.ld"), f"--defsym=BEGINS={at:#x}", "-z", "max-page-size=4096", "--gc-sections", "-o", str(out), str(o)], capture_output=True, text=True)
    if not done.returncode:                                 # also a page table lies in memory, and nobody has looked where
        b = out.read_bytes()
        for i in range(*unpack_from("<H", b, 56)):
            kind, _, _, start, _, _, size = unpack_from("<IIQQQQQ", b, unpack_from("<Q", b, 32)[0] + 56 * i)
            if over := kind == 1 and next((x for x in g.regions if x[0] < start + size and start < x[1]), None):
                raise tool.Mistakes(f"{over[2]} begins at {over[0]:#x} and ends at {over[1]:#x}, and there lies the program itself, from {start:#x} to {start + size:#x}. `--at` puts it somewhere else")
    if done.returncode:
        raise tool.Mistakes(lacks(g, text) or tool.disliked(done.stderr))
    tool.promised(g, text, out, how=[*BARE, "-nostdlibinc", "-isystem", str(here / "wasm"), "-I", str(here)])
    return 0


def on_word(g, names):
    """Whom an answer about these functions takes at their word."""
    return sorted({n for f in names for n in g.under(f) | {f} if n in g.raw})


def lets_in(g, d, e):
    """Is this a fact about the devices of a `pub` function that only runs when a `raw` function lets it in? That calls it in its plain body, and there a proof looks if it is so."""
    of = {n for _, n, t in g.params(d) if g.device(t)}
    return d[0] == "pub" and d[2] in g.let_in and {x[2] for x in nodes(e) if x[0] == "name" and x[2] in {n for _, n, _ in d[3]}} <= of


def any_times(b, s):
    """Does this loop in a plain body only say that a `pub` function may be let in any number of times? Nobody waits for its end. But it can end in each turn, whatever else is so, because a word decides that
    somebody else changes, and that can be each number it is compared with. Or what is only so because it never ends would count as shown."""
    from readings import reach, whole
    theirs = lambda e: e[0] == "call" and e[2][0] == "dot" and e[2][3] == "load" and b.shared_place(e[2][2])
    can_be = lambda t, e: theirs(e) or (lambda least, most: whole(t)[0] <= least and most <= whole(t)[1])(*reach(b, e, b.what_type(e, t)))
    ends = lambda e: e[0] == "bin" and ((any if e[2] == "&&" else all)(map(ends, e[3:])) if e[2] in ("&&", "||") else
                                        e[2] in ("!=", "==", "<", ">") and any((p := theirs(x)) and can_be(p.t, y) for x, y in (e[3:], e[:2:-1])))
    return b.d[2] in b.g.raw and any(b.g.decls[m][0] == "pub" for m in surely(b.g, s[3])) and ends(s[2])
