"""What a name means in a file: LLP 0068.027.001. The first of these that there is:

1. what the file declares. It is refused if a file that it uses itself, or the language, has something that the same call could mean: see `alike`
2. what a file declares that it uses itself, one of the library too. It is refused if two of them have it, or one and the language
3. what the file calls open, `open FRAMES, read`: what it means in the file that puts the program together
4. what the language has
5. what only one file of the program has, if this file uses no others and so can't say where its names come from. And what only one file of the library has that is there anyway. A capital letter
   alone isn't looked for there: it stands for any type

So one more declaration can change what a name means in its own file, and for a name that is open, in the file that puts the program together. Elsewhere it changes nothing, or it is refused.

Inside, a name is what its author wrote, as long as only one file has it. If there are more, or if the language has a function that is called so, it gets its file in front: `iter__leave`. The
parser puts these names where a name can mean a declaration (syntax.py). What a file can't mean becomes a `Far`: as the name of something local that is as good as any other, and whoever looks it
up among the declarations hears why it can't be meant. All of this looks at words, before anything is parsed, so both ways to read a program (program.py and kept.py) go by it, and what the parser
finds has to be what was found here.

A file is there once, whatever those who use it call it: `use iter as i` puts an `i_` in front of its names for this file alone. Only one that is given something, `use ring as r with N = 4`, is
there once for each thing that it is given, and those copies need names of their own in C. LLP 0068.029.000."""
import re
from difflib import get_close_matches
from functools import lru_cache
from pathlib import Path

from syntax import TYPES, Far, Wrong, lex

BEGINS = re.compile(r"\n(?=[a-z])(?:(pub[ \t]+|inline[ \t]+|extern[ \t]+|raw[ \t]+)?(fn|law|record|sum|const|type)[ \t]+(\w+)|use[ \t]+(\w+)(?:[ \t]+as[ \t]+(\w+))?([ \t]+with\b(?:,[ \t]*(?://.*)?\n|.)*)?"
                    r"|open[ \t]+(\w+(?:[ \t]*,\s*\w+)*))")      # to look for ends of lines is much faster than for beginnings
OFFERS = re.compile(r"^// For others: ([^.\n]*)(?:\. By a dot: (.*))?", re.M)
LAWS = re.compile(r"(.*?)(_never_stops|_as_before|_fast_as_plain|_fast|)$")      # a law that is made of a function, and the function
KEPT = "pub", "extern", "raw"                               # what C or the linker knows keeps its name
CALLED = "fn", "pub", "extern", "raw"
NUMBER = frozenset("u8 u16 u32 u64 i8 i16 i32 i64 f32 f64".split())
ANY = {"take": 1, "copy": 1, "clear": 1, "alike": 2, "old": 1, "hash": 2, "rank": 1, "rank_is_all": 1, "is_plain": 1}       # those of the language that take any record
EDIT = "take", "clear", "any", "odd"                        # and those that change something
KIND = {"record": "struct", "sum": "enum"}                  # what the parser calls them


def nowhere(g, name):
    """What to say about a name that isn't there."""
    for used, front, _ in (x for u in g.plan.units.values() for x in u.uses if x[1]):
        if name.startswith(front):
            return f"{used}.lsr has no {name[len(front):]}"
    if hasattr(g, "asking"):                                # a kept build has only some of them, and the ordinary one says this again
        return ""
    near = get_close_matches(name, [n for n, d in g.decls.items() if d[0] == "const" and "__" not in n], 1, 0.75)
    return f"there is no {name} here" + (f". There is {near[0]}" if near else "")


