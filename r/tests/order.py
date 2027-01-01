"""One line that reads something and changes it: python3 -B tests/order.py [SEED] [LINES], or --plant for mistakes in the compiler, or --all.

Everything in a line goes from left to right, and a word is what it was when its turn came. With these exceptions: a value is worked out before the place that gets it, also in `x += y` and
`rows[n].add(y)`, and `xs[f(edit xs)]` reads the element after the change. If f may move the list, the number comes first, and then the place is looked up.
Each row below says the same in steps of one thing each. What is refused is fine, but what is taken has to do what the steps do: the same numbers, and a stop if they stop."""
import os, random, re, subprocess as sp, sys, tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE)]
import body
import laws
from joins import NO_SLP
from program import Program

# What may stand for {a}, for {e} and {b}, and the row: kinds, the line, and the same in steps. `;` ends a line, and `. ` begins one that is further in. `now x = …` is what is there now, in a copy.
# Where a name for the place would be over after {b}, as that may move the list, the second way behind `||` is right.
ROWS = """
W | r = {a} + {b}                            | now x = {a}; let y = {b}; r = x + y
W | r = {b} + {a} * 5                        | let y = {b}; r = y + {a} * 5
W | r = {a} *% 9 ^ {b}                       | now x = {a}; let y = {b}; r = x *% 9 ^ y
W | r = {a} - {b}                            | now x = {a}; let y = {b}; r = x - y
W | r = {a} << {b}                           | now x = {a}; let y = {b}; r = x << y
W | r = 1 if {a} < {b} else 0                | now x = {a}; let y = {b}; r = 1 if x < y else 0
W | r = min({a}, {b})                        | now x = {a}; let y = {b}; r = min(x, y)
W | r = two({a}, {b})                        | now x = {a}; let y = {b}; r = two(x, y)
W | r = owt({b}, {a})                        | let y = {b}; r = owt(y, {a})
W | r = {a}.two({b})                         | now x = {a}; let y = {b}; r = two(x, y)
W | r = {a} if {b} > 1 else 7                | let y = {b}; r = {a} if y > 1 else 7
W | r = {b} if {a} > 1 else 7                | now x = {a}; r = 7; if x > 1:; . r = {b}
W | r = {a} + {b} + {a}                      | now x = {a}; let y = {b}; r = x + y + {a}
W | r = ({a} + {b}) * 2 + {b}                | now x = {a}; let y = {b}; let z = (x + y) * 2; let w = {b}; r = z + w
W | r = of([{a}, {b}, {a}], 1)               | now x = {a}; let y = {b}; let z = {a}; r = of([x, y, z], 1)
W | r = 1 if {a} > 0 and {b} > 1 else 0      | now x = {a}; r = 0; if x > 0:; . let y = {b}; . r = 1 if y > 1 else 0
W | r = 1 if {a} > 1 or {b} > 1 else 0       | now x = {a}; r = 1; if x <= 1:; . let y = {b}; . r = 1 if y > 1 else 0
W | r = xs[{a}] + {b}                        | let x = xs[{a}]; let y = {b}; r = x + y
W | r = of(ys[0..<{a}], {b})                 | let x = copy(ys[0..<{a}]); let y = {b}; r = of(x, y)
W | r = rows[{b}][{a}]                       | let i = {b}; r = rows[i][{a}]
W | r = rows[{a} % 4][{b} % 2]               | read p = rows[{a} % 4]; let j = {b} % 2; r = p[j] || let j = {b} % 2; r = rows[{a} % 4][j]
W | r = two(rows[{b}][0], {a})               | let i = {b}; let x = rows[i][0]; r = two(x, {a})
W | r = mix(u32x4({a}), u32x4({b}))          | now x = {a}; let y = {b}; r = mix(u32x4(x), u32x4(y))
W | for i in {a}..<{b} + 3: r = r *% 3 +% i  | now x = {a}; let y = {b} + 3; for i in x..<y: r = r *% 3 +% i
W | r = doc_of(Doc(n: {a}, xs: [{b}], nums: [{a}, {b}, 0, 1]), 1) | now x = {a}; let y = {b}; let z = {a}; let w = {b}; r = doc_of(Doc(n: x, xs: [y], nums: [z, w, 0, 1]), 1)
W | arr[{b}] = {a}                           | now v = {a}; let i = {b}; arr[i] = v
W | arr[{b}] += {a}                          | now v = {a}; let i = {b}; arr[i] += v
W | arr[{a} % 4] = {b}                       | let v = {b}; arr[{a} % 4] = v
W | rows[{b}][0] = {a}                       | now v = {a}; let i = {b}; rows[i][0] = v
W | rows[{a} % 4].add({b})                   | let v = {b}; rows[{a} % 4].add(v)
W | rows[{b}].add({a})                       | now v = {a}; let i = {b}; rows[i].add(v)
W | rows[{b}] = [{a}, 2]                     | now v = {a}; let i = {b}; rows[i] = [v, 2]
W | docs[{b}].n = {a}                        | now v = {a}; let i = {b}; docs[i].n = v
S | {a} = {b}                                | let v = {b}; {a} = v
S | {a} = {a} + {b}                          | now x = {a}; let y = {b}; {a} = x + y
S | {a} = {b} + {a}                          | let y = {b}; let v = y + {a}; {a} = v
S | {a} += {b}                               | let v = {b}; {a} += v
S | {a} += {a} + {b}                         | now x = {a}; let y = {b}; {a} += x + y
L P A | r = {a}[{b}]                         | read p = {a}; let i = {b}; r = p[i] || let i = {b}; r = {a}[i]
L P A | r = of({a}[0..<{b}], 1)              | read p = {a}; let i = {b}; r = of(p[0..<i], 1) || let i = {b}; r = of({a}[0..<i], 1)
L P A | r = {a}[{b}] + {a}[0]                | read p = {a}; let i = {b}; let x = p[i]; r = x + {a}[0] || let i = {b}; let x = {a}[i]; r = x + {a}[0]
L P A | r = {a}[{b}] + {b}                   | read p = {a}; let i = {b}; let x = p[i]; let y = {b}; r = x + y || let i = {b}; let x = {a}[i]; let y = {b}; r = x + y
L P A | r = of({a}, {a}[{b}])                | now x = {a}; read p = {a}; let i = {b}; r = of(x, p[i]) || now x = {a}; let i = {b}; r = of(x, {a}[i])
L P A | r = u32(hash({a}, {b}) & 0xffff)     | now x = {a}; let y = {b}; r = u32(hash(x, y) & 0xffff)
L P A | r = mix(u32x4({a}, 0), u32x4({b}))   | now x = {a}; let y = {b}; r = mix(u32x4(x, 0), u32x4(y))
L P A | r = mix(u32x4({b}), u32x4({a}, 0))   | let y = {b}; r = mix(u32x4(y), u32x4({a}, 0))
L P A | r = some({a}, {b})                   | now x = {a}; let y = {b}; r = some(x, y)
L P A | r = nth({a}, {b})                    | now x = {a}; let y = {b}; r = nth(x, y)
L P A | r = of({a}, {b})                     | now x = {a}; let y = {b}; r = of(x, y)
L P A | r = {a}.of({b})                      | now x = {a}; let y = {b}; r = of(x, y)
L P A | r = fo({b}, {a})                     | let y = {b}; r = fo(y, {a})
L P A | r = of({a}, {b}) + {b}               | now x = {a}; let y = {b}; let z = of(x, y); let w = {b}; r = z + w
L P A | r = of({a}, {b}) +% {a}[0]           | now x = {a}; let y = {b}; r = of(x, y) +% {a}[0]
L P A | r = of({a}, of({a}, {b}) % 5)        | now x = {a}; now z = {a}; let y = {b}; r = of(x, of(z, y) % 5)
L P A | r = 1 if {a} == [{b}, 2, 3, 0] else 0        | now x = {a}; let y = {b}; r = 1 if x == [y, 2, 3, 0] else 0
L P | r = 1 if [{b}, 2, 1] == {a} else 0             | let y = {b}; r = 1 if [y, 2, 1] == {a} else 0
L P A | r = 1 if alike({a}, [{b}, 2, 2, 3]) else 0   | now x = {a}; let y = {b}; r = 1 if alike(x, [y, 2, 2, 3]) else 0
L P | r = 1 if {a} == list_of({a}, {b}) else 0       | now x = {a}; now z = {a}; let y = {b}; r = 1 if x == list_of(z, y) else 0
L P A | r = of(list_of({a}, {b}), {b})       | now x = {a}; let y = {b}; let z = list_of(x, y); let w = {b}; r = of(z, w)
L P A | r = list_of({a}, 1)[{b}]             | let x = list_of({a}, 1); let i = {b}; r = x[i]
L P A | r = count({a}, {b})                  | now x = {a}; let y = {b}; r = count(x, y)
L P A | r = count({a}, {b}) + {a}[0]         | now x = {a}; let y = {b}; let z = count(x, y); r = z + {a}[0]
L P A | r = of({a} if {b} > 1 else ys, 1)    | let y = {b}; if y > 1:; . r = of({a}, 1); else:; . r = of(ys, 1)
L P | r = {a}.len + {b}                      | let x = {a}.len; let y = {b}; r = x + y
L P | r = of({a}, two({b}, {a}.len))         | now x = {a}; let y = {b}; r = of(x, two(y, {a}.len))
L P A | r = two({a}[0], {b}) + {a}[0]        | let x = {a}[0]; let y = {b}; let z = two(x, y); r = z + {a}[0]
L P A | r = of([{a}[0], {b}, {a}[0]], 1)     | let x = {a}[0]; let y = {b}; let z = {a}[0]; r = of([x, y, z], 1)
A | r = four({a}, {b})                       | now x = {a}; let y = {b}; r = four(x, y)
A | r = part_of(Part.Many({a}, {b}))         | now x = {a}; let y = {b}; r = part_of(Part.Many(x, y))
A | r = doc_of(Doc(n: {b}, xs: [1], nums: {a}), 2)   | let y = {b}; r = doc_of(Doc(n: y, xs: [1], nums: {a}), 2)
L A E | r = put_in(edit {a}, {b})            | edit p = {a}; let y = {b}; r = put_in(edit p, y) || let y = {b}; r = put_in(edit {a}, y)
L | r = of(take(edit {a}), {b})              | var x = take(edit {a}); let y = {b}; r = of(x, y)
L | r = two({b}, take(edit {a}).len)         | let y = {b}; var x = take(edit {a}); r = two(y, x.len)
L | r = two({a}.remove(0), {b})              | let x = {a}.remove(0); let y = {b}; r = two(x, y)
L | r = {a}.remove({a}[0] % 2) + {b}         | let i = {a}[0] % 2; let x = {a}.remove(i); let y = {b}; r = x + y
L | r = {a}.add_in({b})                      | edit p = {a}; let k = {b}; r = p.add_in(k) || let k = {b}; r = {a}.add_in(k)
L | {a}.add({b})                             | let v = {b}; {a}.add(v)
L | {a}.add({a}[{b}])                        | read p = {a}; let i = {b}; let v = p[i]; {a}.add(v) || let i = {b}; let v = {a}[i]; {a}.add(v)
L | {a}.add({a}[0] + {b})                    | let x = {a}[0]; let y = {b}; {a}.add(x + y)
L | {a}.add_all([{b}, 2])                    | let y = {b}; {a}.add_all([y, 2])
L | {a}.add_many({a}[0] % 3, {b})            | let x = {a}[0] % 3; let y = {b}; {a}.add_many(x, y)
L | {a}.cut({b})                             | let y = {b}; {a}.cut(y)
L | {a} = [{a}[0], {b}]                      | let x = {a}[0]; let y = {b}; {a} = [x, y]
L | {a} = list_of({a}, {b})                  | now x = {a}; let y = {b}; {a} = list_of(x, y)
L | rows[{b}] = take(edit {a})               | var v = take(edit {a}); let i = {b}; rows[i] = take(edit v)
L P A | rows[{b}].add_all({a})               | now v = {a}; let i = {b}; rows[i].add_all(v)
L P | rows[{b}] = copy({a})                  | now v = {a}; let i = {b}; rows[i] = copy(v)
L P A | rows.add([{a}[0], {b}])              | let x = {a}[0]; let y = {b}; rows.add([x, y])
L P A | docs[{b}].xs.add({a}[0])             | let v = {a}[0]; let i = {b}; docs[i].xs.add(v)
A | docs[{b}].nums = {a}                     | now v = {a}; let i = {b}; docs[i].nums = v
A | {a} = four_of({a}, {b})                  | now x = {a}; let y = {b}; {a} = four_of(x, y)
L P A | arr[{b}] += {a}[0]                   | let v = {a}[0]; let i = {b}; arr[i] += v
L P A | ys[0..<2] = {a}[0..<{b}]             | read p = {a}; let k = {b}; ys[0..<2] = p[0..<k] || let k = {b}; ys[0..<2] = {a}[0..<k]
L A E | {a}[{b}] = 7                         | edit p = {a}; let i = {b}; p[i] = 7 || let i = {b}; {a}[i] = 7
L A E | {a}[{b}] += 5                        | edit p = {a}; let i = {b}; p[i] += 5 || let i = {b}; {a}[i] += 5
L A E | {a}[0] += {b}                        | let v = {b}; {a}[0] += v
L A E | {a}[{b}] = {a}[0]                    | let v = {a}[0]; edit p = {a}; let i = {b}; p[i] = v || let v = {a}[0]; let i = {b}; {a}[i] = v
L A E | {a}[{a}[0]] = {b}                    | let v = {b}; let i = {a}[0]; {a}[i] = v
L A E | {a}[0..<2] = [{b}, 3]                | let y = {b}; {a}[0..<2] = [y, 3]
D | r = doc_of({a}, {b})                     | now x = {a}; let y = {b}; r = doc_of(x, y)
D | r = 1 if {a} == Doc(n: {b}, xs: [1, 2, 1], nums: [1, 1, 2, 3]) else 0 | now x = {a}; let y = {b}; r = 1 if x == Doc(n: y, xs: [1, 2, 1], nums: [1, 1, 2, 3]) else 0
D | r = {a}.n + {b}                          | let x = {a}.n; let y = {b}; r = x + y
D | r = {a}.xs[{b}] + {a}.n                  | read p = {a}.xs; let i = {b}; let x = p[i]; r = x + {a}.n || let i = {b}; let x = {a}.xs[i]; r = x + {a}.n
D | {a}.n += {b} + {a}.n                     | let y = {b}; let v = y + {a}.n; {a}.n += v
D | {a}.xs.add({b})                          | let v = {b}; {a}.xs.add(v)
D | {a}.nums[{b}] = 5                        | edit p = {a}; let i = {b}; p.nums[i] = 5 || let i = {b}; {a}.nums[i] = 5
D | {a} = Doc(n: {b}, xs: [{a}.n, 2], nums: [{b}, 1, {a}.n, 0]) | let y = {b}; let x = {a}.n; let z = {b}; let w = {a}.n; {a} = Doc(n: y, xs: [x, 2], nums: [z, 1, w, 0])
D | docs[{b}] = copy({a})                    | now v = {a}; let i = {b}; docs[i] = copy(v)
D | r = doc_of(take(edit {a}), {b})          | var x = take(edit {a}); let y = {b}; r = doc_of(x, y)
D | r = doc_in(edit {a}, {b})                | edit p = {a}; let k = {b}; r = doc_in(edit p, k) || let k = {b}; r = doc_in(edit {a}, k)
C | r = two({a}, {b})                        | let x = {a}; let y = {b}; r = two(x, y)
C | xs[{a}] = {b}                            | let v = {b}; let i = {a}; xs[i] = v
C | r = of([{a}, {b}], 1)                    | let x = {a}; let y = {b}; r = of([x, y], 1)
C | rows[{a}].add({b})                       | let v = {b}; let i = {a}; rows[i].add(v)
C | r = rows[{a}][{b}]                       | let i = {a}; read p = rows[i]; let j = {b}; r = p[j] || let i = {a}; let j = {b}; r = rows[i][j]
C | r = of(rows[{a}], {b})                   | let i = {a}; now x = rows[i]; let y = {b}; r = of(x, y)
C | r = count(rows[{a}], {b})                | let i = {a}; now x = rows[i]; let y = {b}; r = count(x, y)
L P A | read p = {a}; r = two(p[0], {b}) + p[0]      | read p = {a}; let x = p[0]; let y = {b}; let z = two(x, y); r = z + p[0]
L P A | read p = {a}; r = of(p, {b})         | read p = {a}; now x = p; let y = {b}; r = of(x, y)
W | r = shared_add(shared arr, {a}, {b})     | now x = {a}; let y = {b}; r = shared_add(shared arr, x, y)
"""
WORDS = "n; xs[n]; xs[0]; arr[0]; arr[n]; rows[n][0]; docs[n].n; docs[0].nums[n]; d.n; d.xs[0]; d.nums[n]".split("; ")
GIVEN = {"W": [*WORDS, "xs.len", "rows[n].len"], "S": WORDS, "L": "xs; rows[n]; rows[0]; docs[n].xs; d.xs".split("; "), "A": "arr; docs[n].nums; d.nums".split("; "), "D": "d; docs[n]; docs[0]".split("; "),
         "E": "xs[0..<2]; xs[0..<n]; xs[n..<xs.len]; arr[0..<3]; arr[n..<4]; rows[n][0..<2]; docs[n].nums[0..<3]; d.xs[0..<n]".split("; ")}
