"""Does `kept.py` give what a clean start gives? Many small changes to programs, one after the other, and each time both must write the same C, byte for byte. The library is changed too, in a copy of it.
A program without `wait` and `fast` must not be left to the ordinary way, and that is a mistake here as well. Usage: kept.py [HOW MANY [SEED]] [FILE …]"""
import marshal
import os
import random
import re
import shutil
import sys
import tempfile
import traceback
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
sys.setrecursionlimit(10000)
LIBRARY = HERE.parent / "std"
SPACE = Path(tempfile.mkdtemp(prefix="kept-")).resolve()
os.environ["LASER_CACHE"] = str(SPACE / "cache")

import generic  # noqa: E402
import kept  # noqa: E402
import laser  # noqa: E402
import units  # noqa: E402
from laws import law, library, never_stops, tables, whole  # noqa: E402
from names import ANEW, CORES  # noqa: E402
from program import Program  # noqa: E402
from syntax import Wrong  # noqa: E402
generic.STD = SPACE / "std"                                 # here at once, as `fresh` throws that folder away
CORES[0] = True                                             # without --cores, a program with `at once` is built the ordinary way each time: see `ready`


def clean(path, write=True):
    """What the ordinary way gives, or None if this is no program."""
    try:
        g = laser.ready(path)
        out = library(g, apart=write)
        return None if g.errors else out
    except (Wrong, laser.Mistakes, units.TooMuch):
        return None


def laws_of(g, laws):
    """What `ask` compiles, but for the numbers in it: functions are counted in another order."""
    calls = sorted(set().union(*(c for _, _, c in laws)))
    return re.sub(r"\d+", "#", "\n".join([x["head"] + x["text"] for _, x in sorted(g.reached(calls).items())] + [text for _, text, _ in laws]))


def asked(path, r, where):
    """Is it the same for `ask` with the name of a law?"""
    names = sorted(set(re.findall(r"^law (\w+)", path.read_text(), re.M)))
    only = [r.choice(names)] if names else ["nobody_never_stops"]
    try:
        g, laws = kept.kept_laws(path, only, law, never_stops)
    except (kept.NotKept, Wrong):
        return False
    except KeyError as e:                                   # a change took a part out of the library's own `Line`, and `tasks:` goes by their names
        if e.args[0] in ("sender", "way", "receiver"):
            return False
        raise
    try:
        h = laser.program(path)
        plain = whole(h, generic.all_named(h, only))
    except (Wrong, laser.Mistakes):
        plain = []
    if not plain or h.errors:
        sys.exit(f"{where}: a mistake was missed when {only[0]} was asked. It is in {path.parent}")
    if laws_of(g, laws) != laws_of(h, plain):
        sys.exit(f"{where}: {only[0]} is not the same C. It is in {path.parent}")
    return True


