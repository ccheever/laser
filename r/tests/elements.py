"""Does `stops` list every fact about elements that a run can break? python3 -B tests/elements.py [SEED FILES] [--plant [WORD]]

Random programs write, swap, fill and copy elements, call functions that say what they do to a list, and count. They claim things about all elements of
a list, about any two of them, and about how often a value is there. Many of those claims are wrong. They run, and each check that failed in a run has to
be on the list of `stops`. With `--plant`, the prover believes something that isn't so, and this has to notice. LLP 0068.005."""
import sys

import proves
from content import Content
from counts import CountsShown
from grows import changed
import points
from stops import Proof

HEAD = """fn fill(edit xs: u32[], v: u32):
	gives each x in xs: x == v
	for i in 0..<xs.len: xs[i] = v
fn raise(edit xs: u32[], v: u32):
	gives each x, i in xs: x >= old(xs)[i]
	gives each x in xs: x >= v
	for i in 0..<xs.len:
		keep each x in xs[0..<i]: x >= v
		keep each x, k in xs: x >= old(xs)[k]
		if xs[i] < v: xs[i] = v
fn swap(edit xs: u32[], a, b: u32):
	needs a < xs.len and b < xs.len
	gives same_items(xs, old(xs))
	let was = xs[a]
	xs[a] = xs[b]
	xs[b] = was
fn low(edit xs: u32[]):
	gives same_items(xs, old(xs))
	gives each x in xs: xs[0] <= x
	for i in 1..<max(xs.len, 1):
		keep same_items(xs, old(xs))
		keep each x in xs[0..<i]: xs[0] <= x
		if xs[i] < xs[0]: swap(edit xs, 0, i)
fn some(n, v: u32) -> u32[+]:
	gives result.len == n % 4
	gives each x in result: x == v
	var xs: u32[+]
	xs.add_many(n % 4, v)
	return xs
fn has(xs: u32[], v: u32) -> bool:
	gives result == (count(xs, v) > 0)
	for i in 0..<xs.len:
		keep count(xs[0..<i], v) == 0
		if xs[i] == v: return true
	return false
"""