GIVEN["P"] = [*GIVEN["E"], "(xs if n == 0 else ys)", "(rows[n] if m < 2 else xs)", "(xs if n < 2 else [])"]
CHANGES = """bump(edit n); bump(edit xs[0]); bump(edit xs[n]); bump(edit arr[0]); bump(edit rows[0][0]); bump(edit rows[n][0]); bump(edit docs[0].n); bump(edit docs[n].nums[0]); bump(edit d.n); bump(edit d.xs[0]);
grow(edit xs); less(edit xs); other(edit xs); flip(edit xs); flip(edit arr); grow(edit rows[0]); other(edit rows[n]); gone(edit rows); flip(edit rows[0]); fresh(edit d); fresh(edit docs[0]); fresh(edit docs[n]); flip(edit d.nums);
less(edit d.xs)""".replace("\n", " ").split("; ")
GIVEN["C"] = CHANGES
HEAD = """record Doc:
	n: u32
	xs: u32[+]
	nums: u32[4]
sum Part: None, Two(a, b: u32), Many(of: u32[4], k: u32)
fn bump(edit x: u32) -> u32:
	x = (x + 1) % 4
	return x
fn grow(edit xs: u32[+]) -> u32:
	xs.add(2)
	return xs.len % 4
fn less(edit xs: u32[+]) -> u32:
	if xs.len > 0: xs.cut(xs.len - 1)
	return xs.len % 4
fn other(edit xs: u32[+]) -> u32:
	xs = [3, 0, 1, 2, 2, 1]
	return 2
fn flip(edit xs: u32[]) -> u32:
	for i in 0..<xs.len: xs[i] = 3 - xs[i] % 4
	return xs[0] if xs.len > 0 else 1
fn gone(edit rows: u32[+][+]) -> u32:
	var x = rows.remove(0)
	rows.add(take(edit x))
	return rows[0].len % 4
fn fresh(edit d: Doc) -> u32:
	d = Doc(n: 2, xs: [1, 1], nums: [3, 2, 1, 0])
	return 1
fn two(a, b: u32) -> u32: return a *% 7 +% b
fn owt(b, a: u32) -> u32: return a *% 7 +% b
fn of(xs: u32[], k: u32) -> u32:
	var h = k
	for x in xs: h = h *% 31 +% x
	return h *% 31 +% xs.len
fn fo(k: u32, xs: u32[]) -> u32: return of(xs, k)
fn four(xs: u32[4], k: u32) -> u32: return of(xs, k)
fn doc_of(d: Doc, k: u32) -> u32: return of(d.xs, k) +% d.n *% 5 +% of(d.nums, 1)
fn part_of(p: Part) -> u32:
	match p:
		None: return 0
		Two(a, b): return a *% 7 +% b
		Many(of_, k): return of(of_, k)
fn mix(x, y: u32x4) -> u32: return x[0] *% 7 +% x[1] *% 5 +% x[2] *% 3 +% x[3] +% y[0] *% 11 +% y[3] *% 13
fn some(xs: T[], k: T) -> T: return xs[0] if xs.len > 1 else k
fn nth(xs: T[], k: u32) -> T: return xs[k]
fn four_of(xs: u32[4], k: u32) -> u32[4]: return [xs[0], k, xs[1], k]
fn list_of(xs: u32[], k: u32) -> u32[+]:
	var out: u32[+] = [k]
	out.add_all(xs)
	return out
fn put_in(edit xs: u32[], k: u32) -> u32:
	if xs.len > 0: xs[0] = k
	return xs.len
fn add_in(edit xs: u32[+], k: u32) -> u32:
	xs.add(k)
	return xs.len
fn doc_in(edit d: Doc, k: u32) -> u32:
	d.n = k
	return d.xs.len
fn next(edit n: u32, by_: u32) -> u32:
	n +%= by_
	return n
fn shared_add(shared xs: u32[], i, by_: u32) -> u32:
	var n = i % 4
	return xs[n % 4].add(next(edit n, by_)) +% n
fn seen(n, r: u32, xs: u32[], ys: u32[], arr: u32[4], rows: u32[+][+], docs: Doc[+], d: Doc) -> u32:
	var h = of(xs, r) *% 31 +% of(ys, n) *% 7 +% of(arr, 3)
	for row in rows: h = h *% 31 +% of(row, 4)
	for x in docs: h = h *% 31 +% doc_of(x, 5)
	return h *% 31 +% doc_of(d, 6)
"""
START = """	var n = m
	var xs: u32[+] = [1, 2, 3, 0]
	var ys: u32[+] = [2, 1, 1]
	var arr: u32[4] = [1, 3, 2, 1]
	var rows: u32[+][+] = [[1, 1, 1], [1, 2, 2, 0], [3, 2, 1], [0, 1]]
	var docs: Doc[+] = [Doc(n: 1, xs: [1, 2, 1], nums: [1, 1, 2, 3]), Doc(n: 2, xs: [2, 2, 3, 1], nums: [3, 1, 2, 0]), Doc(n: 3, xs: [0, 1], nums: [2, 2, 1, 1]), Doc(n: 0, xs: [3], nums: [0, 1, 2, 3])]
	var d = Doc(n: 1, xs: [1, 2, 2, 3], nums: [1, 2, 3, 1])
	var r: u32 = 0
"""
PREFIX = """#include <setjmp.h>
static jmp_buf out_;
#define STOPPED(code) _longjmp(out_, 1)
"""
DRIVER = """
int main(void) {
    u32 (*all[])(u32) = { ALL };
    for (u32 f = 0; f < sizeof all / sizeof *all; f++) for (u32 m = 0; m < 4; m++) { if (_setjmp(out_)) printf("stop "); else printf("%u ", all[f](m)); if (m == 3) printf("\\n"); }
}
"""


