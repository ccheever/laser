"""Text to tree. A node is a tuple: its kind, where it stands (file * 65536 + line), and its parts."""
import re

TOK = re.compile(r"""[ \t\r]*(?:(?P<nl>(?:\n|//[^\n]*)+)|(?P<num>0[xb][\da-fA-F_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?|'(?:[^'\\\n]|\\.)+')"""
                 r"""|(?P<id>[A-Za-z_]\w*)|(?P<str>"(?:[^"\\\n]|\\.)*")"""
                 r"""|(?P<op>\.\.<|\.\.\+|\+%=|-%=|\*%=|<<%=|<<=|>>=|<<%|\+%|-%|\*%|->|<=|>=|==|!=|&&|\|\||=>|<<|>>|\.\.|\+=|-=|\*=|/=|%=|\|=|&=|\^=|[-+*/%&|^~!<>=(){}\[\],.:;]))""")
LEVELS = [["or"], ["and"], ["not"], ["==", "!=", "<", ">", "<=", ">="], ["|", "^"], ["&"], ["<<", ">>", "<<%"], ["+", "-", "+%", "-%"], ["*", "/", "%", "*%"]]
NOT = LEVELS.index(["not"])
COMPARE, SHIFT, SUM = 3, 6, 7
INFIX = {w for x in LEVELS for w in x if x != ["not"]}
ESCAPES = {"n": b"\n", "t": b"\t", "r": b"\r", "0": b"\0", "\\": b"\\", '"': b'"', "'": b"'"}
SIGNS = {"or": "||", "and": "&&"}                           # what the tree calls them
# What a hand that is used to another language writes, and what it is here.
HABITS = {"&&": "`and`", "||": "`or`", "!": "`not`", "..": "`..<`", "=>": "`:`", ";": "a new line", "{": "`:`, and what belongs to it one tab further in",
          "}": "nothing. A block ends where the lines go back"}
ENDS = {"{": "a block", "}": "the end of the block", ";": "the end of the line"}
# What to write where an `else` stands and none is taken.
ELSE = {":": ". An `else:` stands behind a whole line that begins with `let` or a place, so work it out before: `let ok = … else: …`",
        "the end of the line": ". Where a line gives nothing, or nobody wants what it gives, write `let _ = … else: …`",
        ")": ". Inside of a line it is `a if … else b`, and `let x = … else: 0` is a line of its own"}
SETS = ["=", "+=", "-=", "*=", "|=", "&=", "^=", "<<=", ">>=", "+%=", "-%=", "*%=", "/=", "%=", "<<%="]
STATES = ("let", "var", "if", "while", "for", "match", "return", "wait", "break", "continue", "assert", "note", "pass", "needs", "gives", "keep")
NO_VALUE = ("if", "else", "and", "or", "not", "edit", "let", "var", "match", "while", "for", "return", "pass", "true", "false")      # no name in an expression
BIG = re.compile(r"(?:^|_)[A-Z]")                           # a record for many types may be behind `m_`, if its file is used `as m`
TYPES = frozenset(["bool", *(k + n + x for kinds, n, many in (("ui", "8", "8 16 32 64"), ("ui", "16", "4 8 16 32"), ("uif", "32", "2 4 8 16"), ("uif", "64", "2 4 8")) for k in kinds for x in ("", *("x" + m for m in many.split())))])
GOES_ON = {*INFIX, *SETS, "else", "."}                       # at the end of a line, and not at the beginning of the next
STARTS = ("use", "open", "held", "const", "type", "record", "sum", "fn", "law", "pub", "extern", "inline", "fast", "raw")


class Wrong(Exception):
    """The text is not a program."""

    def __init__(self, at, what):
        super().__init__(what)
        self.at, self.what = at, what


class TwoWays(Wrong):
    """It is one, but it can be read in two ways. What `--old` compares with may be older than this rule."""

SINGLE = "`'…'` is made of single bytes, and a character like this one can have several in UTF-8"


def letters(word, at):
    """The bytes of a text: UTF-8, but `\\x` is one byte, whichever that is."""
    def one(m):
        x, n = m[0][1:], int(m[1] or m[2] or m[3] or "0", 16)
        if x in ESCAPES or m[1]:
            return ESCAPES[x] if x in ESCAPES else bytes([n])
        if m[2] and n < 0x110000 and n >> 11 != 27:
            return chr(n).encode()
        low = re.match(r"\\u([dD][c-fC-F][\da-fA-F]{2})", word[1:-1][m.end():]) if m[3] and n >> 10 == 54 else None      # as JSON writes what has no room in four digits
        n = 0x10000 + (n - 0xd800 << 10) + int(low[1], 16) - 0xdc00 if low else n
        if m[2] or n >> 11 == 27:
            raise Wrong(at, f"there is no character {n:x}" + ". Half of a pair is no character, and each `\\x` is one byte, whichever that is" * (n >> 11 == 27))
        if m[3] and word[0] == "'":
            raise Wrong(at, f"{SINGLE}. Its number is 0x{n:x}")
        raise Wrong(at, f"`\\u{{{n:x}}}` is this character in UTF-8" + f", and `\\x{n:02x}` one byte" * (n < 256) if m[3]
                    else {"x": "`\\x` takes two digits, `\\x1b`", "u": "a character is `\\u{20ac}`, with its number in braces"}.get(x[0], f"there is no `\\{x}` in a text. A backslash itself is `\\\\`, one byte is `\\x1b` and a character `\\u{{20ac}}`"))
    return b"".join(one(m) if m[0][0] == "\\" else m[0].encode() for m in re.finditer(r"\\(?:x([\da-fA-F]{2})|u\{([\da-fA-F]{1,6})\}|u([\da-fA-F]{4})|0\d+|.)|[^\\]+", word[1:-1]))


