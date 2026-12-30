"""What a hand that is used to another language writes, and what to write here instead. LLP 0068.040.001.

Nobody comes here before something is refused, so a right program takes no longer. A line that is refused is looked at once more: does it say in another way what can be said here? Then it is written
anew, the program is read again with that line, and the message shows it. So what a message tells somebody to write is what the compiler has read, and one mistake hides no other. habit_rows.py has the
habits. All of this only makes messages: what was refused stays refused."""
import os
import re
from ast import literal_eval
from collections import namedtuple
from itertools import islice
from types import GeneratorType

from habit_rows import BLOCK, EVERYWHERE, MEANT, SPACES, STARRED, UNREAD, margin, plain, quoted, shown
from generic import said
from laws import look_at_all
from names import line_in
from program import Program
from syntax import STARTS, Parser, TwoWays, Wrong

Line = namedtuple("Line", "n text why", defaults=((),))     # its number in the file, what stands there now, and why that is something else than before
FEW = 3                                                     # so many lines with the same mistake are shown, and of the others it is said how many there are
WORK = 100_000                                              # so many lines are read again at most: of all rounds together, some 10 seconds, and of one file while lines are written anew, 2 seconds
LONG = 300                                                  # nobody looks at a line with more letters than this: a pattern can take seconds for it, and a hand doesn't write one
COMMENTS = re.compile(r"/\*(.*?)(?:\*/|\Z)|^[ \t]*\"\"\"(.*?)(?:\"\"\"|\Z)|\barm64:[^\n]*\n(?:(?:\t[^\n]*|[ \t]*)(?:\n|\Z))*|" + quoted + r"|//[^\n]*", re.S | re.M)
HEAD = re.compile(r"(?:pub\s+|inline\s+)?(?:fn|law)\s+\w+\s*\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)[^:]*:")
NAMED = re.compile(r"(?:(?:[a-z]\w*\s+)+|(?=[A-Z]))(\w+)")          # what a declaration has a name for, also if its first word is missing
GOES_ON = re.compile(r"(?:[-+*/%&|^~<>=,.:(\[]|\b(?:and|or|not|if|else))$")


class Mended(str):
    """A text with lines that were written anew. `lines` are the numbers that they have in the file, and `was` is what stands there."""

    def __new__(cls, lines, was):
        self = str.__new__(cls, "\n".join(x.text for x in lines))
        self.lines, self.was = [x.n for x in lines], was
        return self


