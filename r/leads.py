"""What a function leads to, for `ships no memory`, `ships no extern` and `ships only a, b`, and for the list that `stops` gives. LLP 0068.022.

This looks at the C that ships, and asks Clang for it as LLVM's instructions before anything is made faster. There every call can be seen, also those that S puts there itself: for a list that grows, for one that
ends, for a copy. All that isn't understood is a no: a call of what a number says, or of a function that nobody has a word about.

If the answer is a no, there is a second look, after Clang has left out what cannot happen: S gives a list back at the end of a function also where it has just moved it elsewhere, and there is nothing left to give
back. `malloc` and `free` are functions like any other then, so Clang may not leave out one that can be called. A yes of the first look stays one with the next Clang. One of the second may not.

A function is known by its file and its name if nobody else can see it, and otherwise by the name that the linker has, with `:` in front. Two files may each have their own form of one function, and what C calls
`f_grow` may be the name of something else for the linker. One whose address is taken counts as called, because somebody else may.

A path ends where a check fails, because the promise ends there. What is `raw` is read as the machine has it, as far as it goes elsewhere, and what is `extern` isn't known at all."""
import hashlib
import json
import os
import re
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from functools import lru_cache
from pathlib import Path

from disk import cache, keep, was_kept
from units import around, compiler, headers, lasting

HEAD = re.compile(r"^(?:static |HIDDEN )?(?:ALONE\([^)]*\) )?LEADS\((-?\d+), (\d), (\d)((?:, \w+)*)\) [^(]*?(\w+)\(", re.M)
SOON, POOL = {}, ThreadPoolExecutor(1)
NAME = r'@(?:"[^"]*"|[\w.$-]+)'
CALL = re.compile(r'\s*(?:%(?:"[^"]*"|[\w.$-]+) = )?(?:(?:tail|musttail|notail) )?(?:call|invoke|callbr)\b(.*)')
WHOM = re.compile(rf'.*?(?:({NAME})|%(?:"[^"]*"|[\w.$-]+))\(')
STOPS = {"stops", ":bare_stop_", ":abort", ":llvm.trap", ":llvm.ubsantrap"}
ASKS = {"malloc", "calloc", "realloc", "aligned_alloc", "posix_memalign"}
THREAD = "a variable of each thread"
# What Clang may put into the finished library by itself, as C has the names: for a loop, for one instruction that a machine doesn't have, for the stack. None of it asks for memory, wherever it is called.
BROUGHT = re.compile(r"(mem(cpy|move|set|cmp|set_pattern\d+)|bzero|bcmp|strlen|(sqrt|floor|ceil|trunc|rint|nearbyint|round|roundeven|fma|fmin|fmax|fmod|exp2|exp10|ldexp)[fl]?|"
                     r"__(u?(div|mod|divmod)|mul|ashl|ashr|lshr|clz|ctz|popcount|bswap)[sdt]i\d|__(fix|float|extend|trunc)[a-z]+\d?|__aarch64_\w+|__stack_chk_(fail|guard)|__bzero|__sincosf?_stret|__exp10f?|_?__chkstk\w*|"
                     r"__mem(cpy|move|set)_chk|__tls_get_addr|_tlv_bootstrap|__dso_handle|__cxa_atexit|dyld_stub_binder|_GLOBAL_OFFSET_TABLE_|stderr|__stderrp)$")
PRINTS = {"fwrite", "fputc", "fputs", "putchar", "puts"}           # Clang makes these of an `fprintf`, and that one has been seen
BRANCH = re.compile(r"\b(bl|blr\w*|svc|hvc|smc|callq?|syscall|int)\b")


class Blind(Exception):
    pass


def on_a_mac(how):
    to = [a for a in how if a[:9] == "--target="]
    return "macos" in to[0] or "apple" in to[0] if to else sys.platform == "darwin"


def symbol(name, mac):
    """What the linker calls it, as C would say it. A Mac puts a `_` in front of each."""
    if name[:3] != "\\01":
        return ":" + name
    return ":" + (name[3:] if not mac else name[4:] if name[3:4] == "_" else name)


