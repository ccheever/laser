"""Twelve pairs of changes, each right alone and wrong together, and two more that were made to break the rule. Which tool of today notices, which functions have a question
then that neither side had asked, and which new text names something that the other side changed?

    python3 -B one/meets/cases.py [NUMBER ...]

Each case: a base, what ours changes and what theirs changes, as replacements. `git` merges by lines. If that conflicts, a merge that keeps both sides is written by hand."""
import hashlib, os, re, subprocess, sys, pathlib, tempfile, zlib
HERE = pathlib.Path(__file__).resolve().parent
R = HERE.parents[1] / 'r/laser.py'
TO = pathlib.Path(tempfile.mkdtemp())
os.environ['LASER_CACHE'] = str(TO / 'cache')
BASE = '''const PLACES = 8
sum Fault:
	Full = 1
	Missing = 2
record Item: kind, size: u32
record Shelf:
	items: Item[8]
	n: u32
const KINDS: u32[] = [
	11,
	12,
	13]
law few_kinds(): assert KINDS.len <= 4
fn sound(s: Shelf) -> bool: return s.n <= 8

fn room(s: Shelf) -> u32:
	needs sound(s)
	return 8 - s.n
fn can_take(s: Shelf, many: u32) -> bool:
	needs sound(s)
	return many <= room(s)

fn put(edit s: Shelf, item: Item) or Fault:
	needs sound(s)
	gives sound(s)
	if s.n == 8: return Fault.Full
	s.items[s.n] = item
	s.n += 1

fn place_of(s: Shelf, kind: u32) -> u32 or Fault:
	needs sound(s)
	gives result < s.n
	for i in 0..<s.n:
		if s.items[i].kind == kind: return i
	return Fault.Missing
fn size_of(s: Shelf, kind: u32) -> u32 or Fault:
	needs sound(s)
	return s.items[try place_of(s, kind)].size

fn total(s: Shelf) -> u64:
	needs sound(s)
	var sum: u64 = 0
	for i in 0..<s.n:
		sum +%= s.items[i].size
	if sum > 1000000:
		sum = 1000000
	return sum

fn code(f: Fault) -> u32:
	match f:
		Full: return 1
		Missing: return 2

law what_is_put_is_found(edit s: Shelf, item: Item):
	if not sound(s): return
	put(edit s, item) else: return
	assert fine(place_of(s, item.kind))
'''
A = lambda old, new: (old, new)
END = 'law what_is_put_is_found'
C = {}
C['1 a meaning changes, and a caller is new'] = (
    [A('	return 8 - s.n\n', '	return (8 - s.n) * 8                               // in bytes now\n'), A('	return many <= room(s)\n', '	return u64(many) * 8 <= room(s)\n')],
    [A(END, 'fn fill(edit s: Shelf, item: Item, many: u32):\n	needs sound(s)\n	if many > room(s): return\n	let from = s.n\n	for i in 0..<many: s.items[from + i] = item\n	s.n = from + many\n\n' + END)])
C['2 a need becomes stricter, and a caller is new'] = (
    [A('fn put(edit s: Shelf, item: Item) or Fault:\n	needs sound(s)\n', 'fn put(edit s: Shelf, item: Item) or Fault:\n	needs sound(s)\n	needs item.size > 0\n'), A('	if not sound(s): return\n	put', '	if not sound(s) or item.size == 0: return\n	put')],
    [A('fn total(', 'fn put_empty(edit s: Shelf, kind: u32) or Fault:\n	needs sound(s)\n	gives sound(s)\n	try put(edit s, Item(kind:, size: 0))\n\nfn total(')])
C['3 a case is new, and a match without `_`'] = (
    [A('	Missing = 2\n', '	Missing = 2\n	Locked = 3\n'), A('		Missing: return 2\n', '		Missing: return 2\n		Locked: return 3\n')],
    [A('fn total(', 'fn again(f: Fault) -> bool:\n	match f:\n		Full: return true\n		Missing: return false\n\nfn total(')])