def rows():
    """Every line with all that can stand in it, and the ways to say it in steps."""
    out = []
    for row in ROWS.strip().split("\n"):
        kinds, line, steps = (x.strip() for x in row.split("|", 2))
        for kind in kinds.split():
            for a in GIVEN[kind]:
                for b in CHANGES:
                    put = lambda x: re.sub(r"\bnow (\w+) = ([^;]*)", lambda m: f"let {m[1]} = " + (m[2] if kind in "WA" or kind == "S" else f"copy({m[2]})"), x).replace("{a}", a).replace("{b}", b)
                    out.append((put(line), [put(x.strip()) for x in steps.split("||")]))
    return out


def text(line):
    return "".join(f"\t{'	' * x.startswith('. ')}{x[2:] if x.startswith('. ') else x}\n" for x in re.split(r"; ", line))


def one(job):
    """Builds these lines beside their steps, without what is refused, and calls both. Gives how many say the same, how many are refused, how many have no steps, and what differs."""
    plant, lines = job
    for whom, name, new in PLANTS[plant] if plant else ():
        setattr(whom, name, new)
    fns = {(k, w): x for k, (line, steps) in enumerate(lines) for w, x in enumerate([line, *steps])}
    with tempfile.TemporaryDirectory() as d:
        p, refused = Path(d, "x.lsr"), {}
        while fns:
            source, starts = HEAD, []
            for (k, w), x in fns.items():
                starts.append((source.count("\n") + 1, (k, w)))
                source += f"pub fn f{k}_{w}(m: u32) -> u32:\n{START}{text(x)}\treturn seen(n, r, xs, ys, arr, rows, docs, d)\n"
            p.write_text(source)
            g = Program(p)
            c = laws.library(g)
            bad = {max((s, f) for s, f in starts if s <= e.at & 65535)[1]: str(e.what) for e in g.errors}
            if not bad:
                break
            refused.update(bad)
            fns = {f: x for f, x in fns.items() if f not in bad}
        Path(d, "x.c").write_text(PREFIX + c + DRIVER.replace("ALL", ", ".join(f"DOOR(f{k}_{w})" for k, w in fns)))
        said = sp.run(["clang", "-w", "-O1", *NO_SLP, "-o", f"{d}/x", f"{d}/x.c"], capture_output=True, text=True)
        if said.returncode:
            return 0, 0, 0, [f"clang: {said.stderr[:1000]}"]
        ran = sp.run([f"{d}/x"], capture_output=True, text=True, timeout=300)
    got = dict(zip(fns, ran.stdout.split("\n")))
    wrong, same, none = [] if not ran.returncode else [f"ends with {ran.returncode}"], 0, 0
    for k, (line, steps) in enumerate(lines):
        want = next((got[k, w] for w in range(1, len(steps) + 1) if (k, w) in got), None)
        if (k, 0) in got and want is not None and got[k, 0] != want:
            wrong.append(f"{line}\n    gives {got[k, 0]}\n    steps {want}")
        same, none = same + ((k, 0) in got and want == got[k, 0]), none + ((k, 0) in got and want is None)
    return same, sum((k, 0) in refused for k in range(len(lines))), none, wrong


