"""`use shapes` finds `shapes.ts` if there is no `shapes.lsrr`: its interfaces and types are records, sums and types here, and TypeScript stays the
one place that says what they are. LLP 0068.012 has the table of what is what.

Only what stands at the outside of the file counts, and what has no counterpart is no error until a program asks for it. `number` is an f64. For
another word the file says `type u32 = number`, and writes `u32`: for TypeScript that is a number, and here it is a u32."""
import re

from syntax import Wrong

TOKEN = re.compile(r"\s+|//[^\n]*|/\*.*?\*/|(?P<word>[A-Za-z_$][\w$]*)|(?P<text>'(?:[^'\\\n]|\\.)*'|\"(?:[^\"\\\n]|\\.)*\"|`(?:[^`\\]|\\.)*`)|(?P<num>\d[\w.]*)|(?P<op>=>|\?\.|.)", re.S)
BEFORE = ("return", "typeof", "case", "else", "do", "in", "of", "instanceof", "new", "delete", "void", "throw", "await", "yield")       # words behind which nothing is divided
REGEX = re.compile(r"/(?P<text>(?:[^/\\\[\n]|\\.|\[(?:[^\]\\\n]|\\.)*\])+)/\w*")
WORDS = ("u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64", "f32", "f64")
PLAIN = {"number": "f64", "boolean": "bool", "string": "text", **{w: w for w in WORDS}}
ARRAYS = {"Uint8Array": "u8", "Uint16Array": "u16", "Uint32Array": "u32", "BigUint64Array": "u64", "Int8Array": "i8", "Int16Array": "i16", "Int32Array": "i32", "BigInt64Array": "i64", "Float32Array": "f32", "Float64Array": "f64"}
OPEN, CLOSE = "([{", ")]}"


class No(Exception):
    """There is no such thing in Laser S."""


def after_template(text, at):
    """Where a template ends that begins here. There may be others in its `${…}`."""
    open_, at = ["`"], at + 1
    while at < len(text) and open_:
        x = text[at]
        if open_[-1] == "`" and text[at:at + 2] == "${":
            open_.append("{")
            at += 1
        elif x == "\\":
            at += 1
        elif x == "`":
            open_.pop() if open_[-1] == "`" else open_.append("`")
        elif open_[-1] == "{" and x in "{}":
            open_.append("{") if x == "{" else open_.pop()
        elif open_[-1] == "{" and text[at:at + 2] in ("//", "/*"):
            at = TOKEN.match(text, at).end() - 1
        elif open_[-1] == "{" and x in "'\"":
            at = (m.end() if (m := TOKEN.match(text, at)) and m.lastgroup == "text" else at + 1) - 1
        at += 1
    return min(at, len(text))