def no_function(g, name):
    """What to say about a function that isn't there. A file of the library may have one of that name."""
    if g.decls.get(name, " ")[0] in ("struct", "anystruct"):
        return f"{name} is a record, so each part has its name in front, as in `{name}(x: 1)`"
    if name in ("print", "println", "printf", "trace", "log", "debug"):
        return f"there is no function {name}. `note x` says what x is"
    for f in sorted((Path(__file__).resolve().parent / "std").glob("*.lsr")):
        text = f.read_text()
        if re.search(rf"^(?:pub |inline )?fn {name}\(", text, re.M):
            offers = OFFERS.search(text)
            if mine := [x for x in map(str, g.files) if Path(x).name == f.name and not x.startswith("std/")]:
                return f"there is no function {name} in {mine[0]}, and `use {f.stem}` means that file here. The library has a {f.name} too, with {name} in it, but nobody can reach that one as long as yours has its name. So give yours another"
            return f"there is no function {name}" + (f". `use {f.stem}` brings one" if offers and name in re.findall(r"\w+", " ".join(x or "" for x in offers.groups())) else f". std/{f.name} has one, and only for itself")
    near = get_close_matches(name, [n for n, d in g.decls.items() if d[0] in CALLED and "__" not in n and not n.startswith("std_")], 1, 0.75)
    return f"there is no function {name}" + (f". There is {near[0]}" if near else "")


class Declared(dict):
    """The declarations of a program where some file can't mean some name."""

    def __contains__(self, name, has=dict.__contains__):     # every lookup comes by here
        return has(self, name) if type(name) is not Far else name.refuse()

    def __getitem__(self, name, get=dict.__getitem__):
        return get(self, name) if type(name) is not Far else name.refuse()

    def get(self, name, other=None, get=dict.get):
        return get(self, name, other) if type(name) is not Far else name.refuse()

    def __copy__(self):                                     # as fast as that of a plain one
        return Declared(self)


class Never:
    """The words that a file can't mean. Most are those of files that it doesn't use, and `others` have a reason of their own."""

    def __init__(self, first, owners):
        self.first, self.owners, self.words, self.others, self.fronts = first, owners, set(), {}, {}

    def why(self, w):
        if w in self.others:
            return self.others[w]
        x, mine = self.owners[w][0]
        if (id(x), mine) in self.fronts:
            return f"{w} is at {x.at(mine)}, and this file calls it {self.fronts[id(x), mine]}"
        how = "Say " if x is self.first else f"Say `use {x.path.stem}{f' as {x.stem[:-1]}' if x.stem else ''}`, or "
        return f"{w} is at {x.at(mine)}, in a file that this one doesn't use. {how}`open {w}` if it is for the program to say what {w} is"


def words_of(given):
    """What stands behind `with`: what the file is given, and in which words. In which order says nothing."""
    try:
        words = [t[1] for t in lex(given, 0) if t[0] != "end" and t[1] != ";"]
    except Wrong:                                           # the parser says it
        return "?",
    rows, deep = [], 0
    for w in words:
        if w == "with" or w == "," and not deep:
            rows.append([","])
            continue
        deep += (w in ("[", "(")) - (w in ("]", ")"))
        rows[-1].append(w)
    return tuple(w for row in sorted(rows) for w in row)


def given_by(d):
    """The same of a `use` that the parser has read."""
    return tuple(w for row in sorted((",", n, "=", *(t[4] for t in ts)) for n, ts in d[4].items()) for w in row)


def everywhere(given):
    """Do these words mean the same in each file? Numbers and types of the language do."""
    return all(w in TYPES or w in ("text", "true", "false") or not w.isidentifier() or then == "=" for w, then in zip(given, (*given[1:], "")))