PLANTS = {
    "a place is looked up after what comes behind it in the line": [(body.Body, "looked_up", lambda self, p, mark: f"(&{p.c})"), (body.Body, "from_before", lambda *_: None)],
    "a word is read when it is used": [(body.Body, "settled", lambda self, c: True)],
    "nobody asks if something in the line changes a list that is used before": [(body.Body, "in_use", lambda *_: None)],
}


def all_of(lines, workers, plant=None, most=40):
    sums, wrong = [0] * 3, []
    with ProcessPoolExecutor(workers) as pool:
        for *n, bad in pool.map(one, [(plant, lines[i:i + most]) for i in range(0, len(lines), most)]):
            sums, wrong = [a + b for a, b in zip(sums, n)], wrong + bad
    return sums, wrong


def main():
    args = [int(a) for a in sys.argv[1:] if a[:2] != "--"]
    seed, many = args[0] if args else 1, args[1] if len(args) > 1 else 800
    lines = rows()
    random.Random(seed).shuffle(lines)
    if "--plant" in sys.argv:
        missed = 0
        for n in PLANTS:
            _, wrong = all_of(lines[:many], 6, n)
            print(f"{'found  ' if wrong else 'MISSED '}{n}: {len(wrong)} of {many} lines{': ' * bool(wrong)}{(wrong or [''])[0].split(chr(10))[0]}", flush=True)
            missed += not wrong
        return missed
    (same, refused, none), wrong = all_of(lines if "--all" in sys.argv else lines[:many], 6)
    print("\n".join(wrong[:20]))
    print(f"{len(lines) if '--all' in sys.argv else many} of {len(lines)} lines: {same} do what their steps do, {refused} are refused, {none} have no steps. {len(wrong)} are wrong")
    return 1 if wrong or not same else 0


if __name__ == "__main__":
    sys.exit(main())
