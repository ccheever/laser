"""Holds a library against Python's own `json`: check.py LIB [SEED COUNT]. Random documents, right and wrong ones, then random questions and changes."""
import ctypes as c, json, random, re, sys
NONE = 0xffffffff
KINDS = {type(None): 0, float: 3, str: 4, list: 5, dict: 6}


class Raw(float):
    """A number with the text that it had."""
    def __new__(cls, text):
        x = float.__new__(cls, 0)
        x.text = text
        return x


class Members(dict):
    """An object, and all of its members as they stood there, also those whose name comes once more. A mistake in one of these is a mistake in the text."""
    def __init__(self, all_):
        super().__init__(all_)
        self.all_ = all_


def refuse(*_):
    raise ValueError("no")


def read(text):
    """What is right: Python's reader, and the few rules that it doesn't have."""
    s = text.decode("utf-8")
    if s[:1] == "\ufeff":
        refuse()
    v = json.loads(s, parse_float=Raw, parse_int=Raw, parse_constant=refuse, object_pairs_hook=Members)
    if s.strip(" \t\r\n") != s.strip():
        refuse()
    def look(v, deep):
        if isinstance(v, (list, dict)):
            if deep == 512:
                refuse()
            for x in (v if isinstance(v, list) else [y for pair in v.all_ for y in pair]):
                look(x, deep + 1)
        elif isinstance(v, str):
            v.encode("utf-8")
    look(v, 0)
    return v


def write(v):
    if isinstance(v, Raw):
        return v.text
    if isinstance(v, list):
        return "[" + ",".join(map(write, v)) + "]"
    if isinstance(v, dict):
        return "{" + ",".join(write(k) + ":" + write(x) for k, x in v.items()) + "}"
    return json.dumps(v, ensure_ascii=False)


class Lib:
    def __init__(self, path):
        self.lib = c.CDLL(path)
        self.d, self.o = c.create_string_buffer(256), c.create_string_buffer(256)
        for n in "parse root kind len item find set remove write copy".split():
            f = getattr(self.lib, "json_" + n)
            f.restype = c.c_uint32
            setattr(self, n, f)

    def parse_(self, text):
        return self.parse(self.d, bytes(text), len(text))

    def text(self, v):
        n = self.write(self.d, v, self.o)
        room = c.create_string_buffer(n + 1)
        got = self.copy(self.o, room, n)
        return room.raw[:got]

    def end(self):
        self.lib.json_end(self.d), self.lib.json_end_out(self.o)
        assert self.d.raw == bytes(256) and self.o.raw == bytes(256), "json_end leaves something behind"


WORDS = ["", "a", "b", "id", "name", "x" * 40, "ü", "名", "a\"b", "\\", "\n", "\x01", "\U0001f600", "k1", "k2", "k3"]


def word(r):
    return r.choice(WORDS) if r.random() < 0.7 else "".join(chr(r.choice([r.randrange(32, 127), r.randrange(0x80, 0x800), r.randrange(0x1f300, 0x1f600), r.randrange(32)])) for _ in range(r.randrange(20)))


def quoted(r, s):
    out = '"'
    for x in s:
        n = ord(x)
        if n < 32 or x in '"\\' or r.random() < 0.1:
            short = {'"': '\\"', "\\": "\\\\", "\n": "\\n", "\t": "\\t", "\r": "\\r", "\b": "\\b", "\f": "\\f"}.get(x)
            out += short if short and r.random() < 0.7 else "".join(f"\\u{int.from_bytes(x.encode('utf-16-be')[i:i + 2], 'big'):04{r.choice('xX')}}" for i in range(0, len(x.encode("utf-16-be")), 2))
        else:
            out += "\\/" if x == "/" and r.random() < 0.5 else x
    return out + '"'


def make(r, deep=0):
    gap = lambda: r.choice(["", "", "", "", " ", "\n", "\t ", "\r\n"])
    kind = r.choice(["word", "number", "list", "dict", "dict", "plain"] if deep < 5 else ["word", "number", "plain"])
    if kind == "word":
        return quoted(r, word(r))
    if kind == "number":
        return r.choice(["0", "-0", "1", "-12", "3.5", "1e9", "1E-7", "0.001e+20", str(r.getrandbits(r.randrange(1, 200))), repr(r.uniform(-1e9, 1e9))])
    if kind == "plain":
        return r.choice(["null", "true", "false"])
    many = r.choice([0, 1, 2, 3, 5, r.randrange(40)])
    if kind == "list":
        return "[" + gap() + ("," + gap()).join(make(r, deep + 1) + gap() for _ in range(many)) + "]"
    return "{" + gap() + ("," + gap()).join(quoted(r, word(r)) + gap() + ":" + gap() + make(r, deep + 1) + gap() for _ in range(many)) + "}"