class Unit:
    """A file. If it was given something, all of its names begin with `stem`, so that there can be several."""

    def __init__(self, path, stem, name, text, library):
        self.path, self.stem, self.name, self.library, self.text, self.inner = path, stem, name, library, text, library      # `inner` are also the laws of the library, which may call all that is in there
        self.has, self.uses, self.open = {}, [], {}         # each word that is declared here: where, and what it is
        for m in BEGINS.finditer("\n" + text):              # so `m.start()` is where it is in the text
            before, kind, name, used, as_, given, opened = m.groups()
            if name:
                self.has.setdefault(name, (m.start(), before.strip() if before and before[0] in "pe" else KIND.get(kind, kind)))
            elif used:
                self.uses.append((used, f"{as_}_" if as_ else "", words_of(given) if given else ()))
            else:
                self.open.update((w, m.start()) for w in re.split(r"\s*,\s*", opened))
        for w in re.findall(r"^raw[ \t]+(\w+)[ \t\d]*arm64:", text, re.M) if "\nraw " in text else ():      # instructions say other functions by the names that the linker has
            if w in self.has and self.has[w][1] == "fn":
                self.has[w] = self.has[w][0], "raw"
        self.near = []                                      # the files that it uses, and what it puts in front of their names. One may be there under two names
        self.words = {w for w, (_, kind) in self.has.items() if kind != "law"}      # nobody can mean a law
        said = library and OFFERS.search(text)
        self.offers, self.dots = (self.words & set(re.findall(r"\w+", x or "")) for x in said.groups()) if said else (self.words, self.words)      # what others can mean, and as `x.f()`
        self.dots |= self.offers
        self.hides, self.letters, self.special = {}, set(), None       # see `settle` in Names, and `told`
        self.called, self.inside, self.own, self.far, self.wrong, self.beside = {}, set(), {}, None, [], {}       # what its declarations are called inside, all words that have another name there, what is wrong in which line, and see `behind_dots`

    def takes(self, w, records):
        """What the function takes, as far as words can tell: whether it is lent to change it, and what kind it is, or None if that isn't sure. `records` says of a word whether it is only ever a record or only a sum."""
        i, deep, parts = self.text.index("(", self.has[w][0]) + 1, 0, [""]
        for c in self.text[i:]:
            if c == ")" and not deep:
                break
            deep += (c in "([") - (c in ")]")
            if c == "," and not deep:
                parts.append("")
            else:
                parts[-1] += c
        out, n = [], 0
        for p in parts if parts[0].strip() else ():
            name, colon, t = p.partition(":")
            out.append([name.split()[0] if len(name.split()) > 1 else "", None])
            if colon:
                t = t.strip()
                word_, rest = re.match(r"\w*", t)[0], re.sub(r"^\w*", "", t)
                kind = "number" if word_ in NUMBER else word_ if word_ in ("fn", "bool") or word_ in TYPES or records(word_) else None      # `T` may be anything
                many = word_ == "text" or re.match(r"\[(\]|\+|\d)", rest)
                for x in out[n:]:
                    x[1] = "many" if many else kind
                n = len(out)
        return out

    def line(self, start):
        return self.text.count("\n", 0, start) + 1

    def at(self, w):
        return f"{self.name}:{self.line(self.has[w][0])}"

    def seen(self, w, front):
        """What somebody calls it who uses this file. C knows an `extern` by its own name, and so does everybody."""
        return w if self.has[w][1] == "extern" else front + w

    def means(self, w, at):
        """The name inside of what this file means by a word."""
        return Far(w, self.far, at) if self.far and w in self.far.words else self.own.get(w, w)

    def told(self, words, given):
        """All that these words mean here and might not mean in another file, for the sum of a declaration that is kept."""
        if self.special is None:
            self.special = self.own.keys() | self.letters | (self.far.words if self.far else set())
        mine = words & self.special
        if not mine and not given:
            return ""
        far = self.far.words if self.far else ()
        return repr(([(w, self.own.get(w, w), w in far) for w in sorted(mine - given.keys())], [(w, [(t[1], type(t[1]) is Far) for t in given[w]]) for w in sorted(words & given.keys())]))

    def says(self, d):
        """Was this declaration found here, too?"""
        if d[0] == "held":                                  # that is no name
            return True
        return (d[2], d[3], given_by(d)) in self.uses if d[0] == "use" else self.open.keys() >= set(d[2].split(", ")) if d[0] == "opens" else d[2] in self.inside


