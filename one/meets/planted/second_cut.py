"""WRONG, and kept for that: the version of `cut.py` that was attacked on 31 December 2026. Three mistakes were found in it:

1. It took a call for a definition. So each question kept the record that stands first in it, and in `planted/attack/n_order.lsr` a helper came before the one that it calls.
2. It knew a list of dangerous words, and `union` wasn't on it. `forms.py` has 32 wrong promises that rest on such forms of C, and this version shows 14 of them.
3. It gave up at a place that is lent on, `(*&x)`, and left the whole question as it was.

    python3 -B one/meets/forms.py --cut one/meets/planted/second_cut.py
    python3 -B one/meets/planted.py one/meets/planted/attack/n_order.lsr --cut one/meets/planted/second_cut.py

Both have to complain."""
import re

DEF = [re.compile(x, re.M) for x in (r'\}(?: __attribute__\(\([^;]*?\)\))? (\w+);', r'typedef VER (\w+);', r'typedef [\w ]+? \**(\w+);', r'#define (\w+)',
                                     r'^(?:static |inline |const |APART |QUICK |_Noreturn )*(?:struct )?\w+ \**(\w+)\((?=[^;]*\)\s*\{)', r'\b(\w+)\([^(){};]*\);',
                                     r'\bstatic (?:const )?\w+ (\w+)(?:\[[^\]]*\])*(?: =|;)', r'\bstatic [\w ]*?\**(\w+)\(')]
WITH = r'(?: __attribute__\(\([^;=]*?\)\))?'
FIELD = re.compile(r'(?:\.|->)([A-Za-z_]\w*_)\b')
MADE = re.compile(r'[{,] ?\.(\w+_) = ')
HAS = re.compile(rf'\b(\w+) (\w+_){WITH};|\}} (\w+_);')         # a field with its type, and a case of a sum
RECORD = re.compile(rf'^typedef struct \{{ ([^{{}}]*) \}}({WITH}) (T_\w+);$')
PART = re.compile(r'^((?:const )?\w+) (\w+)( __attribute__\(\(.*\)\))?$')
MAKES = re.compile(r'^(?:\w+ (?:nondet|__CPROVER_uninterpreted)\w*\([^)]*\); )?static \w+ (?:any|see|get)_(?!C_)\w+\(')
ANY = re.compile(r'^\s*\(?\*?\w+\)?((?:\.\w+)+) = any_\w+\(\);$')
HANGS = re.compile(r'\s*(?:\} ?)?(?:if|for|while|else|do)\b.*[^;{}]\s*$')
TYPE = re.compile(r'\b\w*T_\w+')
CAST = re.compile(r'\((?:const )?(\w+) ?\*\) ?&?(?:\(\*(\w+)\)|(\w+))((?:\.\w+(?:\[[^\]]*\])?)*)')
GIVEN = re.compile(r'\b__CPROVER_uninterpreted_\w+\(([^()]*)\);')
UNNAMED = re.compile(rf'\b(?![CGS]_)(\w*T_\w+) \w+{WITH} = \{{ ?(?!0? ?\}}|\.|\{{+\.)')               # a value that is made without the names of its fields
RAW = re.compile(r'\bsizeof\b|\bmem(?:cpy|cmp|set|move)\b|\b__(?!CPROVER_(?:assume|assert|uninterpreted_\w+)\b|attribute__\b|builtin_(?:(?:add|sub|mul)_overflow|shufflevector|'
                 r'convertvector|(?:reduce|elementwise)_\w+|popcount\w*|c[lt]z\w*)\b)\w+\s*\(')


class Unknown(Exception):
    """Something is written in a way that this program doesn't know."""


def blocks(defs):
    """The definitions, one by one, each with all that lies between its `#if` and `#endif`."""
    out, now, depth, braces = [], [], 0, 0
    for l in defs.split('\n'):
        now.append(l)
        depth += l.startswith('#if') - l.startswith('#endif')
        if not l.startswith('#'):
            x = re.sub(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'', '', l)
            braces += x.count('{') - x.count('}')
        if depth == 0 and braces <= 0 and not l.endswith('\\'):
            out.append('\n'.join(now))
            now, braces = [], 0
    return [b for b in [*out, '\n'.join(now)] if b.strip()]


def left_of(b, used):
    """This C without the statements that mention a field that nobody reads, and without the blocks that are empty then."""
    out, start, i, deep = [], 0, 0, 0
    keep = lambda x: out.append(x) if used.issuperset(FIELD.findall(x)) else None
    while i < len(b):
        deep += (b[i] in '([') - (b[i] in ')]')
        if not deep and b[i] == ';':
            keep(b[start:i + 1])
            start = i + 1
        elif not deep and b[i] == '{':
            end, open_ = i, 0
            while True:
                open_ += (b[end] == '{') - (b[end] == '}')
                if not open_:
                    break
                end += 1
            if not re.match(r'\s*[;,).]', b[end + 1:]):      # a block, and no value in braces
                head, inner = b[start:i], left_of(b[i + 1:end], used)
                if re.match(r'\s*else\b', b[end + 1:]) or inner.strip() and not used.issuperset(FIELD.findall(head)):
                    raise Unknown(b[start:end + 40])
                if inner.strip() or not re.match(r'\s*(?:for|if)\b', head):
                    out.append(head + '{' + inner + '}')
                start = end + 1
            i = end
        i += 1
    keep(b[start:])
    return ''.join(out)