def spoiled(r, b):
    b = bytearray(b)
    for _ in range(r.choice([1, 1, 2])):
        i = r.randrange(len(b) + 1)
        how = r.randrange(5)
        if how == 0:
            del b[i:i + r.choice([1, 1, 3, 1000])]
        elif how == 1:
            b[i:i] = r.choice([b",", b"]", b"}", b"\"", b"\\", b"0", b"-", b".", b"e", b"\\u", b"\\ud83d", b"\\udc00", b"\xff", b"\xc0\x80", b"\xed\xa0\x80", b"\xf4\x90\x80\x80", b"\x00", b"\x0b", b"\xc2\xa0", b"NaN", b"true"])
        elif how == 2 and b:
            b[i % len(b)] = r.randrange(256)
        elif how == 3:
            b = b[:i]
        else:
            b += r.choice([b" ", b"x", b"1", b"\x00", b"\n"])
    return bytes(b)


def same(lib, n, v):
    """The whole tree, value by value."""
    kind = 2 if v is True else 1 if v is False else KINDS[float if isinstance(v, Raw) else dict if isinstance(v, dict) else type(v)]
    assert lib.kind(lib.d, n) == kind, ("kind", v)
    if kind >= 4:
        assert lib.len(lib.d, n) == len(v.encode() if kind == 4 else v), ("len", v)
    if kind == 5:
        for i, x in enumerate(v):
            same(lib, lib.item(lib.d, n, i), x)
    if kind == 6:
        for i, (k, x) in enumerate(v.items()):
            at = lib.find(lib.d, n, k.encode(), len(k.encode()))
            assert at == lib.item(lib.d, n, i), ("find", k)
            same(lib, at, x)
        for k in ("nothing like it", "a", ""):
            assert (lib.find(lib.d, n, k.encode(), len(k)) == NONE) == (k not in v), ("find", k)
    assert lib.item(lib.d, n, len(v) if kind >= 5 else 0) == NONE


def change(r, lib, v):
    """A few changes somewhere in there, here and in the reference."""
    for _ in range(r.randrange(1, 9)):
        at, here = lib.root(lib.d), v
        while isinstance(here, (list, dict)) and here and r.random() < 0.6:
            i = r.randrange(len(here))
            at, here = lib.item(lib.d, at, i), here[i] if isinstance(here, list) else list(here.values())[i]
        k = r.choice(list(here) or ["a"]) if isinstance(here, dict) and r.random() < 0.6 else word(r)
        try:
            b = k.encode()
        except UnicodeEncodeError:
            continue
        if r.random() < 0.35:
            got = lib.remove(lib.d, at, b, len(b))
            assert (got == 0) == (isinstance(here, dict) and k in here), ("remove", k)
            if got == 0:
                del here[k]
            continue
        text = make(r, 4).encode()
        text = spoiled(r, text) if r.random() < 0.2 else text
        try:
            new = read(text)
        except (ValueError, RecursionError):
            new = refuse
        got = lib.set(lib.d, at, b, len(b), text, len(text))
        assert (got == 0) == (new is not refuse and isinstance(here, dict)), ("set", k, text)
        if got == 0:
            here[k] = new


def main():
    sys.setrecursionlimit(5000)
    lib, seed, count = Lib(sys.argv[1]), *(map(int, sys.argv[2:4]) if len(sys.argv) > 3 else (1, 3000))
    fine = 0
    odd = [b"", b" ", b"[" * 512 + b"]" * 512, b"[" * 513 + b"]" * 513, b"[" * 100000, b'{"a":' * 512 + b"1" + b"}" * 512, b"\xef\xbb\xbf1", b"01", b"1.", b"-", b"[1,]", b'{"a":1,}', b"[,1]", b'"\\u12"', b"tru", b"1 2", b'"\t"']
    big = {f"name {i}": i for i in range(10000)}
    odd.append(json.dumps(big).encode())
    for k in range(count):
        r = random.Random(seed * 1000003 + k)
        text = odd[k] if k < len(odd) else make(r).encode("utf-8", "surrogatepass")
        text = spoiled(r, text) if k >= len(odd) and r.random() < 0.4 else text
        try:
            want = read(text)
        except (ValueError, RecursionError):
            want = refuse
        got = lib.parse_(text)
        assert (got == 0) == (want is not refuse), (got, text[:300], "seed", seed, "number", k)
        if want is refuse:
            continue
        fine += 1
        try:
            same(lib, lib.root(lib.d), want)
            assert lib.text(lib.root(lib.d)) == write(want).encode(), "write"
            if not isinstance(want, (list, dict)) or r.random() < 0.3:
                continue
            change(r, lib, want)
            assert lib.text(lib.root(lib.d)) == write(want).encode(), "write after changes"
            same(lib, lib.root(lib.d), want)
        except AssertionError as e:
            raise SystemExit(f"{e} for {text[:500]!r}, seed {seed} number {k}")
        for f in (lib.kind, lib.len):                       # numbers that lead nowhere, or no longer
            f(lib.d, r.getrandbits(32)), f(lib.d, NONE)
        lib.item(lib.d, r.randrange(400), r.randrange(9)), lib.find(lib.d, r.randrange(400), b"a", 1), lib.write(lib.d, r.randrange(400), lib.o), lib.write(lib.d, NONE, lib.o)
    lib.end()
    lib.end()
    print(f"{count} documents, {fine} of them JSON: all the same as Python's")


main()