class Look:
    """A line of a declaration that is refused, and what the compiler says to it: with the names that it has for things, and with those of the author. `g` is the program, if all of it could be read."""

    def __init__(self, piece, k, what, file, g=None):
        self.piece, self.k, self.inner, self.what, self.file, self.g = piece, k, what, said(what), file, g
        self.text, self.bare = piece[k].text, plain(piece[k].text)

    def put(self, text, *why):
        """The declaration with this in place of the line. A comment stays with it."""
        x, (first, *more) = self.piece[self.k], [y for y in text.split("\n") if y.strip()] or [""]
        new = Line(x.n, first + self.text[len(self.bare):], x.why + tuple(w for w in why if w and w not in x.why))
        return [*self.piece[:self.k], new, *(Line(x.n, y) for y in more), *self.piece[self.k + 1:]]

    def first(self):
        """What the declaration begins with."""
        return next(filter(None, (plain(x.text) for x in self.piece)), "")

    def above(self, i, j, name, first, why):
        """`first` above the statement that has something from i to j, and `name` in the place of that. What the statement is the block of goes on standing in front."""
        edge, head = margin(self.bare), BLOCK.match(self.bare)
        if not head or head.end() > i:
            return self.put(f"{edge}{first}\n{self.text[:i]}{name}{self.text[j:len(self.bare)]}", why) if not re.match(r"\t*(?:while|else)\b", self.bare) else None
        return self.put(f"{head[0].rstrip()}\n{edge}\t{first}\n{edge}\t{self.text[head.end():i]}{name}{self.text[j:len(self.bare)]}", why)

    def free(self, name):
        """This name, or one like it that nobody has here."""
        there = {w for x in self.piece for w in re.findall(r"\w+", x.text)} | {m[1] for p in self.file.pieces for x in p if (m := NAMED.match(x.text))}
        return next(n for i in range(1, 9999) if (n := f"{name}{i if i > 1 else ''}") not in there)

    def named(self, word, kinds):
        """The declarations that this word can mean, with those of the same file first."""
        return sorted((d for n, d in self.g.decls.items() if d[0] in kinds and self.g.plan.written(n) == word), key=lambda d: where(self.g, d[1])[0] != self.file.path)

    def under(self):
        """Where the lines end that stand further in than this one."""
        deep, k = len(margin(self.text)), self.k + 1
        while k < len(self.piece) and (not plain(self.piece[k].text) or len(margin(self.piece[k].text)) > deep):
            k += 1
        return k

    def begins(self, name):
        """`let`, or `var` if a line behind this one changes it."""
        change = re.compile(rf"(?<![\w.]){name}(?:\[.*\])?\s*(?:\+%|-%|\*%|<<%?|>>|[-+*/%&|^])?=(?!=)|\bedit\s+{name}\b|(?<![\w.]){name}\s*(?:\+\+|--)")
        return "var" if any(change.search(plain(x.text)) for x in self.piece[self.k + 1:]) else "let"

    def fill(self, new, m):
        """`{1}` is what the first pair of brackets has found, `{k}` a name that nobody has, and `{let}` how the name `new` begins."""
        parts = [self.text[a:b] if a >= 0 else "" for a, b in m.regs]
        mine = {n: self.free(n) for n in "kp" if "{" + n + "}" in new}
        if "{let}" in new:
            mine.update(let=self.begins(m["new"]), new=m["new"])
        return new.format(*parts, what=self.what, **mine)

    def by(self, row):
        """The declaration with this line as it may have been meant, if it looks like this habit. Only a text if nobody can say what was meant, but why it is wrong."""
        says, old, new, why = row
        if len(self.bare) > LONG or not says.search(self.what) or not (ms := list(old.finditer(self.bare))):
            return None
        if callable(new):
            return new(self, ms[0])
        if new is None:
            return self.fill(why, ms[0])
        out, at = "", 0
        for m in ms:
            out, at = out + self.text[at:m.start()] + self.fill(new, m), m.end()
        return self.put(out + self.text[at:len(self.bare)], *dict.fromkeys(self.fill(why, m) for m in ms))


class Stops(list):
    """The mistakes that a parser finds, and what is left to read at the first one."""
    left = None

    def append(self, e):
        if self.left is None and type(e) is not TwoWays:
            self.left = [x[1] for x in self.parser.t[self.parser.i:]]
        list.append(self, e)


def from_sign(text, what):
    """What is left of a line, from the sign on that this message is about."""
    sign = m[1] if (m := re.match(r"for `([^`]+)` write ", what)) else literal_eval(what[12:]).split("\n")[0] if what.startswith("cannot read ") else ""
    return text[max(text.find(sign), 0):].strip()


def first_wrong(piece):
    """The first thing in here that nobody can read: is the text one of words, which line is it, what is wrong, and what is left to read there."""
    if not any(plain(x.text) for x in piece):
        return None
    try:
        p = Parser("\n".join(x.text for x in piece), 0)
        p.errors = Stops(p.errors)
        p.errors.parser = p
        p.file()
    except Wrong as e:
        k = min(e.at, len(piece)) - 1
        return 0, k, e.what, from_sign(piece[k].text, e.what)
    return next(((1, min(e.at, len(piece)) - 1, e.what, p.errors.left) for e in p.errors if type(e) is not TwoWays), None)