@lru_cache
def ways():
    """Whatever may change an answer that is kept."""
    return hashlib.sha256(headers() + Path(__file__).read_bytes()).hexdigest(), compiler()[1], around(), os.uname().machine


def one(text, how, simpler):
    """What each function in this C, or in this unit, calls: {name: [[who, line]]}, and `&` before what it only takes the address of. If it should be `simpler`, Clang leaves out first what cannot happen.
    That names the functions where what is lent to change is nobody else's while they run. S sees to that, but for what is `shared`: two of these may be the same."""
    clang, _, sdk = compiler()
    said = [a for a in how if not a.startswith(tempfile.gettempdir())]
    kept = cache() / (hashlib.sha256(repr((ways(), said, simpler, text if isinstance(text, str) else text.key)).encode()).hexdigest()[:40] + ".leads")
    if (lasts := lasting(said)) and (known := was_kept(kept)) is not None:
        return json.loads(known)
    text = text if isinstance(text, str) else text.text()
    if simpler:
        text = re.sub(r"^static inline void drop_", "static inline __attribute__((always_inline)) void drop_", text, flags=re.M)
        text = re.sub(r"^[^\n;(]*?(?:ALONE\([^)]*\) |LEADS\([^)]*\) )*[^\n;(]*?\b(f_\w+)\([^\n;]*\) \{", lambda m: re.sub(r"(?<!const )(\b[TG]_\w+) \*p_", r"\1 *restrict p_", m[0]) if m[1] in simpler else m[0], text, flags=re.M)
    with tempfile.TemporaryDirectory() as d:
        c, out = Path(d, "leads.c"), Path(d, "leads.ll")
        c.write_text(text)
        done = sp.run([clang, *how, "-w", "-DLOOK_LEADS", "-fno-builtin", *(("-O2", "-fno-inline", "-mllvm", "-hot-cold-split=false", "-mllvm", "-unroll-threshold=4000", "-mllvm", "-unroll-full-max-count=64") if simpler else ("-O1", "-Xclang", "-disable-llvm-passes")), "-S", "-emit-llvm", "-o", str(out), str(c)],
                      capture_output=True, text=True, env={**os.environ, **({"SDKROOT": sdk} if sdk else {})})
        if done.returncode:
            raise Blind
        ir = out.read_text()
    calls, now, own, mac = {}, None, set(re.findall(rf"^({NAME}) = .*\bthread_local\b", ir, re.M)) - {"@js_"}, on_a_mac(how)      # that one was used by whoever let JavaScript in
    inside = set(re.findall(rf"^define (?:internal|private) .*?({NAME})\(", ir, re.M))
    spots = {n: (int(at), into) for n, at, into in re.findall(r"^!(\d+) = (?:distinct )?!DILocation\(line: (\d+)[^\n]*?(?:inlinedAt: !(\d+))?\)$", ir, re.M)}
    called = lambda n: n[1:].strip('"') if n in inside else symbol(n[1:].strip('"'), mac)
    for line in ir.split("\n"):
        if line[:7] == "define ":
            now = calls.setdefault(called(re.search(NAME + r"(?=\()", line)[0]), [])
        elif line == "}":
            now = None
        elif now is not None and ("@" in line or "call" in line or "invoke" in line) and not re.match(r"\s*(;|#dbg)", line):
            m = re.search(r"!dbg !(\d+)", line)
            at, into = spots.get(m and m[1], (0, ""))
            while into in spots:                            # what S put there has the line of whoever it is for
                at, into = spots[into]
            names = re.findall(NAME, line)
            if own & set(names):
                now.append([THREAD, at])
            if m := CALL.match(line):
                if asm := re.match(r'[^@"]*\basm (?:\w+ )*"(.*?)"', m[1]):
                    now += [["?", at]] * bool(BRANCH.search(asm[1]))
                else:
                    whom = WHOM.match(m[1])
                    now.append([called(whom[1]) if whom and whom[1] else "?", at])
                    names.remove(whom[1]) if whom and whom[1] else None
            now += [["&" + called(n), at] for n in names if n not in own]
    if lasts:
        keep(kept, json.dumps(calls).encode())
    return calls