class Names:
    """For each file of a program what its words mean. `language` is what the language has and how much each takes, `moved` are more names that get their file in front, and `like` is what the first file counts as."""

    def __init__(self, g, path, found, file_name, std, language, moved=(), like=None):
        self.units, self.fronts, self.said, self.outer, self.real, self.ways, self.copies, self.moved, self.like = {}, {}, {}, {}, {}, {}, {}, set(moved), like
        self.read_all(g, path, found, file_name, std)
        first = self.first = self.units.get((path.resolve(), ""))
        plain, library = [[u for u in self.units.values() if u.library == x] for x in (False, True)]
        owners = {}                                         # what the names of declarations would be without files in front
        for u in self.units.values():
            for w in u.has:
                owners.setdefault(u.seen(w, u.stem), []).append((u, w))
        counts, language = language, {n for n in language if n not in TYPES} | {n for n, xs in owners.items() if n in TYPES and any(u.has[w][1] not in ("struct", "enum", "type") for u, w in xs)}      # `f32` may be a function, and no type
        self.name_all(plain, library, owners, language)
        c_knows = {n: x for n, xs in owners.items() for x in xs if n in language and x[0].has[x[1]][1] in KEPT}
        every = {}                                          # the same without laws, and without the library, which has names of its own inside
        for n, xs in owners.items():
            if xs := [x for x in xs if not x[0].library and x[1] in x[0].words]:
                every[n] = xs
        lent = {}                                           # what the library has for everybody
        for u in library:
            for w in u.offers if u.stem == f"std_{u.path.stem}_" else ():
                lent.setdefault(w, []).append((u, w))
        letters = {n for n, xs in every.items() if len(n) == 1 and n.isupper() and any(u.has[w][1] in ("struct", "enum", "type") for u, w in xs)}      # where nobody has such a type, `T` stands for any
        near = {}
        for u in self.units.values():
            for k, front in u.near:
                if x := self.units.get(k):                  # TypeScript has only records, and they are for everybody, as they are
                    for w in x.words if u.library and x.library else x.offers:
                        for n in {x.seen(w, front), front + w if w in language else x.seen(w, front)}:      # `c_floor` is the one that C has
                            if (x, w) not in (there := near.setdefault(id(u), {}).setdefault(n, [])):       # an `extern` has one name, whatever stands in front
                                there.append((x, w))
        fronted = {front + w: (x, w, front) for u in self.units.values() for k, front in u.near if front and (x := self.units.get(k)) for w in x.words}
        for u in library:
            u.own = {n: x.called[w] for n, xs in near.get(id(u), {}).items() for x, w in xs[:1]}
            u.own.update((w, u.called[w]) for w in u.words)
        for u in plain:
            self.settle(u, first, near.get(id(u), {}), near.get(id(first), {}), every, lent, letters, language, counts, c_knows, fronted)

    def read_all(self, g, path, found, file_name, std):
        """All files, with those that they use themselves."""
        todo = [(path, "")]
        while todo:
            p, stem = todo.pop(0)
            key = self.resolved(p), stem
            if key in self.units:
                continue
            try:
                text = g.read(p)
            except OSError:                                 # it is not there, or it is TypeScript
                continue
            u = self.units[key] = Unit(p, stem, file_name(g, p), text, key[0].parent == std)
            u.inner |= key[0].parent.parent == std
            for name, front, given in u.uses:
                way = self.way(p, name, front, given)
                if way not in self.ways:                    # to ask the disk once is enough
                    there, _, stem2, _ = found(g, p, ("use", 0, name, front, given))
                    if given:                               # the same words in one file mean the same, and numbers and types of the language everywhere
                        stem2 = self.copies.setdefault((self.resolved(there), given, "" if everywhere(given) else key[0]), stem2)
                    self.ways[way] = self.resolved(there), stem2, there
                    todo.append((there, stem2))
                if (self.ways[way][:2], front) not in u.near:
                    u.near.append((self.ways[way][:2], front))

    def way(self, path, name, front, given):
        """All that says where a `use` leads."""
        return path.parent, name, name == path.stem, *((path, front, given) if given else ())

    def stem(self, u):
        """What a file is called. The first one of the version before counts as the one of now."""
        return self.like if self.like and u is self.first else u.path.stem

    def name_all(self, plain, library, owners, language):
        """What each declaration is called inside."""
        for u in library:
            u.called = {w: u.stem + w for w in u.has}
            if u.stem == f"std_{u.path.stem}_":
                self.said.update((n, w) for w, n in u.called.items())
        for n, xs in owners.items():
            if (len(xs) > 1 or n in language) and not all(u.library for u, _ in xs):
                self.moved.add(n)
        fronts = set()
        for u in plain:
            u.called = {w: u.seen(w, u.stem) for w in u.has}
            if self.moved.isdisjoint(u.called.values()):
                continue
            front = re.sub(r"\W", "_", self.stem(u)).rstrip("_") + "__"
            front = "n" * front[0].isdigit() + front
            while any(front.startswith(f) or f.startswith(front) for f in fronts) or front in self.moved or front[:-2] in owners or any(n.startswith(front) for n in owners):
                self.moved.add(front)                       # `iter__u32` is what a function `iter` for u32 is called. The other version of a program has to know that, too
                front = "x" + front
            fronts.add(front)
            for w, n in u.called.items():
                if n in self.moved and u.has[w][1] not in KEPT:
                    u.called[w] = front + n
                    self.outer[front + n], self.said[front + n] = n, f"{self.stem(u)}.{w}" if len(owners[n]) > 1 else n
        for u in self.units.values():
            u.inside = set(u.called.values())
            self.fronts.update((n, n[:-len(w)]) for w, n in u.called.items() if n != w)
            for w, (start, kind) in u.has.items():
                of, made = LAWS.match(w).groups()
                if kind == "law" and made and any(x.has[v][1] in ("fn", "pub", "raw") for x, v in owners.get(of, ())):
                    u.wrong.append((u.line(start), f"{w} is what the law is called that is made of {of}, at {owners[of][0][0].at(owners[of][0][1])}. So this one needs another name"))

    def settle(self, u, first, near, tops, every, lent, letters, language, counts, c_knows, fronted):
        """What the words in this file mean, and why some can't mean anything. `letters` are those that don't stand for any type, and `hides` are words that would mean something else, if it hadn't
        declared them itself."""
        never, means = Never(first, every), {w: (u, w) for w in u.words}
        never.fronts = {(id(x), w): front + w for k, front in u.near if front and (x := self.units.get(k)) for w in x.offers if x.has[w][1] != "extern"}
        for w in {w for w in u.words if w in near or w in counts or w in TYPES} - {"main"} if not u.library else ():      # who reads such a call has to know whom it means
            start, kind = u.has[w]
            what = lambda n: {x.has[n][1] for x in self.units.values() if n in x.has}
            records = lambda n: next(iter(kinds)) if len(kinds := what(n)) == 1 and kinds <= {"struct", "enum"} and (len(n) > 1 or n in u.words or n in near) else None
            if xs := [x for x in near.get(w, ()) if x[0] is not u and alike(u, w, *x, records)]:
                u.wrong.append((u.line(start), f"{w} is at {xs[0][0].at(xs[0][1])} too, which this file uses, and the same words could mean either. So one of them needs another name. Or {apart(*xs[0])}"))
            elif (w in counts or w in TYPES) and (kind in ("struct", "enum", "type") if w in ("text", "Luck") else kind == "const" if counts.get(w, 1) is None else
                                    kind in CALLED and len(got := u.takes(w, records)) in ([counts[w]] if w in counts else [1, 2]) and could_be(w, got, records)):
                if kind not in KEPT or len(re.findall(rf"\b{w}\b", re.sub(r"(?m)^(\s*//|raw\b(?!.*\bfn\b)).*", "", u.text))) > 1:      # what C calls so may be declared here, if nothing else here says the word
                    u.wrong.append((u.line(start), f"the language has something called {w} too, and the same words could mean either. So this one needs another name" + (", or a record as the first thing that it takes" if kind in CALLED else "")
                                    + (f". Or it goes to a file of its own, and who says `use THAT as c` calls it `c_{w}`" if kind in KEPT else "")))
        both = lambda w, xs: f"{w} is at {xs[0][0].at(xs[0][1])} and at {xs[1][0].at(xs[1][1])}"
        for w, xs in near.items():
            if w in u.words:
                continue
            if len(xs) > 1:
                never.others[w] = f"{both(w, xs)}. {apart(*xs[0])}"
            elif w in language:
                never.others[w] = f"{w} is at {xs[0][0].at(xs[0][1])}, and the language has something called {w} too. So call that one something else. Or {apart(*xs[0])}"
            else:
                means[w] = xs[0]
        top = lambda w: [(first, w)] if w in first.words else tops.get(w, [])
        for w, start in u.open.items():
            if w in u.words or w in near:
                u.wrong.append((u.line(start), f"{w} is at {(u if w in u.words else near[w][0][0]).at(w if w in u.words else near[w][0][1])}, so it isn't open here"))
            elif (xs := top(w)) and w in language and w not in first.words:
                never.others[w] = f"{w} is at {xs[0][0].at(xs[0][1])}, and the language has something called {w} too. So {first.name} can't mean either, and nothing here is said by `open`"
            elif len(xs) == 1 and u is not first:
                means[w] = xs[0]
            elif xs and u is not first:
                never.others[w] = f"{both(w, xs)}, and nothing says which one is meant here"
            elif w not in language and (xs := every.get(w)):
                never.others[w] = f"{w} is at {xs[0][0].at(xs[0][1])}, in a file that {first.name} doesn't use. It is for that one to say what {w} is, so it needs the `use`"
        never.others.update((w, f"{w} is at {x.at(mine)}, and C knows it by that name. So here nobody can mean the one that the language has, and that one needs another name")
                            for w, (x, mine) in c_knows.items() if w not in means and w not in never.others)
        never.others.update((n, f"only the compiler calls {said} so") for n, said in self.said.items())
        settled, alone = means.keys() | never.others.keys() | language, not any((x := self.units.get(k)) and not x.library for k, _ in u.near)
        only = lambda w: [x for x in (*(every.get(w, ()) if alone else ()), *lent.get(w, ())) if x[0] is not u and (x[0].library or not x[0].stem)]      # `i_leave` is for those who say `as i`
        for w in (every.keys() - letters if alone else set()) | lent.keys():
            if w not in settled and (xs := only(w)):
                if len(xs) > 1:
                    never.others[w] = both(w, xs) + (f". `open {w}` means the one that {first.name} means" if len(top(w)) == 1 and u is not first else ", and nothing says which one is meant here")
                else:
                    means[w] = xs[0]
        for k, front in u.near:
            if (x := self.units.get(k)) and x.library:
                never.others.update((front + w, f"{w} is at {x.at(w)}, and only for that file itself") for w in x.words - x.offers if front + w not in settled and front + w not in means and (front or w not in every))
        never.others.update((n, f"C knows {w}, at {x.at(w)}, by that name, and so does everybody here, so there is no {n}" if x.has[w][1] == "extern" else
                             f"{n} is at {x.at(w)}, and only for a file that says `use {x.path.stem} as {front[:-1]}`")
                            for n, (x, w, front) in fronted.items() if n not in settled and n not in means and n not in never.others and n not in every)
        never.words = (every.keys() - means.keys() - language) | never.others.keys()
        if never.words:
            u.far = never
        u.own = {w: n for w, (x, mine) in means.items() if (n := x.called[mine]) != w}
        u.beside = {w: x.called[mine] for w, (x, mine) in means.items() if w in behind_dots() and x.has[mine][1] in CALLED and (x is u or w in near)}
        u.letters = letters & means.keys()
        u.hides = {w: near[w][0][0].at(near[w][0][1]) if w in near else "the one of the language" for w in (near.keys() | language) & u.words}
        u.hides.update((w, xs[0][0].at(xs[0][1])) for w in u.words - u.hides.keys() if len(w) > 1 and len(xs := only(w)) == 1)

    def still(self, g):
        """Are the files the same as when this was worked out, and does each `use` still lead to the same one?"""
        try:
            return all(g.read(u.path) == u.text for u in self.units.values()) and \
                all(there.exists() and (there.parent == folder or itself or not (folder / there.name).exists()) for (folder, _, itself, *_), (_, _, there) in self.ways.items())
        except OSError:
            return False

    # The files were read and looked for here, so nobody has to do that again.
    def resolved(self, path):
        if path not in self.real:                           # the way to a folder is only followed once
            if path.parent not in self.real:
                self.real[path.parent] = path.parent.resolve()
            real = self.real[path.parent] / path.name
            self.real[path] = real.resolve() if real.is_symlink() or path.name in ("", "..") else real
        return self.real[path]

    def leads(self, path, d):
        """Where `use NAME` leads, as `found` in generic.py says it, or None."""
        way = self.ways.get(self.way(path, d[2], d[3], given_by(d)))
        return way and (way[2], d[1], way[1], d[4])

    def of(self, path, stem):
        return self.units.get((self.resolved(path), stem)) or NOTHING

    def any_far(self):
        return any(u.far for u in self.units.values())

    def taken_over(self, before):
        """Words that a file has begun to declare itself, although they would mean something without that. `before` is what `declared` said then."""
        for u in self.units.values():
            for w in sorted(u.hides.keys() - set(before.get(u.name, u.words))) if not u.wrong else ():
                if len(re.findall(rf"\b{w}\b", u.text)) > 1:
                    yield f"{u.at(w)}: in this file {w} means this one from now on, and not {u.hides[w]}"

    def declared(self):
        return {u.name: list(u.has) for u in self.units.values() if not u.library}

    def all_called(self, name):
        """The names inside of what somebody may mean who says `leave`, or `iter.leave`."""
        return [n for u in self.units.values() for w, n in u.called.items() if name in (n, self.said.get(n), u.seen(w, u.stem), f"{self.stem(u)}.{w}", f"{u.path.stem}.{w}")]

    def written(self, n):
        """The word that the file with this declaration has for it."""
        return n[len(self.fronts.get(n, "")):]