def change(text, r, others=()):
    """The same text with something small changed in it. `others` are the texts of the other files."""
    lines = text.split("\n")
    k = r.randrange(len(lines))
    how = r.randrange(13)
    if how == 0:
        lines.insert(k, "// one more line" if not lines[k].startswith("\t") else re.match(r"\t*", lines[k])[0] + "// one more line")
    elif how == 1 and len(lines) > 3:
        del lines[k]
    elif how == 2:
        lines.insert(k, lines[k])
    elif how == 3:                                          # two declarations change places
        parts = re.split(r"(?m)^(?=(?:pub |inline |extern )?(?:fn|record|sum|const|type) )", text)
        if len(parts) > 3:
            a, b = r.sample(range(1, len(parts)), 2)
            parts[a], parts[b] = parts[b].rstrip("\n") + "\n\n", parts[a].rstrip("\n") + "\n\n"
        return "".join(parts)
    elif how == 4:                                          # another type
        spots = list(re.finditer(r"\b(u8|u16|u32|u64|i32|i64|bool)\b", text))
        if spots:
            m = r.choice(spots)
            return text[:m.start()] + r.choice(["u8", "u16", "u32", "u64", "i64"]) + text[m.end():]
    elif how == 5:                                          # a name that is there already, or a new one
        names = sorted(set(re.findall(r"\b[a-z]\w*\b", text)))
        spots = list(re.finditer(r"\b[a-z]\w*\b", text))
        if spots:
            m = r.choice(spots)
            return text[:m.start()] + r.choice([*names, "unheard"]) + text[m.end():]
    elif how == 9:                                          # a declaration with a name that somebody uses, but never declared, or declared elsewhere
        words = sorted(set(re.findall(r"\b[A-Za-z]\w*\b" if r.random() < 0.5 else r"(?<=\.)[a-z]\w*(?=\()", "\n".join(re.sub(r"//.*", "", x) for x in [text, *others]))) - {"fn", "pub", "record"}) or ["nobody"]
        name = r.choice(words)
        t = r.choice(["u32", "T", "T[]", *re.findall(r"^record (\w+):", text, re.M)])
        return text.rstrip("\n") + (f"\n\nrecord {name}:\n\tn: u32\n" if name[0].isupper() else f"\n\nfn {name}(x: {t}) -> u32: return 1\n")
    elif how in (10, 11):                                   # another type for a part of a record
        rows = [m for m in re.finditer(r"(?m)^\t\w[\w, ]*: (\w+(?:\[[^\]\n]*\])*)$", text)]
        if rows:
            m = r.choice(rows)
            return text[:m.start(1)] + r.choice(["u8", "u16", "u32", "u64", "u8[+]", "u8[4]", *(x[1] for x in rows)]) + text[m.end(1):]
    else:                                                   # another number, or another sign
        spots = list(re.finditer(r"\b\d+\b| [-+*] | (?:<|>|<=|==) ", text))
        if spots:
            m = r.choice(spots)
            new = str(r.choice([0, 1, 2, 3, 7, 64])) if m[0].isdigit() else r.choice([" + ", " - ", " * "]) if m[0].strip() in "-+*" else r.choice([" < ", " <= ", " == "])
            return text[:m.start()] + new + text[m.end():]
    return "\n".join(lines)


PARTS = re.compile(r"(?m)^(?=(?:pub |inline |extern |raw )?(?:fn|record|sum|const|type|law|use|open|fast) )")


def move(a, b, r):
    """What one file declares goes to another, or it is in both, or one word means something else: LLP 0068.027.001. This gives both texts."""
    parts, how = PARTS.split(a), r.randrange(5)
    k = r.randrange(1, len(parts)) if len(parts) > 1 else 0
    if not k:
        return a, b
    if how < 3:                                             # there and not here, there as well, or there with another body
        more = parts[k].rstrip("\n") if how < 2 else re.sub(r"\b\d+\b", lambda m: str(int(m[0]) + 1), parts[k].rstrip("\n"))
        return "".join(parts[:k] + parts[k + 1:]) if how == 0 else a, f"{b.rstrip()}\n\n{more}\n"
    names = [m[1] for x in parts if (m := re.match(r"(?:pub |inline |extern )?(?:fn|record|sum|const|type) (\w+)", x))] or ["nobody"]
    line = f"open {r.choice(names)}" if how == 3 else r.choice([x.split("\n")[0] for x in parts if x.startswith("use ")] or ["use map"])
    here = PARTS.split(b)
    return a, here[0] + line + "\n" + "".join(here[1:])


def used(file, seen):
    """All files that this one uses, and what these use."""
    for n in re.findall(r"^use[ \t]+(\w+)", file.read_text(), re.M):
        x = next((x for x in (file.parent / f"{n}.lsr", generic.STD / f"{n}.lsr") if x.exists() and x != file), None)
        if x and x not in seen:
            seen.add(x)
            used(x, seen)
    return seen


def fresh(path):
    """A copy of a program and of the library: its folder, its main file, all files beside it, and those of the library that it uses."""
    folder = SPACE / "work"
    shutil.rmtree(folder, ignore_errors=True)
    shutil.copytree(path.parent, folder, ignore=lambda d, names: [n for n in names if not n.endswith(".lsr")])
    shutil.rmtree(generic.STD, ignore_errors=True)
    shutil.copytree(LIBRARY, generic.STD, ignore=lambda d, names: ["laws"])
    main_ = folder / path.name
    return folder, main_, sorted(folder.glob("*.lsr")), sorted(x for x in used(main_, set()) if x.parent == generic.STD)