def frames(tool, text):
    """How many bytes of the stack each function in this C takes, and whom of the others it calls. Both are in the finished code."""
    kept = cache() / (hashlib.sha256(repr((ways(), tool.CLANG, tool.SHIPPED, "frames", text)).encode()).hexdigest()[:40] + ".leads")
    if (known := was_kept(kept)) is not None:
        own, calls = json.loads(known)
        return own, {n: set(x) for n, x in calls.items()}
    with tempfile.TemporaryDirectory() as d:
        c, code = Path(d, "room.c"), Path(d, "room.s")
        c.write_text(text)
        tool.compile_([*tool.SHIPPED, "-fPIC", "-S", "-fstack-usage", "-o", code, c])
        own = {name.rsplit(":", 1)[1].removeprefix("\1_").removeprefix("\1"): int(size) for name, size, _ in (x.split("\t") for x in Path(d, "room.su").read_text().splitlines())}
        code = code.read_text()
    names, calls, now = {x: n for n in own for x in (n, f"_{n}")}, {n: set() for n in own}, None
    for line in code.splitlines():
        if line[:1].strip():
            now = names.get(line.split(":")[0].strip('"'), now)
        elif now and not line.lstrip().startswith("."):
            calls[now] |= {names[w] for w in re.findall(r"[\w.$]+", line)[1:] if w in names}
    keep(kept, json.dumps((own, {n: sorted(x) for n, x in calls.items()})).encode())
    return own, calls


@lru_cache
def by_hand(name, text, how):
    """Where instructions on somebody's word go: names for the linker, and `?` for what nobody can follow. This assembles them and reads what the machine has, because an assembler knows more spellings than anybody else."""
    mac = on_a_mac(how)
    with tempfile.TemporaryDirectory() as d:
        s, o = Path(d, "raw.s"), Path(d, "raw.o")
        s.write_text(f".text\n.globl {'_' * mac}{name}\n{'_' * mac}{name}:\n" + "\n".join(re.sub(r"//.*", "", x).strip() for x in text.split("\n")) + "\n")
        done = sp.run(["clang", *how, "-w", "-c", "-o", str(o), str(s)], capture_output=True, text=True)
        said = sp.run(["objdump", "-dr", "--no-show-raw-insn", str(o)], capture_output=True, text=True) if not done.returncode else done
    if said.returncode:
        return ["?"]
    steps, out = [], []
    for x in said.stdout.split("\n"):
        if m := re.match(r"\s*[0-9a-f]+:\s+(?:R_|ARM64_RELOC_)\S+\s+(\S+)", x):
            steps[-1][2] = m[1]
        elif m := re.match(r"\s*([0-9a-f]+):\s*(?:(?:[0-9a-f]{2} ){4}|[0-9a-f]{8}\b)?\s*(\S+)\s*(.*)", x):
            steps.append([m[2], m[3], None, int(m[1], 16)])
        elif x.strip() and not re.search(r"file format|^Disassembly|^[0-9a-f]+ <.*>:$|^\s*\.\.\.$", x):
            return ["?"]
    end = steps[-1][3] if steps else -1
    for word, rest, to, _ in steps:
        near = re.search(r"\b0x([0-9a-f]+)\b(?= <|$)", rest)
        jumps = re.match(r"(b|bl|bc?\.\w+|cbn?z|cb\w+|tbn?z)$", word)
        if to:
            out.append(("" if jumps else "&") + (":" + to[1:] if mac and to[0] == "_" else ":" + to if not mac else "?"))
        elif re.match(r"(bl?r(?!k)\w*|eret\w*|reta\w*|svc|hvc|smc|udf|\.\w+|<\w+>)$", word) and not jumps or word == "ret" and rest.strip() or jumps and not (near and int(near[1], 16) <= end):
            out.append("?")
    return out