class Nothing(Unit):
    """A file that has no names of this kind."""

    def __init__(self):
        super().__init__(None, "", "", "", False)
        self.text = None

    def says(self, d):
        return True


NOTHING = Nothing()


def could_be(w, got, records):
    """Could a call of a function that takes these things be one of what the language calls so? For a record and `take`, say, that is asked where it is called: see `surely` in generic.py. tests/names_found.py
    asks the compiler what each of them takes."""
    if not got or [mode == "edit" for mode, _ in got] != [w in EDIT] + [False] * (len(got) - 1):
        return not got
    t = got[0][1]
    kind = records(t) or t
    if kind is None or kind == "struct" or w in TYPES:
        return kind != "struct"
    if w in NUMBER or w in ("guess", "bool"):
        return kind in ("number", "bool", "enum")
    if w in ("fine", "any", "odd", "offset_of"):            # what may fail, luck, which is no word that `takes` knows, and the field of a type
        return False
    if w == "overread":                                     # any place in memory, read as whatever it is
        return True
    if w in ("count", "same_items", "soon", "poison", "unpoison"):
        return kind == "many"
    return w in ANY and kind != "enum" or kind == "number" or kind in TYPES


@lru_cache(None)
def behind_dots():
    """What vectors, lists and `shared` words can do by themselves, `x.last()`. A function that is called the same, here or in a file that this one uses, is never meant there: see `by_dot`."""
    import lanes                                            # not above, because that file needs this one
    from lists import MOVES
    from share import STEPS
    return {*lanes.LANEWISE, *lanes.COMPARE, *lanes.MIX, *lanes.NONE, *lanes.OTHER, "pick", "order", *MOVES, *STEPS}


def alike(a, v, b, w, records):
    """Could the same words mean this one of `a` and that one of `b`? Two functions can be told apart by how many things they take, or by a thing that can't be both."""
    kinds = {a.has[v][1], b.has[w][1]}
    if not kinds <= {*CALLED}:
        return len(kinds) == 1 or not (kinds & {"const"} and kinds & {*CALLED})
    a, b = a.takes(v, records), b.takes(w, records)
    return len(a) == len(b) and all(m == n and (s is None or t is None or s == t) for (m, s), (n, t) in zip(a, b))


def apart(u, w):
    return f"`use {u.path.stem} as {u.path.stem[:1]}` tells them apart, and then it is `{u.path.stem[:1]}_{w}`"