def both(main_, where, seen, ordinary=False):
    """Do both ways give the same? "no program" if there is a mistake in it, and "left" if only the ordinary way can do it."""
    want, why = clean(main_), None
    try:
        got = kept.kept_library(main_, tables)
    except (kept.NotKept, Wrong, units.TooMuch) as e:
        got, why = None, traceback.extract_tb(e.__traceback__)[-1]
    if want is None:
        if got is not None:
            sys.exit(f"{where}: a mistake was missed. It is in {main_.parent}")
        return "no program"
    if got is None:
        if not ordinary and why.name not in ("cut", "load"):    # words above the first declaration, and one name twice in a file
            sys.exit(f"{where}: left to the ordinary way by {why.name}, line {why.lineno}. It is in {main_.parent}")
        return "left"

    def differ(what, x, y):
        (SPACE / "want.c").write_text(x)
        (SPACE / "got.c").write_text(y)
        sys.exit(f"{where}: {what}. Compare {SPACE}/want.c and {SPACE}/got.c")
    a, b = sorted(u.text() for u in want), sorted(u.text() for u in got)
    if a != b:
        differ("not the same C", *next(((x, y) for x, y in zip(a, b) if x != y), ("\n".join(a), "\n".join(b))))
    if (x := {u.key: u.text() for u in want}).keys() != (y := {u.key: u.text() for u in got}).keys():       # else something is out of date that only happens to be in a unit that is new
        differ("not the same keys", "\n".join(x[k] for k in x.keys() - y.keys()), "\n".join(y[k] for k in y.keys() - x.keys()))
    for u in [*want, *got]:
        if seen.setdefault(u.key, u.text()) != u.text():
            differ("two pieces of C with one key", seen[u.key], u.text())
    if len(seen) % 3 == 0:                                  # and as a single file, of which all is known by now. It takes as long as all of the above
        a, b = clean(main_, units.one)[0], kept.kept_library(main_, tables, units.one)[0]
        if a != b:
            differ("not the same single C file", a, b)
    return "same"