def soon(tool, g, text, how=None, no_extern=()):
    """Begin to look while Clang still compiles what ships, if anybody promises something."""
    made = heads(text)
    # @ref LLP 0068.022.001#outcome — builder promises need the same companion and final object checks.
    for n in set(no_extern):
        made[n] = (*made.get(n, (0, 0, 0, ())), True)
    if made:
        how = tuple(how or [*tool.CLANG[1:], *["-DNOTES"] * tool.NOTES[0]])
        first, second = Leads(g, text, how), Leads(g, text, how, True)
        SOON[id(text)] = made, how, POOL.submit(lambda: {(n, words): both(first, second, n, bad) for n, x in made.items() for words, bad in asked(*x)}), first


def asked(line, memory, closed, names, no_extern=False):
    """What a function promises: the words, and what breaks them."""
    if no_extern:
        # Still validate the author's names in broken(), even though the builder allows none.
        closed, names = True, ()
    return [*[("no memory", lambda x: x.memory)] * memory, *[(f"only {', '.join(names)}" if names else "no extern", lambda x: x.outside(names))] * closed]


def both(first, second, n, bad):
    """The way that breaks this promise, if both looks find one. None if nobody can look."""
    try:
        return (way := first.way(n, bad(first))) and (second.way(n, bad(second)) if second.start(n) in second.calls else way)
    except Blind:
        return None


class Leads:
    """The program, and who calls whom in it: {(file, name): [(name, line)]}, with no file for what the linker sees. `at` is where each stands."""

    def __init__(self, g, text, how, simpler=False):
        """`text` is one C file, or units. Of these only those are looked at that somebody gets to."""
        simpler = simpler and ("f_", *sorted(g.cname(d) for d in g.fns("fn", "pub") if all(p[0] != "shared" for p in d[3])))
        self.g, self.how, self.simpler, self.externs, self.calls, self.at, self.seen = g, tuple(how), simpler, {g.cname(d): d[2] for d in g.fns("extern")}, {}, {}, set()
        self.files, self.home = [text] if isinstance(text, str) else text, {} if isinstance(text, str) else {n: k for k, u in enumerate(text) for n, form in u.pieces if form == "mine"}

    def load(self, k):
        if k not in self.seen:
            self.seen.add(k)
            for n, to in one(self.files[k], self.how, self.simpler).items():
                here = None if n[0] == ":" else k, n
                self.calls[here], self.at[here] = to, k

    def start(self, n):
        """Where a function of S stands."""
        k = self.home.get(n, 0)
        self.load(k)
        return (k, n) if (k, n) in self.calls else (None, ":" + n)

    def whom(self, k, to):
        """Who is meant by this name in this file. Nobody, if it is only the address of something that isn't a function."""
        name = to.lstrip("&")
        if name[0] != ":":
            return (k, name) if to[0] != "&" or (k, name) in self.calls else None
        if name[1:] in self.g.raw:
            if (None, name) not in self.calls:
                self.calls[None, name] = [(x, 0) for x in by_hand(name[1:], self.g.raw[name[1:]][4], self.how)]
        elif name[1:] in self.home and name[1:] not in self.externs:
            self.load(self.home[name[1:]])
        return (None, name) if to[0] != "&" or (None, name) in self.calls or name[1:] in {*self.externs, *ASKS, "free"} else None

    def way(self, n, bad):
        """The shortest way from this function to somebody who is `bad`: [(who, whom, line)], and what is said of the last one. Or nothing."""
        first = self.start(n)
        if first not in self.calls:
            raise Blind
        came, todo = {first: None}, [first]
        for who in todo:
            for name, at in self.calls.get(who, ()):
                to = self.whom(self.at.get(who), name)
                if not to or to in came or to[1] in STOPS and to[1][1:] not in self.externs and to[1][1:] not in self.g.raw:
                    continue
                came[to] = who, at
                if why := bad(to):
                    way = []
                    while came[to]:
                        way.append((came[to][0][1], to[1], came[to][1]))
                        to = came[to][0]
                    return way[::-1], why
                todo.append(to)
        return ()

    def memory(self, to):
        n = to[1].lstrip(":")
        if to in self.calls and not (to[0] is None and n in ASKS | {"free"}):
            return ""
        return (f"calls {self.externs[n]}, and nobody knows whether that asks for memory" if n in self.externs else "asks for memory" if n in ASKS else "gives memory back" if n == "free" else
                "" if n[:5] == "llvm." or BROUGHT.match(n) or n in ("memchr", "pthread_getspecific") else
                "calls what a number says, and nobody knows whether that asks for memory" if n == "?" else "has a variable of its own in each thread, and that asks for memory the first time" if n == THREAD else
                f"calls {n}, and nobody knows whether that asks for memory")

    def outside(self, allowed=()):
        """What S itself calls in the system, to share out memory or to wait for another core, is none of the program's."""
        def bad(to):
            n = to[1].lstrip(":")
            if to[0] is None and (n in self.g.raw or n in self.externs):
                n = self.externs.get(n, n)
                return "" if n in allowed else f"calls {n}, which is {'raw' if n in self.g.raw else 'extern'}"
            return "calls what a number says, and nobody knows whom that is" if n == "?" else ""
        return bad