def lex(text, file, first=1):
    """Tokens: kind, word, where, and whether it is the first thing on its line. The end of a line is `;`, and a block that
    stands further in goes from `{` to `}`. Nobody can write those three."""
    out, i, line, deep, base, depth, new = [], 0, first, 0, file * 65536, 0, False
    text = text.rstrip()
    while i < len(text):
        m = TOK.match(text, i)
        if not m or m.end() == i:
            raise Wrong(base + line, f"cannot read {text[i:i + 20]!r}")
        if text.startswith("arm64:", m.start(m.lastgroup)) and out and (out[-1][0] == "num" or out[-2:-1] and out[-2][1] == "raw"):     # instructions are read by `asm.py`, or by nobody
            start = text.index("\n", m.end()) + 1 if "\n" in text[m.end():] else len(text)
            i = re.compile(r"(?:(?:\t[^\n]*|[ \t]*)(?:\n|\Z))*").match(text, start).end()
            out.append(("asm", text[start:i], base + line + 1, False))
            line, new = line + text.count("\n", m.end(), i), True
            continue
        kind, i = m.lastgroup, m.end()
        word, start = m.group(kind), m.start(kind)
        if kind == "nl":
            line, new = line + word.count("\n"), new or "\n" in word
            continue
        at, last = base + line, out[-1] if out else ("", "")
        if kind == "op" and word == ";" and deep and any(x[1] == "[" for x in out[-8:]):
            raise Wrong(at, "for many equal values make an empty list and then `x.add_many(how_many, value)`")
        if kind == "op" and word in HABITS:
            raise Wrong(at, f"for `{word}` write {HABITS[word]}")
        # A line goes on inside brackets and after a comma or an operator.
        if new and out and not deep and (last[1] in (")", "]", ":") or last[0] != "op" and last[1] not in ("and", "or", "not", "if", "else")):
            margin = text[text.rfind("\n", 0, start) + 1:start]
            if margin.strip("\t"):
                raise Wrong(at, "what belongs to a block stands one tab further in, and here are spaces")
            if last[1] == ":" and len(margin) == depth + 1:
                out.append(("op", "{", at, False))
                depth += 1
            elif last[1] == ":" or len(margin) > depth:
                raise Wrong(at, "a block stands one tab further in" if last[1] == ":" else f"a line goes on only behind an operator, a comma or an open bracket, so put this `{word}` at the end of the line above"
                            if word in GOES_ON else "this stands further in, but no block starts above it")
            else:
                out += [("op", ";", last[2], False)] + [("op", "}", last[2], False), ("op", ";", last[2], False)] * (depth - len(margin))
                depth = len(margin)
        elif new and out and kind == "id" and word in STARTS and text[start - 1] == "\n":      # naming.py looks for declarations there
            raise Wrong(at, f"this goes on with the line above, and `{word}` begins at the edge like something new. Put it further in")
        new = False
        if kind == "op":
            deep += (word in "([") - (word in ")]")
        out.append((kind, word, at, start == 0 or text[start - 1] == "\n"))
    return out + [("op", ";", base + line, False), ("op", "}", base + line, False)] * depth + [("op", ";", base + line, False), ("end", "the end", base + line, True)]


def spaced(tokens, ends=False):
    """The same words again, as an author would write them. `ends`: does a value stand in front of them?"""
    out, sign = "", False                                     # is this a sign in front of a value?
    for kind, _, _, _, w in tokens:
        opens = w in ("(", "[")
        near = not out or out[-1] in "([.~" or sign or w in (")", "]", ",", ".", ":") or opens and ends
        out += w if near else " " + w
        sign = w == "-" and not ends
        ends = kind != "op" and w not in INFIX and w not in ("if", "else", "try") or w in (")", "]")
    return out


class Far(str):
    """A name that this file can't mean, and who knows why: see naming.py."""

    def __new__(cls, name, never, at):
        self = str.__new__(cls, name)
        self.never, self.at = never, at
        return self

    def __reduce__(self):                                   # in another process it is a name like any other: this one has looked at it
        return str, (str(self),)

    def refuse(self):
        raise Wrong(self.at, self.never.why(str(self)))


def own_names(d):
    """The names that a declaration gives to what it takes, or to its parts, and what each is: a "value", a "function" that is filled in, or a "type"."""
    if d[0] in ("fn", "pub", "law"):
        return {n: "function" if type(t) is tuple and t[0] == "fn" else "value" for _, n, t in d[3]}
    if d[0] == "anystruct":
        return {**own_names(d[4]), **dict.fromkeys(d[3], "type")}
    return dict.fromkeys((n for n, _, _ in d[3]), "value") if d[0] == "struct" and d[4] else {}      # only what it says of itself can mean its parts


DECLARED = {"make": 2, "size": 2, "as": 3, "let": 3, "var": 3, "open": 2, "case": 4, "span": 3}       # where the name of a declaration stands in what the parser makes. The one that is called is another


def as_taken(e, names, own):
    """The same, with the names of what a function takes instead of those of declarations that are called the same: `names` says which. Not where only a declaration can be meant."""
    if type(e) is not tuple and type(e) is not list:
        return names.get(e, e) if type(e) is str else e
    but = DECLARED.get(e[0]) if type(e) is tuple and e and type(e[0]) is str else None
    if type(e) is tuple and e[:1] == ("call",) and len(e) == 4 and e[2][0] == "name" and own.get(names.get(e[2][2])) == "value":
        but = 2
    return type(e)(x if i == but else as_taken(x, names, own) for i, x in enumerate(e))


def named_by(x):
    """The names that a part of a body gives to something."""
    return x[2:3] if x[0] in ("let", "var", "for") else x[3:4] if x[0] == "place" else x[4] if x[0] == "open" else x[3] if x[0] == "case" and type(x[3]) is list else x[2:5] if x[0] == "every" else ()


def instead(e, root, new):
    """The way to a place, from another one on."""
    return new if e is root else (*e[:2], instead(e[2], root, new), *e[3:])


def nodes(x):
    """All that the parser made of this."""
    todo = [x]
    while todo:
        x = todo.pop()
        if type(x) is tuple and x and type(x[0]) is str:
            yield x
        if type(x) is tuple or type(x) is list:
            todo += [y for y in reversed(x) if type(y) is tuple or type(y) is list]