NEW = None                                                  # at the end of the file
FAR = [                                                     # changes that have to be seen somewhere else: what, in which file of copies.lsr or of the library, what was there, and what is there now
    ("a part of a key, and it is no longer equal to another one", "copies", "record PostId:\n\tn: u32", "record PostId:\n\tn: u64"),
    ("one more part of a key", "copies", "x, y: u16", "x, y, z: u16"),
    ("the first line of a function of the library that is called by its short name", "text", "fn is_space(c: u8)", "fn is_space(c: u32)"),
    ("one more part of a record of the library, which is only named in a record", "map", "\tplain seed: u64\n", "\tplain seed: u64\n\tmore: u8\n"),
    ("the program has a name of the library now", "copies", NEW, "fn is_space(c: u8) -> bool: return c == 1"),
    ("the program has a record of the library now", "copies", NEW, "record Map[K, V]:\n\tone: K\n\ttwo: V"),
    ("what was the name of something in a function is one in the library now", "map", NEW, "fn at(x: u32) -> u32: return x"),
    ("what stands behind a dot can be something else, which can't run at once with others", "map", NEW, "fn weight(x: u32) -> u32:\n\tvar a: u8[+]\n\ta.room(x) else: return 1\n\treturn 0"),
    ("what others may say behind a dot, which the library tells at its top", "map", "By a dot: find, has, get, get_or, entry, set,", "By a dot: find, has, get, get_or, entry,"),
    ("what others may mean, which stands there as well", "sort", "// For others: sort, sort_by,", "// For others: sort,"),
    ("a constant of the library", "map", "const FEW = 8", "const FEW = 4"),
    ("the body of a function for any type", "map", "hash(key, seed) >> 32", "hash(key, seed) >> 31 & LOW"),
    ("a mistake in the body of a function for any type", "map", "u32(hash(key, seed) >> 32)", "hash(key, seed) >> 32"),
    ("a mistake where nobody looks", "copies", NEW, "fn nobody(x: T) -> T: return y"),
    ("a function that is no longer for any type", "copies", "fn twice(x: T) -> T", "fn twice(x: u32) -> u32"),
    ("a letter that is a type now", "copies", NEW, "record T:\n\tn: u32"),
    ("another function is filled in", "copies", "sort_by(edit xs, weight)", "sort_by(edit xs, other)\n\nfn other(s: Spot) -> u32: return s.y"),
    ("a function two calls away puts what each turn has into the same place", "copies", "xs[i * 4] = x", "xs[0] = x"),
    ("a function calls the one that calls it", "copies", "i, last: u32) -> u32: return last", "i, last: u32) -> u32: return leap(xs, i, last)"),
    ("a line more above everything", "map", "// A map", "//\n// A map"),
    ("a line more above a value that comes late", "copies", "// Values that come late", "//\n// Values that come late"),
    ("a function of C takes another number", "outside", "plain(x: u32) -> u32", "plain(x: u64) -> u32"),
    ("a function of C gives another number, and only one place notices", "outside", "gives(n: u32) -> Far", "gives(n: u32) -> Spot"),
    ("a function of C may change what it is lent", "outside", "looks(s: Spot, xs: u8[])", "looks(s: Spot, xs: u8[], n: u32 = 0)"),
    ("a part more of a record that only its call mentions", "outside_more", "record There: n, m: u32", "record There:\n\tn, m: u32\n\tmore: u8"),
    ("a part of a record in a record that is lent to C", "outside", "record Only: a: u8, b: u32", "record Only: a: u16, b: u32"),
    ("a record that a function of C gives", "outside", "record Spot: x, y: u32", "record Spot: x, y, z: u32"),
    ("a function of C is one of ours now", "outside", "extern fn plain(x: u32) -> u32", "fn plain(x: u32) -> u32: return x"),
    ("the same with a name that C has already", "outside", "fn small(x: u32)", "extern fn first(x: u32) -> u32\nfn small(x: u32)"),
    ("one of ours is a function of C now", "outside", "fn small(x: u32) -> u32: return second(x % 7) +% 1", "extern fn small(x: u32) -> u32"),
    ("somebody calls it for the first time", "outside", NEW, "pub fn six(n: u8) -> u64: return nobody_calls(Only(a: n))"),
    ("nobody calls it any more", "outside", "return second(x % 7) +% 1", "return x"),
    ("it is no longer there", "outside", "extern fn second(x: u32) -> u32\n", ""),
    ("it stands somewhere else in the file", "outside", "extern fn plain(x: u32) -> u32\nextern fn looks(s: Spot, xs: u8[]) -> bool", "extern fn looks(s: Spot, xs: u8[]) -> bool\nextern fn plain(x: u32) -> u32"),
    ("it stands in another file twice", "outside_more", NEW, "extern fn plain(x: u32) -> u32"),
    ("only somebody calls it whom nobody calls, and a loop has a variable with its name", "outside", NEW, "extern fn t1(x: u32) -> u32\nfn nobody(x: u32) -> u32: return t1(x)\npub fn mixed(edit xs: u32[]):\n\tfor edit x in xs: x ^= x >> 3 & 9"),
    ("S makes something with the name of one that is called by a function that is kept", "outside", NEW, "pub fn nine(n: u8) -> u32:\n\tvar xs: u8[+]\n\txs.add(n)\n\treturn xs.len"),
    ("its name is one that C has for something else", "outside", "extern fn second(x: u32) -> u32", "extern fn second(x: u32) -> u32\nextern fn memcpy(x: u32) -> u32\npub fn seven() -> u32: return memcpy(1)"),
]


def far(seen):
    """Each of these changes, and back again."""
    for what, name, old, new in FAR:
        for kept.SHARE in 300, 30_000:
            folder, main_, _, _ = fresh(HERE / ("outside.lsr" if name.startswith("outside") else "copies.lsr"))
            file = x if (x := folder / f"{name}.lsr").exists() else generic.STD / f"{name}.lsr"
            was = file.read_text()
            now = f"{was}\n{new}\n" if old is NEW else was.replace(old, new, 1)
            assert now != was, what
            got = []
            for text in was, now, was, now:
                file.write_text(text)
                got.append(both(main_, what, seen))
            assert got[0] == got[2] == "same", what


def calls_c():
    """A function that calls one of C is kept as any other. Else nearly all that a compiler writes would be translated again each time."""
    main_ = fresh(HERE / "outside.lsr")[1]
    kept.kept_library(main_, tables)
    there = kept.before(kept.place_of(main_, "front"))[0]
    assert {n for n, e in there.items() if "made" in e} >= {"small", "deep", "one", "two", "three", "four", "five", "eight", "more"}, sorted(there)