def heads(text):
    """The functions that promise something in this C, or in these units: where they say so, no memory, no `extern`, and but for which."""
    of = [text] if isinstance(text, str) else [x["head"] for x in (text[0].parts.functions[n] for u in text for n, form in u.pieces if form == "mine" and n in text[0].parts.functions) if "LEADS(" in x["head"]]
    found = [m for x in of for m in HEAD.finditer(x)]
    assert len(found) == sum(len(re.findall(r"^[^#\n]*\bLEADS\((?!\.)", x, re.M)) for x in of), "somebody promises something in this C, and nobody can read it"
    return {m[5]: (int(m[1]), int(m[2]), int(m[3]), tuple(m[4].split(", ")[1:])) for m in found}


def brought(text, out, externs, mac):
    """Names in the finished library that Clang has brought along, and that nobody has a word about."""
    nm = Path(compiler()[0]).with_name("nm")                # `nm` itself only looks for that one on a Mac
    done = sp.run([str(nm) if nm.exists() else "nm", "-u", str(out)], capture_output=True, text=True)
    if done.returncode:
        return ["?"]
    names = {n.split("@")[0] for x in done.stdout.split("\n") for n in x.split()[-1:]}
    names = {n[1:] if mac and n[0] == "_" else n for n in names}
    names = [n for n in names - externs.keys() - PRINTS if not BROUGHT.match(n)]
    ours = [headers().decode(), *([text] if isinstance(text, str) else [x["text"] for x in text[0].parts.functions.values()])] if names else []
    return sorted(n for n in names if not any(re.search(rf"\b{re.escape(n)}\b", x) for x in ours))