class File:
    """What a file with mistakes in it says, declaration by declaration."""

    def __init__(self, path, text):
        self.path, self.text = path, text
        self.pieces, self.instead = self.cut(self.commented(text)), {}      # the declarations, and what is read for one that nobody can read
        self.told, self.notes = [], {}                      # what is wrong with those, and what to say for another message
        self.lost, self.partly = set(), set()               # names that nobody knows because of them, and records and sums that have more than is read
        self.unread = set()                                 # lines that nobody can read as they are now, or that mean something else, so no message shows them
        self.pairs, self.records = {}, {}                   # functions that give several values, and those types: the record for them, and its parts
        self.before, self.asked, self.errors = [], {}, set()        # of one round: what was there before, what was written anew for which mistakes, and all mistakes
        self.tried = {}                                     # how many guesses for a mistake were wrong
        self.work = 0                                       # how many lines were read again, so that a long function with a mistake in each line comes to an end
        self.changed = False

    def commented(self, text):
        """The lines, with comments as they are written here."""
        new = {}
        def one(m):
            inside = m[1] if m[1] is not None else m[2]
            if inside is None:                              # a text, a comment or instructions
                return m[0]
            n, edge = text.count("\n", 0, m.start()) + 1, margin(text[text.rfind("\n", 0, m.start()) + 1:])
            new[n] = STARRED,
            if text[m.end():].split("\n", 1)[0].strip():    # something follows on the same line
                return "\n" * inside.count("\n")
            return edge * (m[1] is None) + ("\n" + edge).join(f"// {x.strip(' *' + chr(9))}".rstrip() for x in inside.split("\n"))
        text_ = COMMENTS.sub(one, text) if "/*" in text or '"""' in text else text
        return [Line(n, x, new.get(n, ())) for n, x in enumerate(text_.split("\n"), 1)]

    def cut(self, lines):
        """The declarations, each with all lines up to the next one. What stands above the first one belongs to that."""
        out, deep, on, begun = [[]], 0, False, False
        for x in lines:
            bare = plain(x.text)
            word = re.match(r"[A-Za-z_]\w*", bare)
            if word and begun and (word[0] in STARTS or not deep and not on):       # after a `:` this may be a block that isn't further in
                out.append([])
                deep = 0
            out[-1].append(x)
            if bare:
                deep, on, begun = max(0, deep + sum((c in "([") - (c in ")]") for c in bare)), bool(GOES_ON.search(bare)), True
        return out if begun else []

    def read(self):
        """Writes each declaration so that it can be read. If nobody can say how, it is told what is wrong, and something stands there instead."""
        others = False                                      # what follows a word that begins nothing is no news
        for i, piece in enumerate(self.pieces):
            new, wrong = self.readable(piece)
            self.changed |= bool(wrong) or new is not piece or any(x.why for x in piece)
            self.pieces[i] = new
            word = re.match(r"\w*", next(filter(None, (plain(x.text) for x in new)), ""))[0]
            if wrong:
                k, what = wrong
                if not others or word in STARTS:
                    self.told.append(self.runs_on(i) or (new[k].n, what))
                self.instead[i] = self.stand_in(new, k)
                self.unread |= {x.n for x in new[k:]}
            others = bool(wrong) and word not in STARTS or others and word not in STARTS

    def runs_on(self, i):
        """Does this declaration go on where the next one begins? Then it is said there."""
        if i + 1 < len(self.pieces):
            bare = [b for x in self.pieces[i] if (b := plain(x.text))]
            word = re.match(r"\w*", self.pieces[i + 1][0].text)[0]
            if bare and word in STARTS and (GOES_ON.search(bare[-1]) or sum((c in "([") - (c in ")]") for b in bare for c in b) > 0):
                return self.pieces[i + 1][0].n, f"this goes on with the line above, and `{word}` begins at the edge like something new. Put it further in"

    def first_wrong(self, piece):
        self.work += len(piece)
        return first_wrong(piece)

    def readable(self, piece):
        """The same declaration as somebody can read it, and what is wrong if nobody can: the line, and what to say."""
        wrong = self.first_wrong(piece)
        while wrong and self.work < WORK and not any("arm64:" in x.text for x in piece):
            _, k, what, _ = wrong
            for new in self.ways(piece, k, what):
                if type(new) is str:
                    return piece, (k, new)
                then = self.first_wrong(new)
                if not then or self.is_later(new, then, piece, wrong):
                    piece, wrong = new, then
                    break
            else:
                break
        return piece, wrong and wrong[1:3]

    def is_later(self, new, then, piece, wrong):
        """Has this come any further? In the same line only if less of the same is left to read."""
        at, left, had = lambda p, w: (w[0], p[w[1]].n, w[1] - len(p)), then[3], wrong[3]
        return at(new, then) > at(piece, wrong) or at(new, then)[:2] == at(piece, wrong)[:2] and len(left) < len(had) and had[len(had) - len(left):] == left

    def ways(self, piece, k, what):
        """The same declaration, written anew in one way or another."""
        above = k and ("no block starts above it" in what or GOES_ON.search(plain(piece[k - 1].text)))
        for j in (k, k - 1) if above else (k,):
            look = Look(piece, j, what, self)
            for row in EVERYWHERE:
                if look.by(row):
                    new = piece
                    for i in reversed(range(len(piece))):
                        new = Look(new, i, what, self).by(row) or new
                    yield new
            yield from filter(None, map(look.by, UNREAD))

    def several(self, name, types):
        """The record for a function that gives several values, with the names of its parts. Has another one the same?"""
        known = tuple(types) in self.records
        self.pairs[name] = self.records.setdefault(tuple(types), (Look(self.pieces[0], 0, "", self).free("Both" if len(types) == 2 else "All"), "abcdefgh"[:len(types)]))
        return known, self.pairs[name]

    def stand_in(self, piece, k):
        """What is read for a declaration that nobody can read. A function can still be called, and a record has its other parts."""
        text = "\n".join(plain(x.text) for x in piece).lstrip()
        name = m[1] if (m := NAMED.match(text)) else ""
        if (head := HEAD.search(text.split("\n")[0])) and not re.search(r"\bwait\b", text):
            one = [Line(piece[k].n, " ".join(head[0].split()) + " assert false")]
            if not self.first_wrong(one):
                return one
        rest = piece
        while re.match(r"(?:record|sum)\b", text) and k and len(rest) > 1:
            self.partly.add(name)
            rest = [*rest[:k], *rest[k + 1:]]
            if not (wrong := self.first_wrong(rest)):
                return rest
            k = wrong[1]
        self.lost.add("use" if re.match(r"use\b|\w+(?:\s+[\w./]+)?$", text) else name)   # a word or two alone were a `use` in any language
        return []

    def mended(self):
        return Mended([x for i, p in enumerate(self.pieces) for x in self.instead.get(i, p)] or [Line(1, "const nothing = 0")], self.text)

    def at(self, n):
        """Which declaration this line belongs to."""
        return next((i for i, p in enumerate(self.pieces) if p[0].n <= n <= p[-1].n), None)

    def guesses(self, i, k, what, g):
        """What may have been meant by a line that can be read. Of several guesses for the same only one that leaves nothing wrong in this line is right."""
        for row in MEANT:
            new = Look(self.pieces[i], k, what, self, g).by(row)
            for x, one_of_many in [(x, True) for x in new] if isinstance(new, GeneratorType) else [(new, False)]:
                if x and (type(x) is str or self.work < WORK and not self.first_wrong(x)):
                    yield x, one_of_many

    def mean(self, g, errors):
        """Writes lines anew that can be read and mean nothing, if somebody can say what was meant. `errors` has all in this file, as line and message. Is anything different now?"""
        news = {n for n, what in errors - self.errors}
        worse = {x for x, (i, one_of_many) in self.asked.items() if x in errors or one_of_many and x[0] in news}         # so that wasn't it
        for x in worse:
            self.pieces[self.asked[x][0]], self.tried[x] = self.before[self.asked[x][0]], self.tried.get(x, 0) + 1
        self.before, self.asked, self.errors = list(self.pieces), {}, errors & self.errors | worse if worse else errors  # what is only there because of a wrong guess goes with it
        for n, what in sorted(self.errors - self.notes.keys()):
            i = self.at(n)
            for k in [k for k, x in enumerate(self.pieces[i]) if x.n == n] if i is not None and i not in self.instead else ():
                new, one_of_many = next(islice(self.guesses(i, k, what, g), self.tried.get((n, what), 0), 4), (None, False))
                if type(new) is str:
                    self.notes[n, what] = new
                    self.unread.add(n)
                elif new:
                    self.pieces[i], self.asked[n, what] = new, (i, one_of_many)
                if new:
                    break
        return bool(worse or self.asked)

    def messages(self):
        """What to say about lines that were written anew, or couldn't be: a number, and why. What stands in many lines is shown for the first ones."""
        by, often, out, was = {}, {}, list(self.told), self.text.split("\n")
        for x in (x for p in self.pieces for x in p):
            by.setdefault(x.n, []).append(x)
        whys = {n: list(dict.fromkeys(w for x in xs for w in x.why)) for n, xs in by.items()}
        for n, w in ((n, w) for n, ws in whys.items() for w in ws if w[-1] == ":"):
            often.setdefault(w, []).append(n)
        for n, ws in whys.items():
            out += [(n, w) for w in ws if w[-1] != ":"]
            if ws := [w for w in ws if w[-1] == ":" and (n in often[w][:FEW] or len(often[w]) == FEW + 1)]:
                more = next((f". So do {len(often[w]) - FEW} more lines, up to line {often[w][-1]}" for w in ws if len(often[w]) > FEW + 1 and n == often[w][FEW - 1]), "")
                out.append((n, ", and ".join(w[:-1] for w in ws) + (": " + self.line(by[n], was[n - 1], SPACES in ws)) * (n not in self.unread and any(x.text.strip() for x in by[n])) + more))
        return out

    def line(self, lines, was, edge):
        """What one line has become. Of a function in one line only what it does, if that is what has changed."""
        said = was[len(plain(was)):]                        # a comment that was there is no news
        texts = [(x.text[:-len(said)] if said.strip() and x.text.endswith(said) else x.text).rstrip() for x in lines if x.text.strip()] or [""]
        head = HEAD.match(was)
        out, under = f"`{texts[0] if edge else shown(texts[0]) if head and head[0] != plain(was) and texts[0].startswith(head[0]) else texts[0].strip()}`", False
        for a, b in zip(texts, texts[1:]):
            out += (" and in it " if len(margin(b)) > len(margin(a)) else " and " if under else " and under it ") + f"`{b.strip()}`"
            under = True
        return out