class Elements:
    head, many, seconds = HEAD, 10, 4

    def __init__(self, r, k):
        self.r, self.n, self.numbers, self.lists = r, 0, [], []
        gives = [f"\tgives {self.claim('xs', True)}" for _ in range(r.choice([0, 0, 1]))]
        self.lines = [f"fn f{k}(edit xs: u32[], edit ys: u32[], edit zs: u32[+], n, m: u32, c: bool) -> u32:", *gives, *self.block(r.choice([1, 2, 3]), 1), "\treturn 0"]
        self.law = [f"law r{k}(edit xs: u32[], edit ys: u32[], edit zs: u32[+], n, m: u32, c: bool):", f"\tlet x = f{k}(edit xs, edit ys, edit zs, n, m, c)"]

    def block(self, many, deep):
        out, was, had = [], list(self.numbers), list(self.lists)
        for _ in range(many):
            out += ["\t" * deep + x for x in self.statement(deep)]
            if self.r.random() < 0.6:
                out.append("\t" * deep + f"assert {self.claim(self.list())}")
        self.numbers, self.lists = was, had
        return out

    def list(self):
        return self.r.choice(["xs", "xs", "xs", "ys", "zs", *self.lists, *self.lists])

    def part(self, xs):
        """All of it, or a piece that is there whatever happens."""
        return self.r.choice([xs, xs, xs, f"{xs}[0..<min(1, {xs}.len)]", f"{xs}[0..<n % ({xs}.len + 1)]", f"{xs}[n % ({xs}.len + 1)..<{xs}.len]", f"{xs}[{xs}.len / 2..<{xs}.len]"])

    def value(self):
        return self.r.choice(["0", "0", "1", "2", "n % 3", "n % 3", "m % 3", *self.numbers])

    def new(self):
        self.n += 1
        return f"a{self.n}"

    def claim(self, xs, gives=False):
        r, v, p = self.r, self.value(), self.part(xs)
        mine = [f"each x in {p}: x {r.choice(['<', '<=', '==', '!=', '>='])} {v}", f"each x, i in {p}: x == {v} or i {r.choice(['<', '>=', '!='])} {r.choice(['1', '2', 'n % 4'])}",
                f"each a before b in {p}: a {r.choice(['<=', '!=', '=='])} b", f"count({p}, {v}) {r.choice(['==', '<=', '>='])} {r.choice(['0', '1', '2', f'count({self.list()}, {v})'])}",
                f"has({p}, {v}) == (count({p}, {v}) != 0)", f"same_items({p}, {self.part(self.list())})"]
        two = [f"same_items({p}, {self.part(self.list())})" for _ in range(2)]
        mine.append(r.choice([f"{two[0]} or {two[1]}", f"not {two[0]}", f"{two[0]} and {two[1]}", f"(c or {two[0]})", f"{xs}.len < 2 or {two[0]}"]))
        if gives:
            mine = [f"each x, i in {xs}: x == old({xs})[i]", f"same_items({xs}, old({xs}))", f"count({xs}, n) {r.choice(['==', '>=', '<='])} count(old({xs}), n)", f"each x, i in {xs}: x == old({xs})[i] or x == n % 3", *mine[:3]]
        return r.choice(mine)

    def statement(self, deep):
        r, xs, ys, a, v = self.r, self.list(), self.list(), self.new(), self.value()
        at = r.choice(["0", "0", "1", "n % 4", "m % 4", f"{xs}.len / 2"])
        there = f"if {at} < {xs}.len: "
        full = f"if {xs}.len >= 4: "
        known = [f"let {a} = {xs}[{at}] if {at} < {xs}.len else 7"]
        ways = [[f"{there}{xs}[{at}] = {v}"], [f"{there}{xs}[{at}] = {v}"], known, known, [f"if {at} < {xs}.len and n % 4 < {xs}.len: swap(edit {xs}, {at}, n % 4)"], [f"fill(edit {self.part(xs)}, {v})"], [f"raise(edit {self.part(xs)}, {v})"],
                [f"low(edit {self.part(xs)})"], [f"clear(edit {self.part(xs)})"], [f"{full}{xs}[0..+4] = u32x4({v})"], [f"zs.add({v})"], ["if zs.len > 0: zs.cut(zs.len - 1)"], [f"zs.add_many(n % 3, {v})"],
                [f"for {a} in 0..<{xs}.len:", f"\tif {xs}[{a}] == {v}: {xs}[{a}] = {self.value()}"], [f"for {a} in 0..<min({xs}.len, {ys}.len): {xs}[{a}] = {ys}[{a}]"],
                [f"for {a} in 0..<{xs}.len:", f"\tkeep each x in {xs}[0..<{a}]: x {r.choice(['==', '<=', '!='])} {v}", f"\t{xs}[{a}] = {r.choice([v, v, self.value()])}"],
                [f"if {full[3:]}", f"\tlet v{a} = u32x4({xs}[0..+4]).eq(u32x4({v}))", f"\tif v{a}.any(): assert count({xs}[0..<4], {v}) > {r.choice(['0', '0', '0', '1'])}"],
                [f"if {full[3:]}", f"\tlet v{a} = (u32x4({xs}[0..+4]).eq(u32x4({v})) & u32x4(1)).total()", f"\tassert u32(v{a}) {r.choice(['==', '==', '<'])} count({xs}[0..<4], {v})"],
                [f"let b{a} = count({xs}, {v})", f"{there}{xs}[{at}] = {v}", f"assert count({xs}, {v}) {r.choice(['>=', '>=', '==', '>'])} b{a}"]]
        change = r.choice([f"clear(edit {xs}[0..<at{a}])", f"fill(edit {xs}[0..<at{a}], {v})", f"raise(edit {xs}[at{a}..<{xs}.len], {v})", f"raise(edit {xs}, {v})", f"low(edit {xs}[0..<at{a}])", f"{xs}[at{a}] = {v}", *[f"if {xs}.len - at{a} >= 4: {xs}[at{a}..+4] = u32x4({v})", f"if {xs}.len - at{a} >= 2 and {ys}.len >= 2: {xs}[at{a}..+2] = [{v}, 1]"] * 2])      # what it leaves alone, and what not
        look = r.choice([f"{xs}[to{a}] == was{a}", f"{xs}[to{a}] == {'0' if 'clear' in change else v}", f"count({xs}, {v}) == many{a}", f"count({xs}, {v}) >= many{a}"])
        ways += [[f"let at{a} = n % 4", f"let to{a} = {r.choice([f'at{a}', f'at{a}', '0', 'm % 4', f'at{a} + 1'])}", f"let many{a} = count({xs}, {v})", f"if at{a} < {xs}.len and to{a} < {xs}.len:", f"\tlet was{a} = {xs}[to{a}]", f"\t{change}", f"\tassert {look}"]] * 5
        # What an agent fooled the prover with, that random programs hadn't come to by themselves.
        at2 = f"{at} < {xs}.len and {xs}.len >= 2"
        claim = r.choice([f"{xs}[{at}] == w{a}", f"e{a} == w{a}", f"{xs}[{at}] == {v}", f"count({xs}, w{a}) > 0", f"e{a} == {xs}[{at}]"])
        ways += [[f"if {at2}:", f"\tedit e{a} = {r.choice([f'{xs}[{at}]', f'{xs}[0..<{xs}.len][{at}]', f'({xs} as u32[1][])[{at}][0]'])}", f"\tlet w{a} = e{a}", "\t" + r.choice([f"e{a} = {v}", f"e{a} +%= 1", f"{xs}[{at}] = {v}", f"clear(edit {xs}[0..<2])"]), f"\tassert {claim}"]] * 2
        ways += [[f"if {at} < {xs}.len: ({xs}[{at}] as u8[4])[{r.choice(['0', 'n % 4'])}] = u8({v} % 256)"], [f"let o{a} = count({self.part(xs)}, {v})", f"let v{a} = u32x4({self.part(xs)}, 0)", f"assert o{a} {r.choice(['<=', '<=', '=='])} {r.choice(['4', f'u32((v{a}.eq(u32x4({v})) & u32x4(1)).total())', 'n'])}"]]
        new = r.choice([[f"edit l{a} = some(n, {v})"], [f"var l{a}: u32[+]"], [f"var l{a} = some(m, {v})"], [f"var l{a}: u32[5]"], [f"var l{a}: u32[5]"]])
        ways += [new] * 3
        many = [f"b{a}{i}" for i in range(r.choice([2, 5, 7]))]
        ways += [[*[f"var {b} = {r.choice(['true', 'false'])}" for b in many], f"var i{a} = zs.len", f"while i{a} > {r.choice(['0', '0', '1'])}:", f"\tkeep i{a} == zs.len", *[f"\t{b} = not {b}" for b in many], f"\tzs.cut(i{a} - 1)", f"\ti{a} -= 1"]]
        way = r.choice(ways)
        if way is new and "[5]" not in new[0]:
            self.lists.append(f"l{a}")
        elif way is new:
            self.lists.append(r.choice([f"l{a}", f"l{a}", f"l{a}[0..<5]"]))
        if way is known:
            self.numbers.append(a)
        elif deep < 3 and r.random() < 0.15:
            return [f"if {r.choice(['c', 'n % 2 == 0', f'{xs}.len > 1'])}:", *self.block(2, 1)]
        return way