C['4 a case is new, and a match with `_`'] = (
    [A('	Missing = 2\n', '	Missing = 2\n	Locked = 3                                          // worth trying again\n'), A('		Missing: return 2\n', '		Missing: return 2\n		Locked: return 3\n')],
    [A('fn total(', 'fn again(f: Fault) -> bool:\n	match f:\n		Full: return true\n		_: return false\n\nfn total(')])
C['5 one mistake mended in two places'] = (
    [A('	return s.items[try place_of(s, kind)].size\n', '	return s.items[try place_of(s, kind)].size +% 4      // with its head\n')],
    [A('		if s.items[i].kind == kind: return i\n	return Fault.Missing\n', '		if s.items[i].kind == kind: return i\n	return Fault.Missing\nfn with_head(s: Shelf, kind: u32) -> u32 or Fault:\n	needs sound(s)\n	return try size_of(s, kind) +% 4\n')])
C['6 both add the same step'] = (
    [A('	var sum: u64 = 0\n', '	var sum: u64 = 16                                   // the head\n')],
    [A('	return sum\n', '	return sum +% 16                                    // and the head\n')])
C['7 both take the next number'] = (
    [A('	Missing = 2\n', '	Missing = 2\n	Locked = 3\n'), A('		Missing: return 2\n', '		Missing: return 2\n		Locked: return 3\n')],
    [A('	Missing = 2\n', '	Missing = 2\n	Broken = 3\n'), A('		Missing: return 2\n', '		Missing: return 2\n		Broken: return 3\n')])
C['8 a limit passed by the sum'] = (
    [A('	11,\n', '	11,\n	15,\n')], [A('	13]\n', '	13,\n	20]\n')])
C['9 a promise goes, and somebody counts on it'] = (
    [A('	gives result < s.n\n	for i in 0..<s.n:\n		if s.items[i].kind == kind: return i\n	return Fault.Missing\n', '	for i in 0..<s.n:\n		if s.items[i].kind == kind: return i\n	return s.n\n'), A('	return s.items[try place_of(s, kind)].size\n', '	let at = try place_of(s, kind)\n	if at >= s.n: return Fault.Missing\n	return s.items[at].size\n')],
    [A('fn total(', 'fn kind_there(s: Shelf, kind: u32) -> u32 or Fault:\n	needs sound(s)\n	return s.items[try place_of(s, kind)].kind\n\nfn total(')])
C['10 a field is new, and somebody makes the record'] = (
    [A('record Item: kind, size: u32\n', 'record Item: kind, size, owner: u32\n')],
    [A('fn total(', 'fn put_empty(edit s: Shelf, kind: u32) or Fault:\n	needs sound(s)\n	gives sound(s)\n	try put(edit s, Item(kind:, size: 0))\n\nfn total(')])
C['11 a function goes, and a caller is new'] = (
    [A('fn room(s: Shelf) -> u32:\n	needs sound(s)\n	return 8 - s.n\n', ''), A('	return many <= room(s)\n', '	return many <= 8 - s.n\n')],
    [A('fn total(', 'fn is_full(s: Shelf) -> bool:\n	needs sound(s)\n	return room(s) == 0\n\nfn total(')])
C['12 the order of a list changes, and somebody searches it'] = (
    [A('	s.items[s.n] = item\n	s.n += 1\n', '	for i in 0..<s.n: s.items[s.n - i] = s.items[s.n - i - 1]\n	s.items[0] = item                                   // the newest comes first now\n	s.n += 1\n')],
    [A(END, 'fn newest(s: Shelf) -> Item or Fault:\n	needs sound(s)\n	if s.n == 0: return Fault.Missing\n	return s.items[s.n - 1]\nlaw the_newest_was_put_last(edit s: Shelf, item: Item):\n	if not sound(s): return\n	put(edit s, item) else: return\n	let x = newest(s) else: Item()\n	assert x == item\n\n' + END)])
C['13 a body changes, and a new caller knows only the contract'] = (
    [A('	var sum: u64 = 0\n', '	var sum: u64 = 16                                   // the head\n')],
    [A(END, 'fn total_with_head(s: Shelf) -> u64:\n	needs sound(s)\n	return total(s) +% 16\n\n' + END)])