class Types:
    """What a `Parser` is for a file of Laser S: `file` gives the declarations."""

    def __init__(self, text, number, *_):
        self.t, self.i, self.base, self.errors, line = [], 0, number << 16, [], 1
        at = 0
        while at < len(text):
            was, m = self.t[-1] if self.t else ("op", "", 0), TOKEN.match(text, at)
            if text[at] == "/" and m[0] == "/" and (was[0] == "op" and was[1] not in (")", "]", "}") or was[1] in BEFORE) and (r := REGEX.match(text, at)):
                m = r                                       # nothing divides here, so it is a regular expression, and its brackets are none
            end = after_template(text, at) if text[at] == "`" else m.end()
            if text[at] == "`":
                self.t.append(("text", text[at:end], line))
            elif m.lastgroup:
                self.t.append((m.lastgroup, m[0], line))
            line, at = line + text.count("\n", at, end), end
        self.t.append(("end", "", line))
        self.unsaid = {}                                    # names that have no counterpart, and why
        self.words = {}                                     # `type u32 = number`

    def at(self, *what):
        return self.t[self.i][1] in what and self.t[self.i][0] != "text"

    def take(self, *what):
        if self.at(*what):
            self.i += 1
            return self.t[self.i - 1][1]

    def need(self, what):
        if not self.take(what):
            raise No(f"`{what}` was expected and `{self.t[self.i][1]}` is there")

    def name(self):
        kind, word, _ = self.t[self.i]
        if kind != "word" or "$" in word:
            raise No(f"`{word}` is no name here")
        self.i += 1
        return word

    def file(self):
        out, fields = [], {}
        while self.t[self.i][0] != "end":
            begin = self.i
            if self.take("import") and self.take("type"):   # from a file beside this one, whose types belong to it then
                while self.t[self.i][0] in ("word", "op") and not self.at(";", "import", "export"):
                    self.i += 1
                other = re.fullmatch(r"['\"]\./(\w+)(\.\w+)*['\"]", self.t[self.i][1])
                if other:
                    out.append(("use", self.base | self.t[self.i][2], other[1], "", {}))
                self.on(begin)
                continue
            self.i = begin
            while self.take("export", "declare"):
                pass
            what, line = self.take("interface", "type"), self.t[self.i][2]
            name = self.t[self.i][1] if what and self.t[self.i][0] == "word" else None
            if name:
                was = list(self.t)
                try:
                    d = getattr(self, what)(self.name(), self.base + line, fields)
                    kind, x, there = self.t[self.i]
                    if what == "type" and kind != "end" and (x in ("&", "|") or x != ";" and there == self.t[self.i - 1][2]):
                        raise No(f"what goes on with `{x}` has no counterpart here,")
                    if d:
                        out.append(d)
                except No as e:
                    self.unsaid[name], self.t = f"{e} at line {self.t[self.i][2]}", was
                    self.i = begin + 1
            else:
                self.i = begin
            self.on(begin)
        return out

    def on(self, begin):
        """To the end of what begins there: a `;` or a new line outside of all brackets, where something else can begin."""
        begin, deep = max(self.i, begin + (self.i == begin)), 0
        for k in range(begin, len(self.t)):
            kind, x, line = self.t[k]
            if kind == "end" or not deep and (k > 0 and (line > self.t[k - 1][2] or self.t[k - 1][:2] == ("op", ";")) and x in ("export", "declare", "interface", "type", "import", "const", "let", "function", "class")):
                self.i = k
                return
            if kind == "op":
                deep = max(0, deep + (x in OPEN) - (x in CLOSE))
        self.i = len(self.t) - 1

    def interface(self, name, at, fields):
        if self.at("<"):
            raise No("a type that is made for another one has no counterpart here,")
        rows = []
        if self.take("extends"):
            while True:
                of = self.name()
                if of not in fields:
                    raise No(f"{of} is not above, so nobody knows its fields,")
                rows += fields[of]
                if not self.take(","):
                    break
        own = self.object(at)                               # it may say a field again that it has already
        fields[name] = [x for x in rows if x[0] not in {n for n, _, _ in own}] + own
        return "struct", at, name, fields[name], []

    def type(self, name, at, fields):
        if self.at("<"):
            raise No("a type that is made for another one has no counterpart here,")
        self.need("=")
        if self.at("{"):                                    # one object is a record, and more of them are the cases of a sum
            begin, deep = self.i, 0
            while True:
                deep += self.at(*OPEN) - self.at(*CLOSE)
                self.i += 1
                if not deep or self.t[self.i][0] == "end":
                    break
            if not self.at("|"):
                self.i = begin
                return self.interface(name, at, fields)
            self.i = begin
        self.take("|")
        if name in WORDS and self.at("number", "bigint"):
            if (self.t[self.i][1] == "bigint") != (name in ("u64", "i64")):
                raise No(f"JavaScript has a {name} as a {'bigint' if name in ('u64', 'i64') else 'number'}, and it is something else")
            self.i += 1
            return None
        if self.t[self.i][0] == "text" or self.at("{"):
            return "enum", at, name, self.cases(at)
        return "type", at, name, self.kind(at)

    def object(self, at):
        self.need("{")
        rows = []
        while not self.take("}"):
            self.take("readonly")
            line = self.t[self.i][2]
            if self.at("["):
                raise No("an object with any names in it has no counterpart here,")
            n = self.name()
            if self.at("?"):
                raise No(f"{n} may be missing, and a field of a record never is,")
            if self.at("("):
                raise No(f"{n} is a function, and a record has none,")
            self.need(":")
            rows.append((n, self.base + line, self.kind(at)))
            self.take(";", ",")
        return rows

    def cases(self, at):
        """'Missing' | 'Full', or { is: 'Int'; n: bigint } | { is: 'Nothing' }."""
        out = []
        while True:
            if self.t[self.i][0] == "text":
                out.append((self.case(), None, None))
            else:
                self.need("{")
                self.take("readonly")
                if not self.take("is"):
                    raise No("which case it is has to be said by the first field, and its name has to be `is`,")
                self.need(":")
                name, parts = self.case(), []
                self.take(";", ",")
                self.t.insert(self.i, ("op", "{", self.t[self.i][2]))
                parts = [(n, t) for n, _, t in self.object(at)]
                out.append((name, parts, None))
            if not self.take("|"):
                if len({parts is None for _, parts, _ in out}) > 1:
                    raise No("some cases are words and others are objects. Here all of them are objects then, `{ is: 'Nothing' }`,")
                return [(k, parts or [], x) for k, parts, x in out]

    def case(self):
        kind, text, _ = self.t[self.i]
        if kind != "text" or not re.fullmatch(r"[A-Za-z_]\w*", text[1:-1]):
            raise No(f"{text} is no name for a case")
        self.i += 1
        return text[1:-1]

    def kind(self, at):
        self.take("readonly")
        if self.t[self.i][0] in ("text", "num"):
            raise No(f"{self.t[self.i][1]} is no type for a field. Give the cases a name of their own, as in `type Side = 'Left' | 'Right'`,")
        if self.take("["):                                  # [T, T, T] is three of them
            all_ = [self.kind(at)]
            while self.take(","):
                if self.at("]"):
                    break
                all_.append(self.kind(at))
            self.need("]")
            if any(x != all_[0] for x in all_):
                raise No("a list with elements of several types has no counterpart here,")
            t = "array", all_[0], ("num", at, len(all_))
        elif self.take("("):
            t = self.kind(at)
            self.need(")")
        elif self.at("{"):
            raise No("a record inside of another one needs a name of its own,")
        else:
            word = self.name()
            if word == "bigint":
                raise No("a bigint may be a u64 or an i64, so say which one: `type u64 = bigint`,")
            if word in ("Array", "ReadonlyArray") and self.take("<"):
                t = "list", self.kind(at)
                self.need(">")
            elif self.at("<", "."):
                raise No(f"{word} has no counterpart here,")
            else:
                t = ("list", ARRAYS[word]) if word in ARRAYS else PLAIN.get(word, word)
        while self.take("["):
            self.need("]")
            t = "list", t
        if self.at("|", "&"):
            raise No("something that may be one of several types needs a name of its own, and `is` in each case,")
        return t


def beside(path, read):
    """The path and the text of the TypeScript that stands where a file of Laser S was asked for."""
    for end in (".ts", ".d.ts", ".mts", ".d.mts"):
        try:
            other = path.with_name(path.stem + end)
            return other, read(other)
        except OSError:
            pass
    return path, None


def parser(path, usual):
    return Types if path.suffix in (".ts", ".mts") else usual


def why(program, name):
    """What to say of a type that a file of TypeScript has and that nobody can have here."""
    return next((f". {n} has one, but {p[name]}" for n, p in program.unsaid.items() if name in p), "")