class Stories(Elements):
    """Short ones: a list from anywhere, something known of it, one change on any way there is, and a claim that would be so if the prover hadn't seen the change, or
    hadn't seen it right. This is what random statements in a row hardly ever come to."""
    head = HEAD + """record Q:
	items: u32[+]
	body: u32[8]
	most: u32
sum Has: One(l: u32[+]), Two(l: u32[+], n: u32)
fn few(v: u32) -> u32[+]:
	gives result.len == 5
	gives each x in result: x == v
	return [v, v, v, v, v]
fn puts(edit xs: u32[], i, v: u32) -> u32:
	needs i < xs.len
	gives result == i and xs[i] == v and xs.len == old(xs.len)
	gives each x, k in xs: k == i or x == old(xs)[k]
	xs[i] = v
	return i
fn all_are(xs: u32[], v: u32): needs each x in xs: x == v
fn all_but(xs: u32[], v, i: u32): needs each x, k in xs: x == v or k == i
fn sets(edit xs: u32[], v, i: u32):
	gives each x, k in xs: x == (v if k == i else old(xs)[k])
	if i < xs.len: xs[i] = v
"""
    many = 30

    def few(self, k):
        """An array of fixed length, the same value everywhere, another one in one place, and a claim that stands or falls with that place. The prover sees such an array element by
        element, and what a call is lent of it as a list. Whoever forgets the last element or is off by one is only noticed here: with a claim that fails everywhere nobody sees it."""
        r = self.r
        v, u = r.choice([("1", "2"), ("0", "1"), ("n", "n +% 1"), ("n % 3", "m % 3"), ("0", "n")])
        N = r.choice([2, 3, 4, 5])
        lines, L, N = r.choice([(["var a: u32[%d]" % N], "a", N), (["var a: u32[%d]" % N], "a", N), ([], "q.body", 8), (["if g.len < 2: return 0"], "g[m % 2]", 4), (["if g.len < 2: return 0", "edit a = g[1]"], "a", 4)])
        at = r.choice(["0", str(N - 1), str(N - 1), "1", f"j % {N}"])
        lines += r.choice([[f"fill(edit {L}, {v})"], [f"for k in 0..<{N}: {L}[k] = {v}"], [f"for edit x in {L}: x = {v}"], [f"{L} = [{', '.join([v] * N)}]"]])
        lines += r.choice([[f"{L}[{at}] = {u}"], [f"{L}[{at}] = {u}"], [f"sets(edit {L}, {u}, {at})"], [f"let t = puts(edit {L}, {at}, {u})"], [f"fill(edit {L}[{at}..<{N}], {u})"], [f"fill(edit {L}[0..<{at}], {u})"], [f"clear(edit {L}[{at}..+1])"], []])
        if r.random() < 0.3:
            lines += r.choice([[f"swap(edit {L}, 0, {N - 1})"], [f"low(edit {L})"], [f"raise(edit {L}, {v})"], [f"let b = {L}", f"{L} = b"]])
        other = r.choice([at, at, "0", str(N - 1), "j"])
        part = r.choice([L, L, L, f"{L}[1..<{N}]", f"{L}[0..<{N - 1}]"])
        claims = [f"assert each x in {part}: x == {v}", f"assert each x in {part}: x == {v}", f"assert each x, k in {L}: x == {v} or k == {other}", f"all_are({part}, {v})", f"all_are({part}, {v})", f"all_but({L}, {v}, {other})",
                  f"assert {L}[{other}] == {v}", f"assert count({L}, {v}) {r.choice(['==', '>='])} {r.choice([N, N - 1])}", f"assert each x before y in {L}: x == y", f"assert {L}[0..<{N}] == [{', '.join([v] * N)}]"]
        return lines + r.sample(claims, 2) + ["return 0"]

    def __init__(self, r, k):
        self.r, self.n = r, 0
        if r.random() < 0.3:
            self.lines = [f"fn f{k}(edit xs: u32[], edit zs: u32[+], edit q: Q, edit qs: Q[+], edit h: Has, edit g: u32[4][], n, m, i, j: u32) -> u32:", *("\t" + x for x in self.few(k))]
            self.law = [f"law r{k}(edit xs: u32[], edit zs: u32[+], edit q: Q, edit qs: Q[+], edit h: Has, edit g: u32[4][], n, m, i, j: u32):", f"\tlet x = f{k}(edit xs, edit zs, edit q, edit qs, edit h, edit g, n, m, i % 5, j % 5)"]
            return
        v, u = (r.choice(["0", "0", "1", "n", "n % 3", "m % 3"]) for _ in range(2))
        lines, L = r.choice([([], "xs"), ([], "xs"), ([], "zs"), ([], "q.body"), ([], "q.items"), ([f"edit a = few({v})"], "a"), ([f"var a = few({v})"], "a"), (["var a: u32[+]", f"a.add_many(5, {v})"], "a"), (["var a: u32[6]"], "a"),
                             (["if xs.len < 6: return 0", "edit a = xs[1..<6]"], "a"), (["edit a = q.items"], "a"), (["if qs.len < 2: return 0"], "qs[m % 2].items"), (["if qs.len < 2: return 0", "edit a = qs[1]"], "a.items"), (["if qs.len < 1: return 0"], "qs[0].body"),
                             (["var a = Q()", f"a.items.add_many(4, {v})"], "a.items"), (["var a = Q()"], "a.body"), (["match h:", "\tOne(l):"], "l"), (["match h:", "\tTwo(l, _):", f"\t\tl.add_many(5, {v})"], "l"), (["if g.len < 2: return 0"], "g[m % 2]")])
        own = L in ("zs", "q.items", "l", "a.items") or L[-6:] == ".items" or L == "a" and ("few" in lines[-1] or "add_many" in lines[-1] or "q.items" in lines[-1])
        deep = "\t\t" if lines[:1] == ["match h:"] else ""
        body, names = [f"if {L}.len < 4 or i >= 4 or j >= 4: return 0"] if L != "g[m % 2]" else ["if i >= 4 or j >= 4: return 0"], []
        if r.random() < 0.4:
            body.append(f"{r.choice(['edit', 'edit', 'read'])} e = {r.choice([f'{L}[i]', f'{L}[0..<4][i]', f'({L}[i..+1] as u32[])[0]'])}")
            names.append(body[-1])
        if r.random() < 0.3:
            body.append(f"{r.choice(['edit', 'read'])} p = {L}[{r.choice(['0..<4', '0..<4', 'j..<4'])}]")
            names.append(body[-1])
        e, p = (any(x.split()[1] == n for x in names) for n in "ep")
        if r.random() < 0.3:
            body.append(f"{L}[{r.choice('ij')}] = {r.choice([u, v])}")
        body += [f"let w = {L}[i]", f"let many = {L}.len", f"let c = count({L}, {r.choice([u, 'w', v])})"]
        ways = [[f"{L}[j] = {u}"], [f"{L}[i] = {u}"], [f"({L}[{r.choice('ij')}] as u8[4])[{r.choice('0j')}] = {r.choice('01')}"], [f"{L}[0..<4][j] = {u}"], [f"clear(edit {L}[0..<{r.choice('24j')}])"], [f"{L}[0..+4] = u32x4({u})"], [f"fill(edit {L}[0..<j], {u})"],
                [f"swap(edit {L}, i, j)"], [f"low(edit {L})"], [f"raise(edit {L}[j..<4], {u})"], [f"for k in 0..<4: {L}[k] = {u}"], [f"for edit x in {L}: x = {u}"], [f"for edit x, k in {L}[0..<4]:", f"\tif k >= j: x = {u}"],
                ["var k: u32", "while k < 4:", f"\tif {L}[k] == w: {L}[k] = {u}", "\tk += 1"], ["q = Q()"], ["if qs.len > 1: qs[1] = Q()"], [f"q.body[j] = {u}"], [f"xs[0..<min(xs.len, 4)][j % min(max(xs.len, 1), 4)] = {u}"] if L in ("a", "zs") else [f"if xs.len > j: xs[j] = {u}"]]
        if any(x[:6] == "edit e" for x in names):
            ways += [[f"e = {u}"], [f"e = {u}"], ["e +%= 1"]] * 2
        if any(x[:6] == "edit p" for x in names):
            ways += [[f"if j < p.len: p[j] = {u}"], ["clear(edit p)"], [f"for edit x in p: x = {u}"]] * 2
        ways += [[f"fill(edit {L}[0..<j], {u})"], [f"fill(edit {L}[j..<4], {u})"]] * 2
        call, now = f"puts(edit {L}, j, {u})", r.choice(["o", "o", u])       # something changes in the middle of a line. If that is against the rules, another program takes its place
        mid = [[f"{L}[{call}] = {L}[j] +% 1", f"assert {L}[j] == {now} +% 1"], [f"let t = {L}[j] +% {call}", f"assert t == {now} +% j"], [f"let many0 = count({L}[0..<4], j)", f"let t = count({L}[0..<4], {call})", f"assert t == {r.choice(['many0', f'count({L}[0..<4], j)'])}"],
               [f"q.body[{call}..+1] = {L}[j..+1]", f"assert q.body[j] == {now}"], [f"var t: u32[4]", f"t[{call}..+1] = {L}[j..+1]", f"assert t[j] == {now}"], [f"if xs.len > 4: xs[{call}] = {L}[j]", f"assert xs.len <= 4 or xs[j] == {now}"], [f"{L}[j] {r.choice(['+%=', '='])} {call}", f"assert {L}[j] == {r.choice(['j', 'o +% j', f'{u} +% j'])}"],
               [f"let t = [{L}[j], {call}, {L}[j]]", f"assert t[{r.choice('02')}] == {now}"], ["var t: u32[+][4]", f"t[{call}].add_all({L}[j..<4])", f"assert t[j][0] == {now}"], [f"let t = {L}[j..<4] == {L}[{call}..<4]", f"assert t == {r.choice(['true', f'(o == {u})'])}"], [f"let t = u32x4({L}[0..+4]) +% u32x4({call})", f"assert t[0] == {L}[0] +% j"]]
        ways += [[f"let o = {L}[j]", *x] for x in mid]
        wipe = r.choice([f"clear(edit {L}[0..<j])", f"clear(edit {L}[0..<j])", f"fill(edit {L}[0..<j], 0)"])       # up to there, and not that one
        ways += [[f"let o = {L}[j]", wipe, f"assert {L}[j] == {r.choice(['o', '0'])}"], [f"let z = count({L}[j..<4], 0)", wipe, f"assert count({L}[0..<4], 0) == z + j{r.choice(['', ' + 1'])}"]] * 2
        if own:
            ways += [[f"{L}.add({u})"], [f"{L}.cut(2)"], [f"let was = {L}.pop() else: return 0"], [f"let was = {L}.remove(j) else: return 0"], [f"if {L}.len > j: {L}.remove(j)"], [f"{L}.add_all({L}[0..<2])"], [f"{L} = few({u})"], [f"for k in 0..<j: {L}.add({u})"], [f"{L}.add_many(j, {u})"]] * 2
        body += r.choice(ways)
        if r.random() < 0.3:
            body += r.choice(ways)
        now = f"{L}.len" if L != "g[m % 2]" else "4"
        look = [f"{now} <= i or {L}[i] == w", f"{now} <= i or {L}[i] == w", f"{now} <= j or {L}[j] == {u}", f"count({L}, {u}) == c", f"count({L}, w) >= c", f"count({L}, {r.choice([u, v])}) {r.choice(['==', '<=', '>', '>='])} {r.choice(['0', '1', '4', now])}",
                f"{now} == many", f"each x in {L}: x == {u}", f"each x, k in {L}: x == {v} or k == {r.choice('ij')}"]
        body += [f"assert {x}" for x in r.sample(look, 2)]
        ends = ["\t\t_: pass"] if deep else []
        self.lines = [f"fn f{k}(edit xs: u32[], edit zs: u32[+], edit q: Q, edit qs: Q[+], edit h: Has, edit g: u32[4][], n, m, i, j: u32) -> u32:", *("\t" + x for x in lines), *("\t" + (deep and "\t\t") + x for x in body), *("\t" + x[1:] for x in ends), "\treturn 0"]
        self.law = [f"law r{k}(edit xs: u32[], edit zs: u32[+], edit q: Q, edit qs: Q[+], edit h: Has, edit g: u32[4][], n, m, i, j: u32):", f"\tlet x = f{k}(edit xs, edit zs, edit q, edit qs, edit h, edit g, n, m, i % 5, j % 5)"]