def where(g, at):
    """In which file of the author's this is, and in which line."""
    u = g.views.get(g.first[at >> 16])
    return (os.path.realpath(u.path) if u and u.path and not u.library else None), line_in(g, at)


def again(g, files):
    """The program with all lines that were written anew, and everything in it looked at. What is only wrong because of something else that is told is no news."""
    # @ref LLP 0068.040.001#what-changes — a line that a message tells somebody to write was read by the compiler first, so a guess about a habit cannot teach a second mistake
    texts = {path: f.mended() for path, f in files.items()}
    h = Program(g.path, read=lambda p: texts[q] if (q := os.path.realpath(p)) in texts else g.read(p), moved=g.also)
    early, lost, partly = list(h.errors), {n for f in files.values() for n in f.lost if n}, {n for f in files.values() for n in f.partly}
    look_at_all(h)
    lines, whole = {where(h, e.at) for e in early if type(e) is TwoWays}, {(p, files[p].at(n)) for e in early if type(e) is not TwoWays for p, n in [where(h, e.at)] if p in files}
    missing = "use" in lost or any("there is no file" in e.what for e in early)
    unsure = lost | {m[1] for e in early if (m := re.match(r"(\w+) is already at ", e.what))}      # nobody knows what a line with one of these means
    def follows(e):
        path, n = where(h, e.at)
        line = plain(files[path].text.split("\n")[n - 1]) if path in files else ""
        has = lambda text, names: any(re.search(rf"(?:\b|_){x}\b", text) for x in names)
        return missing and re.match(r"there is no |\w+ is no |.* and no \w+$", e.what) or has(e.what, unsure | partly) or has(line, unsure) or \
            path in files and ((path, n) in lines or (path, files[path].at(n)) in whole)
    h.errors = early + [e for e in h.errors[len(early):] if not follows(e)]
    return h


