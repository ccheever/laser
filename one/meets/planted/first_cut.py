"""WRONG, and kept for that: the first version of `cut.py`. Whoever changes `planted.py` or `small.py` runs them on this one as well, and they have to complain:

    python3 -B one/meets/planted.py --cut one/meets/planted/first_cut.py
    python3 -B one/meets/small.py 1 240 8 --cut one/meets/planted/first_cut.py

It cuts what compares as well, and it takes a record as a whole only where it knows that it is used as one: compared, built by position, measured, or read as something else."""
import re

DEF = [re.compile(x, re.M) for x in (r'\}(?: __attribute__\(\([^;]*?\)\))? (\w+);', r'typedef VER (\w+);', r'typedef [\w ]+? \**(\w+);', r'#define (\w+)', r'^(?:static |inline |const |APART |QUICK |_Noreturn )*(?:struct )?\w+ \**(\w+)\((?=[^;]*\)\s*\{)', r'\b(\w+)\([^(){};]*\);', r'\bstatic (?:const )?\w+ (\w+)(?:\[[^\]]*\])*(?: =|;)', r'\bstatic [\w ]*?\**(\w+)\(')]
def blocks(defs):
    out, now, depth, braces = [], [], 0, 0
    for l in defs.split('\n'):
        now.append(l)
        if l.startswith('#if'): depth += 1
        if l.startswith('#endif'): depth -= 1
        if not l.startswith('#'):
            x = re.sub(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'', '', l); braces += x.count('{') - x.count('}')
        if depth == 0 and braces <= 0 and not l.endswith('\\'):
            t = '\n'.join(now)
            if t.strip(): out.append(t)
            now, braces = [], 0
    if '\n'.join(now).strip(): out.append('\n'.join(now))
    return out
def names(t):
    return list(dict.fromkeys(n for r in DEF for n in r.findall(t)))


FIELD = re.compile(r'(?:\.|->)([A-Za-z_]\w*_)\b')
REC = re.compile(r'^typedef struct \{ (.*) \}( __attribute__\(\([^;]*\)\))? (T_\w+);$')
LOST = re.compile(r'^\s*\(?\*?\w+\)?((?:\.\w+)+) = any_\w+\(\);$')
PART = re.compile(r'^((?:const )?\w+) (\w+)( __attribute__\(\(.*\)\))?$')
MERE = re.compile(r'^(?:T_\w+ (?:nondet|__CPROVER_uninterpreted)_T_\w+\([^)]*\); )?static (?:bool (?:same|eq)_T_|T_\w+ (?:any|see|get)_T_)|\beven_C_T_\w+\(C_T_\w+ \*v\) \{', re.M)
# These pass a record or a content on, or make any one: what they do with a field shows only where somebody reads it
HARMLESS = re.compile(r'(any|see|get|nondet)(_\w+)?$|\w+_as(_S|_A\d+)?$|(at|put|set|frame|still|but|fill|of|from|id|even)_(C|S|G|A\d+)$')


def unread(body):
    lines = body.split('\n')
    while True:
        lost = {i: [f for f in m[1].split('.')[1:] if f.endswith('_')] for i, l in enumerate(lines) if (m := LOST.match(l))}
        rest = set(FIELD.findall('\n'.join(l for i, l in enumerate(lines) if i not in lost)))
        gone = {i for i, way in lost.items() if way and way[-1] not in rest}
        if not gone:
            return '\n'.join(lines)
        lines = [l for i, l in enumerate(lines) if i not in gone]


def whole_records(text, recs):
    """The records that this text takes as a whole."""
    out = set()
    for w in set(re.findall(r'\w+', text)):
        m = re.match(r'([a-z]\w*?)_(T_\w+)$', w)
        if m and m[2] in recs and not HARMLESS.match(m[1]):
            out.add(m[2])
    out |= {n for n in re.findall(r'\((T_\w+)\) ?\{ ?(?!0 ?\}|\.|\})', text) + re.findall(r'sizeof ?\(?(T_\w+)', text) + re.findall(r'\((?:const )?(T_\w+) ?\*\)', text) + re.findall(r'\b(T_\w+) \w+ = \{ ?(?!0 ?\}|\.|\})', text) if n in recs}
    return out


def left_of(b, used):
    """This C without the statements that mention a field that nobody reads, and without the loops that are empty then."""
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
                inner = left_of(b[i + 1:end], used)
                if inner.strip() or not re.match(r'\s*for\b', b[start:]):
                    out.append(b[start:i + 1] + inner + '}')
                start = end + 1
            i = end
        i += 1
    keep(b[start:])
    return ''.join(out)


def cut(t, read_only=True):
    i = t.index('#undef stops')
    body = unread(t[i:]) if read_only else t[i:]
    top, parts, by = [], [], {}
    for b in blocks(t[:i]):
        ns = names(b)
        if b.startswith('//') or not ns:
            top.append(b); continue
        parts.append(b)
        for n in ns:
            by.setdefault(n, len(parts) - 1)
    recs = {}
    for b in parts:
        m = REC.match(b)
        if m and '{' not in m[1]:
            fs = [(x[1], x[2], x[3] or '') if (x := PART.match(f.strip())) else None for f in m[1].split(';') if f.strip()]
            if None in fs:
                raise ValueError(f'a field that I cannot read: {b[:200]}')
            recs[m[3]] = fs
    inside = {n: [m for m in recs if m != n and any(re.search(rf'(?:^|_){m}$', ty) for ty, _, _ in recs[n])] for n in recs}
    used, whole, reads = set(), set(), [body]

    def read(text):
        used.update(FIELD.findall(text))
        used.update(re.findall(r'[{,] ?\.(\w+_) = ', text))
        todo = list(whole_records(text, recs))
        while todo:
            n = todo.pop()
            if n not in whole:
                whole.add(n)
                used.update(f for _, f, _ in recs[n])
                todo += inside[n]
    small, seen, known = {}, set(), set()

    def small_part(k):
        """This part without the fields that nobody reads."""
        b = parts[k]
        m = REC.match(b)
        if m and m[3] in recs:
            fs = [f'{ty} {f}{more};' for ty, f, more in recs[m[3]] if f in used]
            return f"typedef struct {{ {' '.join(fs) or 'u8 nothing;'} }}{m[2] or ''} {m[3]};"
        return b if used.issuperset(FIELD.findall(b)) else left_of(b, used)
    # What is no mere copy, comparison or limit reads what it mentions
    while True:
        now, todo, own = len(used), [body, '\n'.join(top)], set()
        while todo:
            for w in re.findall(r'\w+', todo.pop()):
                k = by.get(w)
                if k is not None and k not in own:
                    own.add(k)
                    todo.append(small_part(k))
                    if not REC.match(parts[k]) and not MERE.search(parts[k]) and FIELD.search(parts[k].replace('{.', '{ x.').replace(', .', ', x.')):
                        reads.append(parts[k])
        for x in reads:
            read(x)
        reads = []
        if len(used) == now:
            break
    order = []

    def take(text):
        for w in re.findall(r'\w+', text):
            k = by.get(w)
            if k is not None and k not in seen:
                seen.add(k)
                small[k] = small_part(k)
                take(small[k])
                order.append(k)
    take(body)
    take('\n'.join(top))
    types = [k for k in order if parts[k].startswith('typedef') or re.match(r'#ifdef POINTS_\w+\ntypedef', parts[k]) or parts[k].startswith(('#define', '#ifdef FOLDING'))]
    rest = [k for k in order if k not in set(types)]
    return '\n'.join([*top, *(small[k] for k in types), *(small[k] for k in rest)]) + '\n' + body