C['14 two calls that together go round in a circle'] = (
    [A('	return 1\n', '	return over(n)\n')], [A('	return 3\n', '	return down(n)\n')],
    'fn down(n: u32) -> u32:\n	if n == 0: return 0\n	return 1\n\n\nfn over(n: u32) -> u32:\n	if n == 0: return 2\n	return 3\n')
HAND = {'7 both take the next number': lambda b, o, t: o.replace('	Locked = 3\n', '	Locked = 3\n	Broken = 3\n').replace('		Locked: return 3\n', '		Locked: return 3\n		Broken: return 3\n')}


def run(*a, t=100):
    x = subprocess.run([sys.executable, '-B', R, *map(str, a)], capture_output=True, text=True, timeout=t)
    return x.returncode, (x.stdout + x.stderr).strip()


def make(name):
    o, t, *own = C[name]
    base = own[0] if own else BASE
    d = TO / name.split()[0]
    d.mkdir(parents=True, exist_ok=True)
    out = {'base': base}
    for side, edits in (('ours', o), ('theirs', t)):
        x = base
        for a, b in edits:
            assert x.count(a) == 1, (name, side, a, x.count(a))
            x = x.replace(a, b)
        out[side] = x
    for k, v in out.items():
        (d / f'{k}.lsr').write_text(v)
    g = subprocess.run(['git', 'merge-file', '-p', d / 'ours.lsr', d / 'base.lsr', d / 'theirs.lsr'], capture_output=True, text=True)
    clean = g.returncode == 0
    m = g.stdout if clean else HAND[name](base, out['ours'], out['theirs'])
    (d / 'merged.lsr').write_text(m)
    return d, clean


def parts(path):
    """Each declaration by its name, without comments."""
    ds = re.split(r'\n(?=(?:pub |extern )?(?:fn|record|sum|const|law) )', path.read_text())
    return {re.match(r'\s*(?:pub |extern )?\w+ (\w+)', d)[1]: re.sub(r'\s*//.*', '', d).strip() for d in ds if d.strip()}


def naming(d):
    """What one side wrote anew that names what the other side changed."""
    b, o, t = (parts(d / f'{v}.lsr') for v in ('base', 'ours', 'theirs'))
    o, t = ({n: x for n, x in s.items() if b.get(n) != x} for s in (o, t))
    return sorted({n for x, y in ((o, t), (t, o)) for n in x if (set(re.findall(r'\w+', x[n])) - {n}) & set(y)})


def asked(path):
    """The questions of one version, without where their lines stand. None if it doesn't compile."""
    sys.path.insert(0, str(HERE))
    from cut import cut
    from questions import questions
    try:
        got = questions(path, 1)
    except SystemExit:
        return None
    return {n: hashlib.sha256(re.sub(r'\b\d{8,9}\b', '0', cut(zlib.decompress(t).decode())).encode()).hexdigest() for n, t in got.items()}


if __name__ == '__main__':
    for name in C:
        if sys.argv[1:] and name.split()[0] not in sys.argv[1:]:
            continue
        d, clean = make(name)
        said = {v: run('check', d / f'{v}.lsr', '--jobs', 2, '--seconds', 1) for v in ('base', 'ours', 'theirs', 'merged')}
        q = {v: asked(d / f'{v}.lsr') for v in said}
        alone = all(c == 0 and 'Open:' not in s for v, (c, s) in said.items() if v != 'merged')
        old = {h for v in ('base', 'ours', 'theirs') for h in (q[v] or {}).values()}
        new = 'it does not compile' if q['merged'] is None else ', '.join(n for n, h in q['merged'].items() if h not in old) or 'none'
        lines = [l for l in said['merged'][1].split('\n') if re.search(r'Open: \S+:\d+|false|: error|^\S+:\d+:', l)]
        print(f"## {name}\n   each side alone is {'right' if alone else 'NOT RIGHT'}; git merges {'cleanly' if clean else 'with a conflict'}\n   check says: {lines[0][:150] if lines else 'nothing'}\n   a question that neither side had asked: {new}\n   names what the other side changed: {', '.join(naming(d)) or 'none'}")