def look_on(g):
    """All that is wrong with this program, in order, with the lines to write."""
    h, files, size = g, {}, sum(g.texts[i].count("\n") + 1 for i in g.views)
    looked = all(g.cname(d) in g.made for d in g.fns("fn", "pub"))
    for _ in range(min(16, WORK // size)):
        wrong = {}
        for path, n, what in ((*where(h, e.at), e.what) for e in h.errors):
            wrong.setdefault(path, set()).add((n, what))
        wrong.pop(None, None)
        new = {path: File(path, next(h.texts[i] for i, u in h.views.items() if u.path and os.path.realpath(u.path) == path)) for path in wrong.keys() - files.keys()}
        for f in new.values():
            f.read()
        files.update(new)
        changed = any(f.changed for f in new.values()) or any([f.mean(h, wrong.get(path, set())) for path, f in files.items()])     # what the lines mean only once all can be read
        if looked and not changed:
            break
        h, looked = again(g, files), True
    else:
        return []                                           # nobody knows yet which lines are right
    order = {os.path.realpath(u.path): i for i, u in reversed(h.views.items()) if u.path}
    out = {(order.get(path, 0), n, what) for path, f in files.items() for n, what in f.messages()}
    for e in h.errors:
        path, n = where(h, e.at)
        out.add((h.first[e.at >> 16], n, files[path].notes.get((n, e.what), e.what) if path in files else e.what))
    return [f"{h.files[i]}:{n}: {what}" for i, n, what in sorted(out)]


def better(g, plain_):
    """`plain_` is what is wrong with a program, as it was found. The same, with the lines to write."""
    try:
        new = look_on(g)
    except Exception:                                       # a mistake in here must not hide those in the program
        new = []
    return [*new, *(x for x in plain_ if x.startswith("old "))] if new else plain_