def broken(tool, g, text, how, out):
    """What is wrong with these promises, a line for each."""
    from generic import plainly, said
    from program import promise
    if id(text) not in SOON:
        soon(tool, g, text, how)
    made, how, job, first = SOON.pop(id(text), ({}, (), None, None))
    there = {g.all_copies().get(n[2:], (n[2:],))[0] for n in [*made, *(g.gone if isinstance(text, str) else text[0].parts.to)]}
    L = [f"{g.where(d[1])}: {said(d[2])} promises what it leads to, and it is for many types, but nothing here uses it for one" for d in g.alone() if d[0] == "anyfn" and d[2] not in there and any(promise(plainly(d))[4:])]
    if not made:
        return L
    L += [f"{g.where(g.decls[n][1])}: Clang calls {n} by itself where it likes, and these promises wouldn't see that it is yours. Give it another name" for n in sorted({*g.raw, *(first.externs.values() if tool.objects(g.path) else ())})
          if BROUGHT.match(n) and (n not in g.raw or by_hand(n, g.raw[n][4], first.how))]
    found = job.result()
    if None not in found.values() and out.suffix in (".dylib", ".so", ".o") and not tool.objects(g.path) and (new := brought(text, out, first.externs, on_a_mac(how))):
        return [f"{g.path.name}: Clang calls {', '.join(new)} in there, and nobody knows whether that keeps the promises of this program"]
    ours = {g.cname(d): d for d in g.fns("fn", "pub")} if any(x is None or x for x in found.values()) or not {y for x in made.values() for y in x[3]} <= {*g.raw, *first.externs.values()} else {}
    for n, x in sorted(made.items()) if ours else ():
        d = ours.get(n)
        at, name = g.where(d[1] + x[0]) if d else g.path.name, said(d[2]) if d else n
        L += [f"{at}: `only {y}`: there is no `extern` or `raw` function {y}" for y in x[3] if y not in g.raw and y not in first.externs.values()]
        for words, bad in asked(*x):
            if (way := found[n, words]) is None:
                L.append(f"{at}: {name} promises what it leads to, and nobody can look at that here")
            elif way:
                h = tool.ready(g.path)                      # once more, with the lines
                h.real = getattr(g, "real", False)
                h, more = (tool.library(h, [h.decls[d[2]]] if d and d[2] in h.decls else (), marks=True), h), [*how, "-gline-tables-only"]
                way = both(Leads(h[1], h[0], more), Leads(h[1], h[0], more, True), n, bad) or way
                L.append(f"{at}: {name} ships {words}, but {told(g, ours, *way)}")
    return L


def list_(tool, g, text):
    """What each function that can be called from outside leads to, a line for those that lead to the same."""
    from generic import said
    if g.raw:                                               # what ships, and not what we believe of it
        g = tool.ready(g.path)
        g.real = True
        text = tool.library(g)
    first, second, rows = Leads(g, text, tool.CLANG[1:]), Leads(g, text, tool.CLANG[1:], True), {}
    for d in g.fns("pub"):
        try:
            x = second if second.start(g.cname(d)) in second.calls else first
            seen = [x.start(g.cname(d))]
            for who in seen:
                seen += dict.fromkeys(to for name, _ in x.calls.get(who, ()) if (to := x.whom(x.at.get(who), name)) and to[1] not in STOPS and to not in seen)
        except Blind:
            continue
        out = sorted({x.externs.get(n[1:], n[1:]) for k, n in seen if k is None and (n[1:] in x.externs or n[1:] in g.raw)})
        what = [*["memory"] * any(x.memory((k, n)) for k, n in seen if n[1:] not in x.externs and n != "?"), *["what a number says"] * any(n == "?" for _, n in seen), *out[:6], *[f"{len(out) - 6} more"] * (len(out) > 6)]
        rows.setdefault(", ".join(what), []).append(said(d[2]))
    return [f"{', '.join(names[:6])}{f' and {len(names) - 6} more' * (len(names) > 6)} {'leads' if len(names) == 1 else 'lead'} to {what}" for what, names in rows.items() if what]


def told(g, ours, way, why):
    """The way there in words: only functions of S, each with the line where it calls the next one."""
    from generic import said
    steps, last, call = [], None, ""
    mine = lambda n: ours.get(n[1:] if n[:3] == ":f_" and n[1:] not in g.raw else n)
    for who, to, at in way:
        if who[0] == ":" and who[1:] in g.raw:
            return ", ".join([*steps, f"{who[1:]} is raw, and {'goes where nobody can follow' if to == '?' else why}"])
        if d := mine(who):
            last, call = d, f" at {g.path.name if g.first[d[1] >> 16] == 0 else Path(str(g.files[d[1] >> 16])).name}:{at}" if at else ""
        if d := mine(to):
            steps.append(f"{said(last[2]) if last else who} calls {said(d[2])}{call}")
            last, call = d, ""
        elif to[0] == ":" and to[1:] in g.raw and last and (who, to, at) != way[-1]:
            steps.append(f"{said(last[2])} calls {to[1:]}{call}")
    return ", ".join([*steps, f"{said(last[2])} {why}{call}" if last else why])