def nothing_read():
    """To build again what nobody has changed reads no function. Something that only told of a clock once read them all, so each build took twice as long, and no test saw it."""
    main_, real, read = fresh(HERE / "outside.lsr")[1], kept.Decls.parsed, []
    main_.write_text(main_.read_text() + "\nextern fn clock_there() -> u64\nfn part_of(n: u32) -> f64:\n\treturn f64(n) / 2\npub fn since(n: u32) -> u64:\n\treturn clock_there() +% u64(n) if part_of(n) > 1 else 0\n")

    def noted(self, s, text):
        if text is s.text and s.kind in ("fn", "pub") and s.first:      # a function of one line is its own door
            read.append(s.name)
        return real(self, s, text)
    laser.build(main_, SPACE / "again.c", None)
    kept.Decls.parsed = noted
    laser.build(main_, SPACE / "again.c", None)
    kept.Decls.parsed = real
    assert not read, read


def anew():
    """Something wrong in what was kept ships, and with --whole it doesn't."""
    main_ = fresh(HERE / "copies.lsr")[1]
    c = lambda: kept.kept_library(main_, tables, units.one)[0]
    want, place = c(), kept.place_of(main_, "front")
    form, tool, rest = marshal.loads(zlib.decompress(place.read_bytes()))
    for e in rest[0].values():
        if "made" in e:
            e["made"]["text"] += "/* old */"
    place.write_bytes(zlib.compress(marshal.dumps((form, tool, rest))))
    old = c()
    ANEW[0] = True
    assert "/* old */" in old and c() == want
    ANEW[0] = False


def main(args):
    many = int(args.pop(0)) if args and args[0].isdigit() else 40
    seed = int(args.pop(0)) if args and args[0].isdigit() else 1
    paths = [Path(x) for x in args] or sorted(p for d in (HERE, LIBRARY / "laws", HERE.parent.parent / "one") for p in d.rglob("*.lsr"))
    units.SMALL, units.LEAST, units.MOST, units.ALONE = 200, 600, 4000, 0
    r, seen, count, by = random.Random(seed), {}, {"same": 0, "left": 0, "no program": 0, "asked": 0}, {}
    far(seen)
    calls_c()
    nothing_read()
    anew()
    for path in paths:
        folder, main_, files, std = fresh(path)
        if clean(main_) is None:
            continue
        ordinary = any(re.search(r"\bwait\b|^fast ", x.read_text(), re.M) for x in files)
        blocks = any(re.search(r"^fast \w+ \d", x.read_text(), re.M) for x in files if x == main_ or re.search(rf"^use {x.stem}\b", main_.read_text(), re.M))
        for turn in range(min(many, 5) if blocks else many):       # most changes of these take the solver
            file = r.choice(std) if std and r.random() < 0.3 else main_ if r.random() < 0.6 else r.choice(files)
            was, where, other = file.read_text(), f"{path}, change {turn}", r.choice(files)
            there = other.read_text()
            shutil.rmtree(SPACE / "was", ignore_errors=True)        # to see what the last change was, if something is wrong after it
            shutil.copytree(folder, SPACE / "was")
            if turn and other != file and r.random() < 0.4:
                for x, text in zip((file, other), move(was, there, r)):
                    x.write_text(text)
            elif turn:
                file.write_text(change(was, r, [x.read_text() for x in [main_, *std] if x != file]))
            kept.SHARE = r.choice([300, 30_000])            # with several processes, and with one
            what = both(main_, where, seen, ordinary)
            count[what] += 1
            count["asked"] += asked(main_, r, where)
            if what == "no program":
                other.write_text(there)
                file.write_text(was)
            elif what == "left":
                by[path.name] = by.get(path.name, 0) + 1
    shutil.rmtree(SPACE)
    print(f"{count['same']} times the same C, {count['asked']} times for a law, {count['left']} times left to the ordinary way ({', '.join(f'{k} {v}' for k, v in sorted(by.items())) or 'none'}), {count['no program']} times no program")


main(sys.argv[1:])