class Question:
    def __init__(self, t):
        i = t.index('#undef stops')
        self.text, self.lines, self.parts, self.top, self.by = t, t[i:].split('\n'), [], [], {}
        for b in blocks(t[:i]):
            names = [n for r in DEF for n in r.findall(b)]
            if b.startswith('//') or not names:
                self.top.append(b)
                continue
            for n in names:
                self.by.setdefault(n, len(self.parts))
            self.parts.append(b)
        # What each type has in it, whatever kind of type it is
        self.kind = {k for k, b in enumerate(self.parts) if re.match(r'(?:#ifdef POINTS_\w+\n)?typedef\b', b)}
        self.types = {n: self.parts[k] for n, k in self.by.items() if k in self.kind}
        self.has, self.typed = {}, {}
        for n, b in self.types.items():
            self.has[n] = {x for m in HAS.finditer(b) for x in (m[2], m[3]) if x}, set(re.findall(r'\w+', b)) & self.types.keys() - {n}
            for m in HAS.finditer(b):
                self.typed.setdefault(m[2], set()).add(m[1])
        self.used, self.whole = set(), set()

    def take(self, n):
        """All that is in this type is read."""
        todo = [n]
        while todo:
            n = todo.pop()
            if n in self.types and n not in self.whole:
                self.whole.add(n)
                self.used |= self.has[n][0]
                todo += self.has[n][1]

    def of(self, root, way):
        """The types that this place may have. The same name may stand for something else in another function."""
        have = {m for m in re.findall(rf'\b(\w+) \**{root}\b', self.text) if m not in ('return', 'goto', 'const', 'else')}
        for f, at in re.findall(r'\.(\w+)(\[)?', way):
            if f == 'a' and at:
                have = {m[1] for x in have if (m := re.match(r'A\d+_(\w+)$', x))}
            elif f in self.typed:
                have = self.typed[f]
            elif f != 'u' and not any(f in fields for fields, _ in self.has.values()):      # and what is left is the name of a case
                raise Unknown(root + way)
        if not have:
            raise Unknown(root + way)
        return have

    def read(self, x):
        """What this C reads."""
        self.used.update(FIELD.findall(x), MADE.findall(x))
        if (m := RAW.search(x)) and TYPE.search(x) or len(CAST.findall(x)) != len(re.findall(r'\((?:const )?\w+ ?\*+\)', x)):
            raise Unknown(m[0] if m else 'a cast')
        for n in UNNAMED.findall(x) + [w for given in GIVEN.findall(x) for w in TYPE.findall(given)]:
            self.take(n)
        for m in TYPE.finditer(x):
            w, before, after = m[0], x[max(0, m.start() - 8):m.start()], x[m.end():m.end() + 20]
            if w in self.types:
                if w.startswith('C_') or re.match(r' \**\w', after) or re.match(r'\)\{ ?(?:\.|0? ?\})', after) or w[:2] in ('S_', 'G_') and after.startswith('){'):
                    continue                                # a list, a name for one, one made with its fields named, or one of zeros
                if before.endswith('WHY(') or re.match(r' ?\*\)', after) or not self.has[w][0] and not self.has[w][1]:
                    continue                                # only its reason, a cast, which comes below, or a plain name
                self.take(w)
            elif w not in self.by:                          # if it is, its own text says what it reads
                for n in self.types.keys() & {w[k + 1:] for k in range(len(w)) if w[k] == '_'}:
                    self.take(n)
        for to, a, b, way in CAST.findall(x):
            have = self.of(a or b, way)
            if have != {to}:
                for n in {to} | have:
                    self.take(n)

    def small(self, k):
        """This part without the fields that nobody reads."""
        b = self.parts[k]
        if m := RECORD.match(b):
            fields = [PART.match(f.strip()) for f in m[1].split(';') if f.strip()]
            if None in fields:
                raise Unknown(b)
            return f"typedef struct {{ {' '.join(f'{f[1]} {f[2]}{f[3] or str()};' for f in fields if f[2] in self.used) or 'u8 nothing;'} }}{m[2]} {m[3]};"
        return left_of(b, self.used) if MAKES.match(b) and not self.used.issuperset(FIELD.findall(b)) else b

    def body(self):
        """The function without the lines that only say that a field may be anything now, if nobody reads it."""
        out = []
        for l in self.lines:
            way = [f for f in m[1].split('.') if f.endswith('_')] if (m := ANY.match(l)) else []
            if not way or way[-1] in self.used:
                out.append(l)
            elif HANGS.match(out[-1]):
                raise Unknown(out[-1] + l)
        return '\n'.join(out)

    def cut(self):
        self.read('\n'.join(l for l in self.lines if not ANY.match(l)))
        done = set()
        while True:                                         # until nothing more is read
            before, todo, seen = (len(self.used), len(self.whole)), ['\n'.join([self.body(), *self.top])], set()
            self.read(todo[0])
            while todo:
                for k in {self.by[w] for w in re.findall(r'\w+', todo.pop()) if w in self.by} - seen:
                    seen.add(k)
                    if k not in self.kind and k not in done and not MAKES.match(self.parts[k]):
                        done.add(k)
                        self.read(self.parts[k])
                    todo.append(self.small(k))
            if before == (len(self.used), len(self.whole)):
                break
        order, small, body = [], {}, self.body()

        def lead(x):
            for w in re.findall(r'\w+', x):
                k = self.by.get(w)
                if k is not None and k not in small:
                    small[k] = self.small(k)
                    lead(small[k])
                    order.append(k)
        lead(body)
        lead('\n'.join(self.top))
        first = lambda k: k in self.kind or self.parts[k].startswith(('#define', '#ifdef FOLDING'))
        types, rest = '\n'.join(small[k] for k in order if first(k)), '\n'.join(small[k] for k in order if not first(k))
        if not {f for m in HAS.finditer(types) for f in (m[2], m[3]) if f}.issuperset(FIELD.findall(rest + body)):
            raise Unknown('a field that is gone is still there')
        return '\n'.join([*self.top, types, rest, body])


def cut(t):
    try:
        return Question(t).cut()
    except Unknown:
        return t