class Parser:
    def __init__(self, text, file, given={}, unit=None, first=1):
        """`given` says what stands for the names that this file lacks, and `unit` what its names are called inside, see naming.py. A token has both: its second part is what it is called inside, if it
        means a declaration, and the last one is the word as it was written. That one counts for the grammar, for parameters, parts and cases, and for names of files."""
        self.called, own, far = (unit.called, unit.own, unit.far) if unit else ({}, {}, None)
        self.renamed = own
        never = far.words if far else ()
        self.t, self.given = [], {t[1] for ts in given.values() for t in ts if t[0] == "id"}       # what the other file calls that says nothing here, so these words are as they are inside
        given = {w: [(kind, inside, at, top, inside if kind == "id" else word) for kind, inside, at, top, word in ts] for w, ts in given.items()}
        for kind, w, at, top in lex(text, file, first):
            if kind == "id" and w in given:
                self.t += given[w]
            elif kind == "id" and w in never:
                self.t.append((kind, Far(w, far, at), at, top, w))
            else:
                self.t.append((kind, own.get(w, w) if kind == "id" else w, at, top, w))
        self.i, self.errors, self.plain, self.loops, self.gives, self.takes = 0, [], False, 0, False, {}
        ours = {id(t) for ts in given.values() for t in ts} if self.given else ()
        for t in self.t if ours else ():
            if t[1] in self.given and len(t[1]) == 1 and t[1].isupper() and t[1] not in unit.letters and id(t) not in ours:
                self.errors.append(Wrong(t[2], f"this file is given the type {t[1]}, and here {t[1]} stands for any type. One of the two needs another name"))
        self.bare = None                                    # the last call with an `else:` and nothing in front of it
        self.devices, self.about = {}, None                 # records that stand for a device: where each is, and what it changes by itself
        self.claims, self.claimed = [], {}                  # who holds what, for each declaration: see holds.py. No tree has any of it
        self.spans = {}                                     # from which token to which a declaration goes: see generic.py

    def at(self, *words):
        t = self.t[self.i]
        return t[0] in ("id", "op") and t[4] in words

    def ahead(self, n, kind=None, word=None):
        k, _, _, _, w = self.t[min(self.i + n, len(self.t) - 1)]
        return (kind is None or k == kind) and (word is None or w == word)

    def here(self):
        return self.t[self.i][2]

    def fail(self, what):
        kind, _, _, _, word = self.t[self.i]
        more = ELSE.get(what, "") if word == "else" else ", a word of the language" if what == "a value" and word in NO_VALUE else ""
        raise Wrong(self.here(), f"expected {what}, found {ENDS[word] if kind == 'op' and word in ENDS else repr(word)}{more}")

    def take(self, *words):
        if self.at(*words):
            self.i += 1
            return self.t[self.i - 1][4]

    def need(self, *words):
        return self.take(*words) or self.fail(" or ".join(ENDS.get(w, w) for w in words))

    def word(self, part=False):
        """A name as it is inside, or `part`, as it was written."""
        if self.t[self.i][0] != "id":
            self.fail("a name")
        if self.takes and not part:
            self.taken()
        self.i += 1
        if "_once" in self.t[self.i - 1][1] and re.search(r"_once\d+_at\d+$", self.t[self.i - 1][1]):
            raise Wrong(self.t[self.i - 1][2], f"{self.t[self.i - 1][4]} is how the compiler calls the turns of a loop that runs at once, so this needs another name")
        return self.t[self.i - 1][4 if part else 1]

    def taken(self):
        """What a function takes, or a record has, comes before a declaration that is called the same, except where only a declaration can be meant: as a type, or as what is called."""
        kind, inside, at, top, w = self.t[self.i]
        what = self.takes.get(w)
        if what == "function" or what == "value" and not self.ahead(1, "op", "("):
            self.t[self.i] = kind, w, at, top, w            # for `filled` in generic.py too

    def meant(self):
        """The name of a declaration."""
        kind, inside, at, top, w = self.t[self.i]
        if self.takes.get(w) == "type":
            self.t[self.i] = kind, w, at, top, w
        elif kind == "id":
            self.i += 1
            return inside
        return self.word(True)

    def whole(self, at, what, most):
        """A number that stands there as it is, and not for a value."""
        text, self.i = self.t[self.i][1], self.i + 1
        n = int(text, 0) if text[:2] in ("0x", "0b") or text.replace("_", "").isdigit() else 0
        if not 0 < n <= most:
            raise Wrong(at, f"{what} is a whole number from 1 to {most}, and not {text}")
        return n

    def names_it(self):
        """The name that a declaration has inside."""
        w = self.word(True)
        return self.called.get(w, w)

    def bracketed(self, one):
        """What stands in brackets. `as` is about bytes in there, also in a `wait`."""
        was, self.plain = self.plain, False
        got = one()
        self.plain = was
        return got

    def many(self, close, one):
        """Things between commas, up to a bracket."""
        out = []
        while not self.take(close):
            out.append(self.bracketed(one))
            if not self.at(close):
                if self.at("else"):
                    raise Wrong(self.here(), "`else:` is for a whole line that begins with `let` or a place, and not for a part of one. Give this part a line of its own: `let x = … else: …`")
                if not self.take(","):
                    self.fail(f"`,` or `{close}`")
        return out

    def lines(self, one):
        """What stands in a block, each on its line."""
        self.need("{")
        out = [one()]
        while not (self.at(";") and self.ahead(1, "op", "}")):
            self.need(";")
            out.append(one())
        self.i += 2
        return self.flat(out)

    def flat(self, out):
        """One line may stand for several things."""
        return [x for y in out for x in (y[1] if y[0] == "several" else [y])]

    def parts(self, one):
        """What a record or a sum has, between commas or on lines of their own."""
        def row():
            out = one()
            while self.take(","):
                out += one()
            return out
        self.need(":")
        return [x for r in self.lines(row) for x in r] if self.at("{") else row()

    # Types: a name, then [n] for an array and [] for a loan of one.
    def type(self):
        if self.at("fn") and self.ahead(1, "op", "("):      # a function that is filled in where it is called: fn(T) -> K
            self.i += 2
            def one():
                mode = self.take("edit") or "read"
                if self.at("shared") and self.ahead(1, "id"):
                    raise Wrong(self.here(), "a function that is handed over takes nothing as `shared`, only what it looks at and, with `edit`, what it changes")
                if self.ahead(1, "op", ":"):
                    raise Wrong(self.here(), "the type of a function has only the types of what it takes, `fn(T, u32) -> u32`, or `fn(edit T, u32)` if it changes the first one")
                return mode, self.type()
            takes = self.many(")", one)
            modes = tuple(mode for mode, _ in takes)
            gives = self.type() if self.take("->") else None
            return "fn", tuple(t for _, t in takes), ("or", gives, self.type()) if self.take("or") else gives, *[modes] * ("edit" in modes)
        t = self.word(True) if self.t[self.i][4] in TYPES else self.meant()      # a function may be called `f32`, and a type can't
        while self.at("["):
            start, some = self.i, self.types()
            if some and (len(some) > 1 or not isinstance(some[0], str)):       # `Pool[Node]` looks like an array until all names are known
                t = "of", t, some
                continue
            self.i = start + 1
            t = ("loan", t) if self.at("]") else ("list", t) if self.take("+") else ("array", t, self.length())
            self.need("]")
        return t

    def length(self):
        """How many an array has. Only a declaration can say that, and nothing that a function takes."""
        takes, self.takes = self.takes, {}
        try:
            return self.expr()
        finally:
            self.takes = takes

    def types(self):
        """The types between `[` and `]` behind a name with a capital letter, if there are any. Otherwise nothing has happened."""
        start = self.i
        try:
            if BIG.search(self.t[start - 1][4]) and self.take("["):
                some = [self.type()]
                while self.take(","):
                    some.append(self.type())
                self.need("]")
                return tuple(some)
        except Wrong:
            pass
        self.i = start

    def lent(self):
        """How something is lent. `shared` is a name like any other where no name follows it."""
        if self.at("shared") and self.ahead(1, "id") and not self.t[self.i + 1][4] in ("and", "or", "if", "else", "in"):
            self.i += 1
            return "shared"
        return self.take("edit") or "read"

    def params(self):
        """a, edit b, c: T, where c is lent as b is"""
        group = [(self.lent(), self.called_now(True))]
        while self.take(","):
            mode = self.lent()
            group.append((group[-1][0] if mode == "read" else mode, self.called_now(True)))
        self.need(":")
        t = self.type()
        return [(mode, name, t) for mode, name in group]

    def result(self):
        """What a function gives, and `plain` if that is never a reference."""
        if self.at("plain") and self.ahead(1, "id") and self.t[self.i + 1][4] != "or":
            self.claims.append(("plain", self.here(), ""))
            self.i += 1
        return self.type()

    def called_now(self, part=False):
        """What has this name from here on."""
        if self.at(*NO_VALUE):
            raise Wrong(self.here(), f"`{self.t[self.i][4]}` is a word of the language, so nothing can be called that")
        return self.named_plain(part)

    def part_called(self):
        """What an arm calls a part of its case."""
        if self.at("true", "false", "-") or self.t[self.i][0] not in ("id", "op"):
            raise Wrong(self.here(), "here stand new names for what the case has, and nothing is asked about it. Take a name and ask inside, as in `Some(x): if x == 3: …`")
        return self.called_now()

    def named_plain(self, part=False):
        """A name, and `plain` in front of it if what it stands for is never a reference."""
        plain, at = self.at("plain") and self.ahead(1, "id") and self.take("plain"), self.here()
        name = self.word(part)
        if plain:
            self.claims.append(("plain", at, name))
        return name

    def held_by(self, at, name):
        """`= … held by t`: who keeps this alive."""
        if self.at("held") and self.ahead(1, "id", "by"):
            self.i += 2
            by = [self.word()]
            if self.at("."):
                raise Wrong(self.here(), f"`held by` takes a name, so first `let t = {by[0]}.…`, and then `held by t`")
            while type(name) is not tuple and self.take(","):      # behind an argument the next one follows
                by.append(self.word())
            self.claims.append(("by", at, name, by))

    def fields(self):
        """a, b: T, or a fact about every element of a list: each x, i in list: …"""
        at = self.here()
        if self.at("each") and self.ahead(1, "id"):
            self.i += 1
            n, i = self.called_now(), self.called_now() if self.take(",") else None
            self.need("in")
            name = self.word(part=True)
            if self.at("."):
                raise Wrong(at, f"a record says such a thing of its own lists, and this one lies in {name}. The record there can say it, or a function with `needs` and `gives`")
            self.need(":")
            return [("each", at, n, i, name, self.expr())]
        moves = self.about and self.ahead(1, "id") and self.take("shared")
        group = [self.named_plain(True)]
        while self.take(","):
            group.append(self.named_plain(True))
        self.about and self.about[1].update(group if moves else ())
        self.need(":")
        t = self.type()
        return [(name, at, t) for name in group]

    def file(self):
        out = []
        while self.t[self.i][0] != "end":
            try:
                start, self.claims = self.i, []
                d = self.declaration()
                self.takes = self.mine(d)
                if self.takes:                             # some of its words mean something else than was thought
                    self.i, self.claims = start, []
                    d, self.takes = self.declaration(), {}
                if self.given:
                    self.apart(d)
                out.append(d)
                if self.claims:
                    self.claimed[d[2]] = self.claims
                if out[-1][0] not in ("fast", "block", "asm", "raw", "held"):  # which have the name of their function, or none
                    self.spans[out[-1][2]] = start, self.i
                self.need(";")
            except Wrong as e:                          # say what is wrong with the others too
                self.errors.append(e)
                self.i, self.plain, self.gives, self.takes, self.about = self.i + 1, False, False, {}, None
                while self.i < len(self.t) and not (self.t[self.i][3] and self.t[self.i][4] in (*STARTS, "the end")):
                    self.i += 1
                self.i = min(self.i, len(self.t) - 1)
        return out

    def mine(self, d):
        """What this takes or has, if a declaration with another name inside is called like one of these: see `taken`."""
        own = own_names(d) if self.renamed else {}
        return own if any(n in self.renamed for n in own) else {}

    def apart(self, d):
        """What stands behind `use … with` is something of the program. Nothing in this file may be called the same, or it would be meant there."""
        same = self.given & {*own_names(d), *(n for x in nodes(d) for n in named_by(x))}
        if same:
            raise Wrong(d[1], f"this file is given {min(same)}, and here something else is called so. One of the two needs another name")

    def declaration(self):
        at, word, self.loops = self.here(), self.word(True), 0
        if word == "use":
            name, stem, given = self.word(True), self.word(True) + "_" if self.take("as") else "", {}
            if self.at(","):
                raise Wrong(self.here(), "one `use` is for one file, so the next one needs a line of its own")
            while self.take("with", *(",",) * bool(given)):  # NAME = the words that stand for it
                key, start = self.word(True), self.need("=") and self.i
                if self.t[self.i][0] == "num":
                    self.i += 1
                else:
                    self.type()
                given[key] = self.t[start:self.i]
            return "use", at, name, stem, given
        if word == "open":                                  # names that the program says what they are: see naming.py
            names = [self.word(True)]
            while self.take(","):
                names.append(self.word(True))
            return "opens", at, ", ".join(names)
        if word == "held":                                  # who holds what C hands to the functions of this file: see holds.py
            names = [self.word(True)]
            while self.take(","):
                names.append(self.word(True))
            return "held", at, tuple(names)
        if word == "const":
            name = self.names_it()
            t = self.type() if self.take(":") else None
            self.need("=")
            e = self.expr()
            if e[0] in ("str", "list") and (t[0] == "loan" if t else e[0] == "str"):      # as long as what stands there
                t = "array", t[1] if t else "u8", ("num", at, len(e[2]))
            return "const", at, name, t, e
        if word == "type":
            return "type", at, self.names_it(), self.need("=") and self.type()
        if word == "record":
            name, letters = self.names_it(), self.many("]", lambda: self.word(True)) if self.take("[") else None
            if self.about and self.take("at"):
                self.about[0] = self.word() if self.t[self.i][0] == "id" and self.ahead(1, "op", ":") else (
                    self.whole(at, "where a device is", (1 << 64) - 1), self.need(",") and self.whole(at, "how many bytes the registers of a device take", 1 << 32))
            rows = self.parts(self.fields)
            if letters is not None:
                if not letters or any(len(x) > 1 or not x.isupper() for x in letters):
                    raise Wrong(at, "what stands for a type is one capital letter, as in `record Map[K, V]:`")
                return "anystruct", at, name, letters, ("struct", at, name, [x for x in rows if len(x) == 3], [x for x in rows if len(x) > 3])
            return "struct", at, name, [x for x in rows if len(x) == 3], [x for x in rows if len(x) > 3]
        if word == "sum":
            name, to_c = self.names_it(), ()
            if self.take("for"):                            # what C gets if a door fails with it: a type, and a number of it
                if self.word(part=True) != "C":
                    raise Wrong(at, f"`sum {name} for C u64(1): …` says what C gets if a `pub fn` fails with it")
                to_c = self.type(), self.need("(") and self.expr()
                self.need(")")
                to_c = to_c,
            return "enum", at, name, self.parts(self.case), *to_c
        if word == "fast":                                  # another body for a function: it changes the time and never the answer
            name = self.word()
            if self.t[self.i][0] == "num":                  # a block: so many turns of the loop in `name` at once
                turns, most = self.whole(at, "how many turns a block has", 65536), 0
                if self.t[self.i][1] == "*" and self.t[self.i + 1][0] == "num":
                    self.i += 1
                    most = self.whole(at, "how many blocks run in a row", 0xffffffff)
                if self.t[self.i][0] == "asm":              # and that in instructions
                    self.i += 1
                    return "asm", at, name, turns, most, *self.t[self.i - 1][1:3]
                if most:
                    raise Wrong(at, f"how many blocks run in a row is only said of instructions, `fast {name} {turns} * {most} arm64:`")
                return "block", at, name, turns, self.body(word)[0]
            return "fast", at, name, self.body(word)[0]
        if word == "raw" and self.at("record"):             # what stands for a device
            self.about = [None, set()]
            d = self.declaration()
            if d[0] != "struct":
                raise Wrong(at, "a device is one record and not one for each type")
            self.devices[d[2]], self.about = tuple(self.about), None
            return d
        if word == "raw":                                   # what ships in the place of a function, on its author's word
            name, begins = self.word(), 4
            if self.t[self.i][0] == "num":
                begins = self.whole(at, "where a function begins", 1 << 30)
                if begins < 4 or begins & begins - 1:
                    raise Wrong(at, "a function begins at a multiple of 4, 8, 16 and so on")
            if self.t[self.i][0] != "asm":
                self.fail("`arm64:`")
            self.i += 1
            return "raw", at, name, begins, *self.t[self.i - 1][1:3]
        if word in ("fn", "law", "pub", "extern", "inline"):
            kind = self.need("fn") and word if word in ("pub", "extern", "inline") else word
            name = self.names_it()
            if self.t[self.i - 1][4] == "size":
                raise Wrong(at, "`size(…)` is how many bytes a type has, so nothing else can be called that")
            if self.at("["):
                raise Wrong(at, "a function doesn't list its types: one capital letter in what it takes stands for any type, as in `fn first(xs: T[]) -> T:`")
            self.need("(")
            params = [p for group in self.many(")", self.params) for p in group]
            gives = self.result() if self.take("->") else None
            if self.take("or"):
                gives = "or", gives, self.type()
            body, ships = (self.harmless(at), None) if kind == "extern" else self.body(kind)
            return ("fn" if kind == "inline" else kind, at, name, params, gives, body, *[ships or kind] * bool(ships or kind == "inline"))
        self.i -= 1
        self.fail("a declaration")

    def harmless(self, at):
        """What a function in C says of itself: `quiet`, or `holds f, self`, and `takes x` for what it only holds until it has used it."""
        if self.take(":"):
            if self.at("holds") or self.at("takes"):
                while (word := "holds" if self.at("holds") else "takes" if self.at("takes") else None) and self.ahead(1, "id"):
                    self.need(word)
                    self.claims.append((word, at, self.word()))
                    while self.take(","):
                        if (self.at("holds") or self.at("takes")) and self.ahead(1, "id"):
                            break
                        self.claims.append((word, at, self.word()))
                    else:
                        return
            self.need("quiet")
            self.claims.append(("quiet", at))

    def holds(self, at):
        self.need("holds")
        self.claims.append(("holds", at, self.word()))
        while self.take(","):
            self.claims.append(("holds", at, self.word()))

    def body(self, kind):
        """What a function does, and what it promises of its machine code. That stands at its start, once, and is no part of what it does."""
        body = self.block()
        said, top = [s for s in nodes(body) if s[0] == "ships" and len(s) == 8], next((k for k, s in enumerate(body) if s[0] not in ("needs", "gives", "fails", "ships", "undone")), len(body))
        for s in said[1:] if any(s[0] == "ships" for s in body[:top]) else said:
            raise Wrong(s[1], "`ships` stands once in a function, at its start, beside `needs` and `gives`")
        if said and kind not in ("fn", "pub"):
            raise Wrong(said[0][1], "this becomes a part of whoever calls it, so it has no machine code of its own. Whoever calls it can promise something" if kind == "inline" else "a law doesn't ship" if kind == "law" else
                        "a promise stands in the function itself, and holds for all that ships in its place")
        return [s for s in body if s[0] != "ships"], said[0] if said else None

    def ships(self, at):
        """ships no check, no call, 12 a turn, no memory, only send, log"""
        what = {}
        while not self.at(";"):
            kind, _, here, _, word = self.t[self.i]
            if kind == "num":
                self.i += 1
                key = self.need("a") and self.need("turn")
                if not word.isdigit() or not 0 < int(word) < 1 << 20:
                    raise Wrong(here, "how many instructions a turn takes at most is a whole number, and one at least")
            elif word == "only":
                self.i += 1
                key, word = "extern", [self.meant()]
                while self.at(",") and self.t[self.i + 1][0] == "id" and self.t[self.i + 1][4] not in ("no", "only"):
                    self.i += 1
                    word.append(self.meant())
            else:
                key = self.need("no") and self.need("check", "call", "memory", "extern")
            if key in what:
                raise Wrong(here, "this is promised twice")
            what[key] = int(word) if key == "turn" else ", ".join(word) if isinstance(word, list) else ""
            if not self.at(";"):
                self.need(",")
        return "ships", at, "check" in what, "call" in what, what.get("turn", 0), "memory" in what, "extern" in what, what.get("extern", "")

    def case(self):
        name, before = self.word(part=True), len(self.claims)
        parts = [(n, t) for group in self.many(")", self.fields) for n, _, t in group] if self.take("(") else []
        self.claims[before:] = [("plain", at, f"{name}.{n}") for _, at, n in self.claims[before:]]
        return [(name, parts, self.expr() if self.take("=") else None)]

    def block(self):
        """What follows `:`, on the same line if it is one thing."""
        self.need(":")
        if self.at("if", "while", "for", "match"):
            self.fail("a new line")
        out = self.lines(self.stmt) if self.at("{") else self.flat([self.stmt()])
        return [] if len(out) == 1 and out[0][0] == "pass" else out

    def each_of(self, at, mode, name, i, xs, body, by=None, once=False):
        """`for x in xs` is a loop over the numbers, with a name for the element. With `by n`, it goes through pieces of n elements, and `i` is the number of the first one in there. The
        last piece may be shorter."""
        self.loops += 1
        first, root = [], xs
        while root[0] in ("dot", "at", "cut", "as"):
            root = root[2]
        if root[0] != "name":                               # what a call gives gets a name that nobody can write
            if mode == "edit" or once:
                raise Wrong(at, "nobody has this list but the loop, so what it changes there would be lost. Give the list a name first: `var xs = ...`")
            it = f" list{self.loops}"                       # a text is there anyhow, so it is only looked at
            first, xs = [("place", at, "read", it, root) if root[0] == "str" or root[0] == "try" and root[2][0] in ("name", "dot", "at") else ("let", at, it, None, root, None)], instead(xs, root, ("name", at, it))
        named, kept = lambda n: ("name", at, f" {n}{self.loops}"), next((k for k, s in enumerate(body) if s[0] != "keep"), len(body))
        if xs[0] in ("cut", "as") or once or by:            # a piece gets a name that nobody can write, and is worked out once
            first, xs = [*first, ("place", at, mode, f" piece{self.loops}", xs)], named("piece")
        else:
            more, xs = self.held(xs)
            first = [*first, *more]
        i, size, turn = i or f" n{self.loops}", ("dot", at, xs, "len"), named("turn")[2]
        if by:                                              # the next piece begins where this one ends, so there is nothing to multiply
            much, start, b = named("by"), named("from"), lambda op, x, y: ("bin", at, op, x, y)
            first += [("let", at, much[2], "u32", by, None), ("assert", at, b(">", much, ("num", at, 0))), ("var", at, start[2], "u32", None, None)]
            some = [("if", at, b(">=", start, size), [("break", at)], []), ("let", at, i, None, start, None), ("set", at, start, "+=", ("call", at, ("name", at, "$min"), [much, b("-", size, start)])),
                    ("place", at, mode, name, ("cut", at, xs, ("name", at, i), start, False))]
        else:
            some, turn = [("place", at, mode, name, ("at", at, xs, ("name", at, i)))] if name != "_" else [], i
        loop = "for", at, turn, ("num", at, 0), size, body[:kept] + some + body[kept:]
        about = (name, i, xs, by and much, body[kept:]) if mode == "edit" else ["list", name, i, xs, by and much, by and start[2], loop, body[kept:]]
        return ("several", [*first, *[("once", at, 1, about)] * once, loop]) if first else loop

    def held(self, e):
        """The list of a loop, `nodes[at].kids`, is the same one in each turn. So each number on the way there gets a name: a turn may change `at`, also as `at.up()` or by another name."""
        if e[0] not in ("dot", "at", "cut", "as"):
            return [], e
        (first, base), rest = self.held(e[2]), list(e[3:])
        for k, x in enumerate(rest if e[0] != "as" else ()):    # there it is a type that follows
            if isinstance(x, tuple) and x[0] != "num":
                n = f" at{self.loops}_{len(first)}"
                first, rest[k] = [*first, ("let", x[1], n, None, x, None)], ("name", x[1], n)
        return first, (*e[:2], base, *rest)

    def at_once(self):
        """Two words that nobody could mean something else with here."""
        if self.at("at") and self.ahead(1, "id", "once"):
            self.i += 2
            return True
        return False

    def stmt(self):
        at = self.here()
        if self.at("edit", "read") and self.ahead(1, "id") and self.ahead(2, "op", "="):     # a name for a place
            return self.or_else("place", at, self.word(True), self.word(), self.need("=") and self.expr())
        word = self.take(*STATES)
        if word not in (None, "let", "var") and self.at(*SETS):
            raise Wrong(at, f"`{word}` begins a statement of its own, so a variable that changes needs another name")
        if word in ("let", "var"):
            return self.binding(word, at)
        if word == "if":
            cond, tight = self.expr(), not self.ahead(1, "op", "{")
            yes, no = self.block(), []
            if tight and yes and (yes[0][0] == "check" or yes[0][0] in ("let", "var") and yes[0][5] and (yes[0][5][0][0] == "instead" or self.bare == yes[0][1])):
                raise Wrong(yes[0][1], "this `else` would be for a check that fails, not for the `if`. Give what follows the `if` a line of its own")
            if self.at(";") and self.ahead(1, "id", "else"):
                self.i += 2
                no = [self.stmt()] if self.at("if") else self.block()
            return "if", at, cond, yes, no
        if word == "while":
            return "while", at, self.expr(), self.block()
        if word == "for":
            lent, name = self.take("edit"), self.called_now()
            i = self.called_now() if self.take(",") else None
            self.need("in")
            lo = self.expr()
            if not lent and not i:
                if self.take("..<"):
                    hi, once = self.expr(), self.at_once()
                    loop = "for", at, name, lo, hi, self.block()
                    return ("several", [("once", at, 1, ["range", loop]), loop]) if once else loop
            if self.at("..<"):
                self.fail("a list")
            by = self.expr() if self.at("by") and self.take("by") else None
            once = self.at_once()
            return self.each_of(at, "edit" if lent and name != "_" else "read", name, i, lo, self.block(), by, once)
        if word == "match":
            what = self.expr()
            self.need(":")
            return "match", at, what, self.lines(self.arm)
        if word == "return":
            e = None if self.at(";") else self.expr()
            e and self.held_by(at, "")
            return word, at, e
        if word == "wait":                                  # `as` gives this place a name, for a law that looks in from outside
            self.plain = True
            e = None if self.at(";", "as") else self.expr()
            self.plain = False
            return word, at, e, self.word(True) if self.take("as") else None
        if word in ("needs", "gives", "keep"):
            return word, at, self.promise(word == "gives")
        if not word and self.at("fails") and self.t[self.i + 1][0] in ("id", "num", "str"):       # what holds when a function fails. A name may still be called that
            return self.word(True), at, self.promise(True)
        if not word and self.at("ships") and (self.ahead(1, "op", ";") or self.ahead(1, "id", "no") or self.ahead(1, "id", "only") or self.ahead(1, "num")):      # a name may still be called that
            self.i += 1
            return self.ships(at)
        if not word and self.at("tasks") and self.ahead(1, "op", ":"):      # see tasks.py
            from tasks import written_out
            self.i += 1
            return written_out(at, self.block())
        if not word and self.at("change") and self.ahead(1, "id") and self.ahead(2, "op", ":"):      # what this record says of its elements may be false for a while
            self.i += 1
            name = "name", self.here(), self.word()
            return "change", at, name, self.block()
        if not word and self.at("with") and self.ahead(1, "id"):       # see within.py
            self.i += 1
            calls = [("do", self.here(), self.expr())]
            while self.take(","):
                calls.append(("do", self.here(), self.expr()))
            return "with", at, calls, [], self.block()
        if not word and self.at("undone") and self.ahead(1, "id", "by"):
            self.i += 2
            back, mark = self.word(), None
            if self.take("("):
                mark = self.word()
                self.need(")")
            return "undone", at, back, mark
        if not word and self.at("holds") and self.ahead(1, "id"):      # see holds.py
            self.holds(at)
            return "several", []
        if not word and self.at("held") and self.ahead(1, "id"):       # C holds this as long as the function runs
            self.i += 1
            self.claims.append(("held", at, self.word()))
            while self.take(","):
                self.claims.append(("held", at, self.word()))
            return "several", []
        if not word and self.at("quiet") and self.ahead(1, "op", ";"):
            self.take("quiet")
            self.claims.append(("quiet", at))
            return "several", []
        if word == "assert" and self.at("each") and self.ahead(1, "id"):
            return word, at, self.every()
        if word in ("note", "assert"):
            e = [self.expr()]
            while self.take(","):
                e.append(self.expr())
            return ("note", at, e) if word == "note" else ("assert", at, *(e if len(e) == 1 else self.fail("one thing to assert")))
        if word:
            return word, at
        if self.at("at") and self.ahead(1, "id", "once") and self.ahead(2, "op", ":"):
            self.i += 2
            what = self.block()
            return "several", [("once", at, len(what), None), *what]
        left = self.expr()
        op = self.take(*SETS)
        if not op and left[0] in ("call", "try") and self.take("else"):       # `xs.add(x) else: …`, and nobody wants what it gives
            other, self.bare = self.block(), at
            return "let", at, "_", None, left, other
        if not op:
            return "do", at, left
        e = self.expr()
        self.held_by(at, left[2] if left[0] == "name" else None)
        return self.or_else("set", at, left, op, e)

    def promise(self, gives):
        """What holds. In `gives` and `fails`, `result` is what the function gives, whatever else is called so."""
        self.gives = gives
        e, self.gives = self.every(), False
        return e

    def or_else(self, *s):
        """`PLACE = VALUE else: …`: what happens if a check in this line fails."""
        if not self.take("else"):
            return s
        other = self.block()
        return "check", s[1], s, [("instead", *other[0][1:])] if s[0] == "set" and len(other) == 1 and other[0][0] == "do" else other

    def every(self):
        """each x, i in xs: …, or each x before y in xs: …, or anything else"""
        at = self.here()
        if not (self.at("each") and self.ahead(1, "id")):
            return self.expr()
        self.i += 1
        n = self.called_now()
        i = self.called_now() if self.take(",") else None
        m = self.called_now() if not i and self.take("before") else None
        self.need("in")
        xs = self.expr()
        self.need(":")
        return "every", at, n, i, m, xs, self.every()

    def binding(self, word, at):
        _, kind, _, _, plain = self.t[self.i]
        if word == "var" and self.at(*STATES) and not self.at(*NO_VALUE):              # `gives = 2` would be another statement
            raise Wrong(at, f"`{self.word(True)}` begins a statement of its own, so a variable that changes needs another name")
        name, case = self.meant() if self.ahead(1, "op", ".") else self.called_now(), None
        if self.take("."):
            case = self.word(part=True)
        if case or self.at("("):                            # let Kind.Case(a, b) = e else { … }
            kind, case = (kind, case) if case else (None, plain)
            names = self.many(")", self.part_called) if self.take("(") else []
            self.need("=")
            return "open", at, kind, case, names, self.expr(), self.need("else") and self.block()
        if word == "var" and self.at(","):                  # `var a, b: T`, and all of them are zeros, or what stands behind the `=`
            names = [(at, name)]
            while self.take(","):
                names.append((self.here(), self.called_now()))
            t = None if self.at("=") else self.need(":", "=") and self.type()
            e = self.expr() if self.take("=") else None
            for x in nodes(e or ()):
                if x[0] not in ("num", "real", "bool", "name", "un", "bin", "dot", "size") and not (x[0] == "call" and x[2][0] == "name" and re.fullmatch(r"[uif]\d+(x\d+)?|offset_of", x[2][2])):
                    raise Wrong(x[1], "each of these names gets what stands behind the `=`, so that is worked out once for each. A number or a constant can stand there. For anything else, `var a = …` and then `var b = a`")
                if x[0] == "name" and x[2] in [n for _, n in names]:
                    raise Wrong(x[1], f"{x[2]} is one of these new names, so behind the `=` it could mean the old one or the new one. Give it another name")
            if self.at(","):
                raise Wrong(at, "all of these names get the same value. For values of their own each needs a line of its own")
            if e and self.at("else"):
                raise Wrong(at, "an `else:` is for one name, so each of these needs a line of its own")
            return "several", [(word, x, n, t, e, None) for x, n in names]
        t = self.type() if self.take(":") else None
        e = self.expr() if self.take("=") else None
        e and self.held_by(at, name)
        other = self.block() if e and self.take("else") else None
        if other and len(other) == 1 and other[0][0] == "do" and name != "_":      # `let x = e else: 0`
            other = [("instead", *other[0][1:])]
        return word, at, name, t, e, other

    def arm(self):
        cases = [self.pattern()]
        while self.take(","):
            cases.append(self.pattern())
        return cases, self.block()

    def pattern(self):
        """A case and names for its parts, a number, or a piece of the numbers."""
        at = self.here()
        if self.t[self.i][0] == "id":
            word, inside = self.t[self.i][4], self.meant()  # a case, or a number that has a name
            if self.at("..<", "..+"):
                return "span", at, self.need("..<", "..+"), ("name", at, inside), self.unary()
            return "case", at, word, self.many(")", self.part_called) if self.take("(") else [], inside
        n = self.unary()
        how = self.take("..<", "..+")
        return ("span", at, how, n, self.unary()) if how else ("value", at, n)

    def expr(self):
        at, e = self.here(), self.level(0)
        if not self.take("if"):
            return e
        cond = self.level(0)                                # yes if cond else no
        self.need("else")
        return "pick", at, cond, e, self.expr()

    def level(self, n):
        """What stands between operators that bind less than those of level `n`. Each level is a loop here and no call of its own, because most of what a program says has no operator."""
        start, bare, ks = self.i, None, ()                  # `bare`: which operators `left` has that stand in no parentheses, and where the first and the last of them are
        if n <= NOT and self.at("not"):
            at, _ = self.here(), self.take("not")
            left, m = ("un", at, "!", self.level(NOT)), NOT
        else:
            left, m = self.unary(), len(LEVELS)
        while m > n and self.at(*INFIX):
            m -= 1
            while self.at(*LEVELS[m]):
                k, at, op = self.i, self.here(), self.need(*LEVELS[m])
                right = self.level(m + 1)
                if m == SHIFT:
                    self.one_way(at, start, bare, k)
                left, bare = ("bin", at, SIGNS.get(op, op), left, right), (m, bare[1] if bare and bare[0] == m else k, k)
                if m == COMPARE:
                    ks = *ks, k
            if m == COMPARE and ks[1:]:
                self.compared(at, start, ks)
        self.bare = bare
        return left

    def compared(self, at, start, ks):
        """`a < b < c`: nobody can say which two of them are compared first, and then a `bool` stands beside a number."""
        ops, ends = [self.t[k][4] for k in ks], [start, *(k + 1 for k in ks), self.i + 1]
        parts = [spaced(self.t[a:b - 1]) for a, b in zip(ends, ends[1:])]
        alike = [i for i, op in enumerate(ops) if op in ("==", "!=")]
        if alike and len(alike) < len(ops):                 # `ok == a < b` compares an answer
            sides, i = [], 0
            for j in [*alike, len(ops)]:
                inner = " ".join(x for k in range(i, j) for x in (parts[k], ops[k])) + " " * (j > i) + parts[j]
                sides, i = [*sides, f"({inner})" if j > i else inner], j + 1
            how = f"This is `{' '.join(x for i, side in enumerate(sides) for x in (side, *([ops[alike[i]]] if i < len(alike) else [])))}`, if it compares an answer"
        elif any("(" in x for x in parts[1:-1]):            # it would be called twice
            how = f"Give what is in the middle a name first, `let x = {parts[1]}`, and then `{parts[0]} {ops[0]} x and x {ops[1]} {parts[2]}`"
        else:
            how = "Write `" + " and ".join(f"{a} {op} {b}" for a, op, b in zip(parts, ops, parts[1:])) + "`"
            how += f", or `({parts[0]} {ops[0]} {parts[1]}) {ops[1]} {parts[2]}` if this compares an answer" if alike and len(ops) == 2 else ""
        self.errors.append(TwoWays(at, "two comparisons in one can be read in more than one way. " + how))

    def one_way(self, at, start, left, k):
        """A shift at `k` stands beside a sum that is not in parentheses. Is there only one way to read that? LLP 0068.028.001."""
        say, right, end = lambda a, b: spaced(self.t[a:b]), self.bare, self.i
        left, right = left and left[0] == SUM and left[2], right and right[0] == SUM and right[1]
        if not left and not right:
            return
        a, op, b = say(start, k), say(k, k + 1), say(k + 1, end)
        a, b = f"({a})" if left else a, f"({b})" if right else b
        other = f"{say(start, left + 1)} ({say(left + 1, k)} {op} {b})" if left else f"({a} {op} {say(k + 1, right)}) {spaced(self.t[right:end], True)}"
        alone = not self.at(*LEVELS[SHIFT])                 # with one more shift behind it, the other way needs more than these parentheses
        self.errors.append(TwoWays(at, f"a sum beside a shift can be read in two ways. This is `{a} {op} {b}`. Write that" + f", or `{other}`" * alone))

    def unary(self):
        at = self.here()
        op = self.take("-", "~", "try")
        if op:
            return ("try", at, self.unary()) if op == "try" else ("un", at, op, self.unary())
        return self.postfix(self.primary())

    def named(self):
        """name: value, and `name:` alone if that is what the value is called."""
        name, at, mine = self.t[self.i][4], self.here(), self.word()
        self.need(":")
        return [name, ("name", at, mine) if self.at(",", ")") else self.expr()]     # no tuple, as that would look like a kind of expression

    def arg(self):
        """edit name: value, where only the value has to be there."""
        at, lent = self.here(), self.lent()
        name, e = self.named() if self.ahead(0, "id") and self.ahead(1, "op", ":") else (None, self.expr())
        e = (lent, at, e) if lent != "read" else e
        self.held_by(e[1], e)
        return ("label", at, name, e) if name else e

    def primary(self):
        if self.takes:
            self.taken()
        kind, inside, at, _, word = self.t[self.i]
        inside = word if self.gives and word == "result" else inside
        self.i += 1
        if kind == "num":
            if word[0] == "'":                              # letters are the digits of a number, the first one highest
                b = letters(word, at)
                if not word.isascii() or "\\u{" in word:
                    one = b.decode("utf8", "replace")
                    raise Wrong(at, SINGLE + (f". Its number is 0x{ord(one):x}" if len(one) == 1 else ""))
                if len(b) > 8:
                    raise Wrong(at, "a word has room for eight letters")
                return "num", at, int.from_bytes(b, "big")
            word = word.replace("_", "")
            if word[:2] not in ("0x", "0b") and re.search(r"[.eE]", word):
                return "real", at, word
            try:
                return "num", at, int(word, 0)
            except ValueError:
                raise Wrong(at, f"{word} is no number")
        if kind == "str":
            return "str", at, letters(word, at)
        if word == "(" and kind == "op":
            e = self.bracketed(self.expr)
            self.need(")")
            return e
        if word == "[" and kind == "op":
            return "list", at, self.many("]", self.expr)
        if kind != "id" or word in NO_VALUE[:-2]:
            self.i -= 1
            self.fail("a value")
        if word in ("true", "false"):
            return "bool", at, word == "true"
        if word == "size" and self.take("("):
            t = self.type()
            self.need(")")
            return "size", at, t
        if self.at("(") and self.ahead(1, "id") and self.ahead(2, "op", ":"):
            self.need("(")
            args = self.many(")", self.arg)
            if all(a[0] == "label" and a[3][0] not in ("edit", "shared") for a in args):
                return "make", at, inside, [[a[2], a[3]] for a in args]    # a record, or a function: see `unnamed` in generic.py
            return "call", at, ("name", at, inside), args
        if self.at("[") and BIG.search(self.t[self.i - 1][4]):         # Map[u32, u8[+]](), or an element of a table
            start, some = self.i, self.types()
            if some and self.at("(") and (self.ahead(1, "op", ")") or self.ahead(1, "id") and self.ahead(2, "op", ":")):
                self.need("(")
                return "make", at, ("of", inside, some), self.many(")", self.named)
            self.i = start
        return "name", at, inside

    def postfix(self, e):
        while True:
            at = self.here()
            if self.take("("):
                e = "call", at, e, self.many(")", self.arg)
            elif self.take("["):
                i = self.bracketed(self.expr)
                how = self.take("..<", "..+")               # from ..< to, or from ..+ how many
                e = ("cut", at, e, i, self.bracketed(self.expr), how == "..+") if how else ("at", at, e, i)
                self.need("]")
            elif self.take("."):
                e = "dot", at, e, self.word(part=True)
            elif not self.plain and self.take("as"):        # the same bytes, seen as something else
                e = "as", at, e, self.type()
            else:
                return e