def plant_c(op, old, new):
    """Another C body for one of the things that happen to a content."""
    def job():
        assert old in points.PLACES[op], (op, old)
        points.PLACES[op] = points.PLACES[op].replace(old, new)
    return job


IN = "(" + points.IN + ")"
PLANTS = {
    "a write changes no element": plant_c("set", "if (SAME_{n}[here][k]) v.at[k] = e;", ";"),
    "a write only changes the first place that is meant": plant_c("set", "if (SAME_{n}[here][k]) v.at[k] = e;", "if (here == k) v.at[k] = e;"),
    "nothing changes in a piece that somebody writes to": plant_c("but", "if (!" + IN + ")", "if (1)"),
    "filling a piece fills one more": plant_c("fill", "P_{n}[k] < lo + n", "P_{n}[k] <= lo + n"),
    "a write does not change how many there are": plant_c("set", "(e == VAL_{n}[j]) - (v.at[here] == VAL_{n}[j])", "0"),
    "what a write takes away still counts": plant_c("set", " - (v.at[here] == VAL_{n}[j])", ""),
    "counts stay when a piece changes": plant_c("but", "if (P_{n}[k] <= lo) r.pre", "if (1) r.pre"),
    "a fill counts one more": plant_c("fill", "one * (P_{n}[k] - (u32)lo)", "one * (P_{n}[k] - (u32)lo + 1)"),
    "between two places there are always more": plant_c("tidy", "one <= up &&", "one < up &&"),
    "a pair is one and the same element": changed(Content, "every", ("{j} > ANY1", "{j} == ANY1")),
    "a fact that was shown once is so for good": changed(Content, "see", ("i = At(i)", 'i = At(re.sub(r"\\+ t\\d+$", "+ 0", i))')),
    "every value is the one that is counted": plant_c("what", "return VAL_{n}[j] == v;", "return 1;"),
    "a loop changes nothing behind it": changed(Content, "guess_untouched", ("for i in (0, 2):", "for i in ():")),
    "lanes count for one more": changed(CountsShown, "in_lanes", ("{k} < {n} &&", "{k} <= {n} &&"), ('f"{off} + {n}"', 'f"{off} + {n} - 1"')),
    "a piece of a short array begins one later": plant_c("of", "&a[P_{n}[k]]", "&a[P_{n}[k] ? P_{n}[k] - 1 : 0]"),
    "nobody looks at the last element of a short array": changed(Content, "every", ("super().every(e, n, ", 'super().every(e, f"({n} - 1)", ')),
    "the first element is the only one": changed(Content, "every", ("{j} >= {off}", "{j} == {off}")),
}


def one(job):
    seed, plant = job
    if plant and seed == 1 and (bad := proves.fixed(plant, PLANTS, "short.lsrr")):
        return seed, bad, (0,) * 6
    return proves.one(job, Stories if job[0] % 2 else Elements, PLANTS)


if __name__ == "__main__":
    sys.exit(proves.main(PLANTS, one))
