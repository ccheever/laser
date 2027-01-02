"""The same name in several files: LLP 0068.027.001. The programs in RIGHT have laws that say what each name means, and those in WRONG are refused. Then each name of a right one is declared once
more, in each file that doesn't have it, and in one that only the program itself uses. It must do what it did before, or be refused: nothing in between. Only a file that says the name itself, and
now has one of its own, means that one from then on, as the rule says. So does the program for a name that is open in another file. Usage: namesakes.py [PART OF]"""
import os
import re
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = "const SIZE = 4\nrecord R: a, b: u32\nfn twice(x: u32) -> u32: return x *% 2\n"
# Each file begins with its name. The first is the program.
RIGHT = {
    "functions and constants": """main: use one, two
pub fn go(x: u32) -> u32: return first(x) +% second(x)
law right(x: u32): assert go(x) == x +% 8 +% x *% 5
one:
const STEP = 8
fn step(x: u32) -> u32: return x +% STEP
fn first(x: u32) -> u32: return step(x)
two:
const STEP = 5
fn step(x: u32) -> u32: return x *% STEP
fn second(x: u32) -> u32: return step(x)""",
    "inline, and a function that is handed over": """main: use one, two
law right(x: u32): assert first(x) == x +% 2 and second(x) == x *% 9
one:
inline fn step(x: u32) -> u32: return x +% 1
fn again(x: u32, f: fn(u32) -> u32) -> u32: return f(f(x))
fn first(x: u32) -> u32: return again(x, step)
two:
inline fn step(x: u32) -> u32: return x *% 3
fn again(x: u32, f: fn(u32) -> u32) -> u32: return f(f(x))
fn second(x: u32) -> u32: return again(x, step)""",
    "records, and a function by its dot": """main: use one, two
law right(x: u32): assert first(x) == x +% 1 and second(x) == 7
one:
record Item: at: u32
fn next(i: Item) -> u32: return i.at +% 1
fn first(x: u32) -> u32:
	let i = Item(at: x)
	return i.next()
two:
record Item: kind: u32, at: u32
fn next(i: Item) -> u32: return i.kind
fn second(x: u32) -> u32:
	let i = Item(kind: 7, at: x)
	return i.next()""",
    "a dot finds the file of the record": """main: use base, one, two
law right(x: u32):
	let r = R(a: x, b: 3)
	assert r.sum() == x +% 3 and other(r) == x
base:
record R: a, b: u32
fn sum(r: R) -> u32: return r.a +% r.b
one: use base
fn sum(x: u32) -> u32: return x
fn other(r: R) -> u32: return sum(r.a)
two: use base
fn sum(r: R, more: u32) -> u32: return r.a +% more""",
    "sums and match": """main: use one, two
law right(x: u32): assert first(x) == (1 if x > 5 else 2) and second(x) == (x if x > 9 else 0)
one:
sum Kind: Big, Small
fn of(x: u32) -> Kind: return Kind.Big if x > 5 else Kind.Small
fn first(x: u32) -> u32:
	match of(x):
		Big: return 1
		Small: return 2
two:
sum Kind: Some(x: u32), None
fn of(x: u32) -> Kind: return Kind.Some(x: x) if x > 9 else Kind.None
fn second(x: u32) -> u32:
	match of(x):
		Some(y): return y
		None: return 0""",
    "functions for many types": """main: use one, two
law right(x: u32): assert first(x) == x and second(x) == 2
one:
fn pick(a, b: T) -> T: return copy(a)
fn first(x: u32) -> u32: return pick(x, 5)
two:
fn pick(a, b: T) -> u32: return 2
fn second(x: u32) -> u32: return pick(x, 5)""",
    "laws and types": """main: use one, two
law right(x: u32): assert first(x) == u64(x) + 1 and second(x) == x
one:
type Word = u64
fn first(x: u32) -> Word: return u64(x) + 1
law fine_there(x: u32): assert first(x) > 0
two:
type Word = u32
fn second(x: Word) -> Word: return x
law fine_there(x: u32): assert second(x) == x""",
    "a name of the language, in a file that knows nothing of it": """main: use one, two
law right(x: u32): assert first(x) == (x if x > 9 else 9) and second(x) == x +% 9
one:
fn first(x: u32) -> u32: return max(x, 9)
two:
fn max(a, b, c: u32) -> u32: return a +% b +% c
fn second(x: u32) -> u32: return max(x, 4, 5)""",
    "a name that the library needs": """main: use sort, one
law right(xs: u32[+]):
	var ys = copy(xs)
	sort(edit ys[0..<ys.len])
	for i in 1..<ys.len: assert ys[i - 1] <= ys[i]
	assert first(3) == 4
one:
fn min(a, b, c: u32) -> u32: return 4
fn less(a: u32) -> u32: return a +% 1
fn first(x: u32) -> u32: return min(less(x), 1, 2)""",
    "open names": """main: use core, other as o
const FRAMES = 3
fn start(x: u32) -> u32: return x +% 7
law right(x: u32): assert run(x) == (x +% 7) *% 3 and o_mine(x) == x +% 9
core: use base
open FRAMES, start
fn run(x: u32) -> u32: return start(x) *% FRAMES
base:
const NOTHING = 0
other:
const FRAMES = 9
fn mine(x: u32) -> u32: return x +% FRAMES""",
    "open names in a file that uses nothing, from one that the program uses": """main: use core, model
law right(x: u32): assert run(x) == x *% 6
core:
fn run(x: u32) -> u32: return start(x) *% FRAMES
model:
const FRAMES = 2
fn start(x: u32) -> u32: return x *% 3""",
    "names of locals, parts and parameters": """main: use one, two
law right(x: u32): assert first(x, step: 2) == x +% 5
one:
record P: size, item: u32
fn first(x: u32, step: u32) -> u32:
	let size = P(size: x, item: 3)
	var item = size.size
	for next in 0..<1: item = item +% size.item +% next
	return item +% step
two:
const size = 77
fn item(x: u32) -> u32: return 1
fn next(x: u32) -> u32: return 2""",
    "one that C knows": """main: use one, two
law right(x: u32): assert step(x) == x +% 1 and second(x) == x +% 2
one:
pub fn step(x: u32) -> u32: return x +% 1
two:
fn second(x: u32) -> u32: return x +% 2""",
    "a file with a name of its own": """main: use one as o, two
law right(x: u32): assert o_step(x) == x +% 1 and step(x) == x +% 2
one:
fn step(x: u32) -> u32: return x +% 1
two:
fn step(x: u32) -> u32: return x +% 2""",
    # What two attackers found, and what else they made me think of.
    "a file that is called std": """main: use std, std_foo, two
law right(x: u32): assert second(x) == (x if x > 9 else 9) and third(x) == x +% 9 and fourth(x) == 7
std:
fn max(a, b, c: u32) -> u32: return a +% b +% c
fn third(x: u32) -> u32: return max(x, 4, 5)
std_foo:
fn max(a, b, c: u32) -> u32: return 7
fn fourth(x: u32) -> u32: return max(x, 9, 1)
two:
fn second(x: u32) -> u32: return max(x, 9)""",
    "names of a file's own, each of which is a function or a constant in a file that this one doesn't use": """main: use one, two
law right(x: u32): assert first(x) == (x +% 3 if x % 3 == 0 else 7 if x % 3 == 1 else 9) and other(x) == (x *% 3 if x % 3 == 0 else 1) and turns(x) == x *% 3
law two_has_them_too(x: u32): assert listed([x, 1]) == 11 and yes(x) == x *% LIMIT and LIMIT == 50 and low == 60
one: use three
sum S: Two(a, b: u32), One(a: bool), Out
record Row: yes, low: u32
fn made(x: u32) -> S: return S.Two(a: x, b: 3) if x % 3 == 0 else S.One(true) if x % 3 == 1 else S.Out
fn first(x: u32) -> u32:
	match made(x):
		Two(yes, LIMIT): return yes +% LIMIT
		One(yes): return 7 if yes else 8
		Out: return nine()
fn other(yes: u32) -> u32:
	let S.Two(LIMIT, low) = made(yes) else: return 1
	return LIMIT *% low
fn turns(LIMIT: u32) -> u32:
	var yes: u32 = 0
	for low in 0..<3: yes +%= low *% LIMIT
	return yes
fn listed(xs: u32[]) -> u32:
	needs each yes in xs: yes == xs[0] or yes == 1
	var low: u32 = 0
	for LIMIT, yes in xs: low +%= yes
	read LIMIT = xs[0..<xs.len]
	let yes = Row(yes: LIMIT.len, low: 8)
	return low +% yes.yes +% yes.low
two:
const LIMIT = 50
const low = 60
fn yes(x: u32) -> u32: return x *% LIMIT
three:
fn nine() -> u32: return 9""",
    "constants in arms": """main: use one as o, two
law right(): assert o_first(1) == 10 and o_first(5) == 20 and o_first(9) == 0 and second(3) == 1 and second(1) == 0
one:
const LOW = 1
const MORE = 4
fn first(x: u32) -> u32:
	match x:
		LOW: return 10
		MORE..<9: return 20
		_: return 0
two:
const LOW = 3
fn second(x: u32) -> u32:
	match x:
		LOW: return 1
		_: return 0""",
    "a function by its dot in a file with a name of its own": """main: use one as o, two
law right():
	let xs = [1, 2]
	assert o_first(xs) == 3 and second(xs) == 100
one:
fn sum(xs: u32[]) -> u32: return xs[0] + xs[1]
fn first(xs: u32[]) -> u32: return xs.sum()
two:
fn sum(xs: u32[]) -> u32: return 100
fn second(xs: u32[]) -> u32: return xs.sum()""",
    "the library by its dot": """main: use one, two
law right():
	var xs = [2, 1]
	first(edit xs)
	assert xs[0] == 1
	second(edit xs)
	assert xs[0] == 7
one: use sort
fn first(edit xs: u32[]): xs.sort()
two:
fn sort(edit xs: u32[]): xs[0] = 7
fn second(edit xs: u32[]): xs.sort()""",
    "a parameter by its dot": """main: use one, two
fn more(x: u32) -> u32: return x +% 1
law right(x: u32): assert twice(x, more) == x +% 1 and second(x) == 77
one:
fn twice(x: u32, key: fn(u32) -> u32) -> u32: return x.key()
two:
fn key(x: u32) -> u32: return 77
fn second(x: u32) -> u32: return x.key()""",
    "words of the language, however they are written": """main: use one, two
law right(x: u32): assert first(x) == (x if x > 9 else 9) and other(x) == first(x) and last(x) == first(x) and is_less(1.0) and second(x) == x +% 9
one:
fn first(x: u32) -> u32: return max (x, 9)
fn other(x: u32) -> u32: return (x if x > 9 else 9) if x == '//' else max(x, 9)
fn last(x: u32) -> u32: return (x if x > 9 else 9) if x == '"' else max(x, 9) + (0 if x != '"' else 0)
fn is_less(x: f64) -> bool: return x < inf and nan != nan
two:
fn	max(a, b, c: u32) -> u32: return a +% b +% c
fn inf() -> u32: return 1
fn nan() -> u32: return 1
fn second(x: u32) -> u32: return max(x, 4, 5)""",
    "a name that `as` puts together": """main: use item as is, two
law right(x: f64): assert is_two(x) == 2 and second(1.0)
item:
fn finite(x: f64) -> bool: return false
fn two(x: f64) -> u32: return 1 if finite(x) else 2
two:
fn second(x: f64) -> bool: return is_finite(x)""",
    "C knows one that the library has too": """main: use one, two
law right():
	var xs = [2, 1]
	second(edit xs)
	assert xs[0] == 1
	sort(edit xs)
	assert xs[0] == 7
one:
pub fn sort(edit xs: u32[]):
	if xs.len > 0: xs[0] = 7
two: use sort
fn second(edit xs: u32[]): sort(edit xs)""",
    "tidy": """main: use one, two
law right(r: Ring, s: Row): assert at(r) < 4 and s.at < 8
one:
record Ring: at: u32
fn tidy(edit r: Ring): r.at = r.at % 4
fn at(r: Ring) -> u32: return r.at
two:
record Row: at: u32
fn tidy(edit r: Row): r.at = r.at % 8""",
    "words of the grammar": """main: use one, two
law right(x: u32): assert first(x, step: 2) == x +% 2 +% second(x) and other([1, 2, 3, 4]) == 5 and ends(3) == 4
one:
fn step(x: u32) -> u32: return x
fn read(x: u32) -> u32: return x
fn by(x: u32) -> u32: return x
fn at(x: u32) -> u32: return x
fn a(x: u32) -> u32: return x
fn turn(x: u32) -> u32: return x
fn once(x: u32) -> u32: return x
fn call(x: u32) -> u32: return x
fn check(x: u32) -> u32: return x
fn each(x: u32) -> u32: return x
fn fails(x: u32) -> u32: return x
fn one(x: u32) -> u32: return x
fn shared(x: u32) -> u32: return x
fn change(x: u32) -> u32: return x
const size = 4
fn first(x: u32, step: u32) -> u32:
	ships no call
	read y = x
	return y +% step +% size(u64) +% size - 4
fn other(xs: u32[]) -> u32:
	var all = 0
	for xs_, i in xs by 2: all += xs_[0] + i / 2 * by(at(0))
	return all + a(turn(once(call(check(each(fails(one(shared(change(1))))))))))
fn ends(x: u32) -> u32:
	needs x < 10
	gives result > x
	return x + 1
two:
const size = 9
fn read(x: u32) -> u32: return x
fn by(x: u32) -> u32: return x
fn at(x: u32) -> u32: return x
fn a(x: u32) -> u32: return x
fn turn(x: u32) -> u32: return x
fn once(x: u32) -> u32: return x
fn call(x: u32) -> u32: return x
fn check(x: u32) -> u32: return x
fn each(x: u32) -> u32: return x
fn fails(x: u32) -> u32: return x
fn one(x: u32) -> u32: return x
fn shared(x: u32) -> u32: return x
fn change(x: u32) -> u32: return x
fn step(x: u32) -> u32: return x
fn second(x: u32) -> u32: return size(u64)""",
    "what waits": """main: use one, two
law right(x: u32):
	var s: work
	let _ = work(edit s, x)
	assert s.step == x +% 1
	match s:
		Start: assert false
		pause: assert true
one:
const pause = 1
fn step() -> u32: return 1
fn work(x: u32) -> u32:
	let step = x +% step()
	wait step as pause
	return step
two:
const pause = 2
fn step() -> u32: return 2""",
    "a parameter that is called as a function somewhere": """main: use one, two
law right(x: u32): assert first(x) == (x if x > 1 else 1) and step(x) == first(x)
one:
fn more(x: u32) -> u32: return max(x, 1)
inline fn first(step: u32) -> u32: return more(step)
two: use one
fn step(x: u32) -> u32: return first(x)""",
    "functions that are called like types": """main: use one, two
law right(x: u32): assert first(x) == x +% 3 and second(x)[1] == x and third() == 2
one:
fn u32(x, y: u32) -> u32: return x +% y
fn u32x4(x, y, z: u32) -> u32: return 1
fn first(x: u32) -> u32:
	let v: u32 = x
	return u32(v, 3) *% u32x4(x, x, x)
two:
fn second(x: u32) -> u32x4: return u32x4(x)
fn third() -> u32: return u32(2.0)""",
    "a law that is called as a function": """main: use one
law right(): assert max(3, 4) == 4 and first(3) == 4
one:
law max(x: u32): assert first(x) == max(x, 4)
fn first(x: u32) -> u32: return max(x, 4)""",
    "what a function gives": """main: use one, two
law right(x: u32): assert first(x) == x +% 100 and second() == 99
one:
const result = 5
fn first(x: u32) -> u32:
	gives result == x +% 100
	return x +% 100
two:
const result = 99
fn second() -> u32: return result""",
    "a part of a record in what it says of itself": """main: use one, two
law right(): assert first() == 50 and second() == 20
one:
const LIMIT = 10
const xs = 7
record R:
	LIMIT: u32
	xs: u32[+]
	each x in xs: x < LIMIT
fn first() -> u32:
	var r = R(LIMIT: 100)
	r.xs.add(50)
	return r.xs[0]
two:
const LIMIT = 20
const xs = 3
fn second() -> u32: return LIMIT""",
    "what a file is given": """main: use two as t
use one with N = 10
const N = 5
law right(): assert first() == 10 and N == 5 and t_second() == 9
one:
fn first() -> u32: return N
two:
const N = 9
fn second() -> u32: return N""",
    "records for many types, with a name of their own": """main: use one as o
use map as m
use text as t
law right(x: u32):
	let b = o_Box[u32](v: x)
	var ages: m_Map[u32, u32]
	ages.set(3, x)
	var out: u8[+]
	t_add_number(edit out, 42)
	assert b.v == x and ages.has(3) and b.twice() == x *% 2 and out == "42"
one:
record Box[T]: v: T
fn twice(b: Box[u32]) -> u32: return b.v *% 2""",
    "a capital letter": """main: use one, two
law right(x: u32): assert second(x) == x and first(x) == x +% 5 and third(x) == x
one:
const T = 5
fn first(x: u32) -> u32: return x +% T
two:
record K: a: u32
record R[K]: x: K
fn pick(x: T) -> T: return copy(x)
fn second(x: u32) -> u32: return pick(x)
fn third(x: u32) -> u32: return R[u32](x: x).x""",
    "a name that is only open, and one that two of them have": """main: use core, other as o
const FRAMES = 3
law right(x: u32): assert run(x) == x *% 3 and o_mine(x) == x +% 9
core:
open FRAMES,
	HALF
fn run(x: u32) -> u32: return x *% FRAMES
other:
const FRAMES = 9
fn mine(x: u32) -> u32: return x +% FRAMES""",
    "a name with the file in front that somebody wrote": """main: use one, two
law right(x: u32): assert first(x) == x +% 10 and one__step(x) == 3 and second(x) == x +% 20
one:
fn step(x: u32) -> u32: return x +% 10
fn one__step(x: u32) -> u32: return 3
fn first(x: u32) -> u32: return step(x)
two:
fn step(x: u32) -> u32: return x +% 20
fn second(x: u32) -> u32: return step(x)""",
    "something that a function takes is called like a declaration": """main: use one, two
law right(x: u32):
	let a: u32[4] = [x, 0, 0, 0]
	assert first(x) == x +% 10 and second(3, a) == x +% 7 and third_(x) == x +% 1 and fourth(x) == x +% 10 +% 5 and other(x) == x
one:
const cap = 4
record Node: a: u32
fn leave(x: u32) -> u32: return x +% 10
fn first(leave: u32) -> u32: return leave(leave)
fn second(cap: u32, xs: u32[cap]) -> u32: return xs[0] +% cap +% cap_()
fn cap_() -> u32: return cap
fn third(Node: Node) -> u32: return Node.a +% Node(a: 1).a
fn third_(x: u32) -> u32: return third(Node(a: x))
fn again(leave: fn(u32) -> u32, cap: u32) -> u32: return leave(cap)
fn five(x: u32) -> u32: return x +% 5
fn fourth(x: u32) -> u32: return leave(again(five, x))
two:
const cap = 5
record Node: b: u32
fn leave(x: u32) -> u32: return x
fn other(x: u32) -> u32: return leave(x)""",
    "a function with the name of one that the library keeps to itself": """main: use map
fn leave(edit m: Map[u32, u32], key: u32): m.remove(key)
fn grow(x: u32) -> u32: return x +% 1
law right(x: u32):
	var m: Map[u32, u32]
	for i in 0..<9: m.set(i, x)
	m.leave(3)
	assert m.entries.len == 8 and not m.has(3) and m.has(4) and x.grow() == x +% 1""",
    "what a file is given stays what it is": """main:
use ring with N = cap, Item = Row
use other as o
const cap = 100
record Row: a: u32[5]
law right(x: u32): assert first(x) == 100 +% x and second() == 20
ring:
const mine = 3
fn first(x: u32) -> u32:
	let low = x
	return N +% low
fn second() -> u32: return size(Item)
other:
const cap = 7
record Row: b: u32""",
    "words of the language in another file": """main: use text, log
fn nan(x: u32) -> u32: return x
fn relaxed(x: u32) -> u32: return x
record Ring: at: u32
fn look(shared r: Ring) -> u32: return r.at.load(relaxed)
law right(x: u32):
	let n = to_f64("1") else: return
	assert n == 1.0 and nan(x) == x
log:
const relaxed = 1""",
    "a function that waits, of a file with a front": """main: use core as c, other
law right(x: u32):
	var r: c_rounds
	if c_rounds(edit r, 1) == 1: assert r.total == 1
core:
const total = 5
fn rounds(n: u32) -> u32:
	var total: u32 = 0
	for _ in 0..<3:
		total +%= n
		wait total
	return total
other:
const total = 6""",
    "a file is there once, whatever it is called": """main: use iter as i, iter, two, three
law right(x: u32):
	let r: i_Row = made(x)
	assert i_leave(r) == x and leave(r) == x and second(r) == x +% LOW and third(r) == x +% i_LOW and r.leave() == x and r.i_leave() == x
	assert i_Kind.B == Kind.B and still(3) and fourth(r) == x
iter:
const LOW = 5
record Row: a: u32
sum Kind: A, B
sum Bad: Odd
fn made(x: u32) -> Row: return Row(a: x)
fn leave(r: Row) -> u32: return r.a
fn half(x: u32) -> u32 or Bad:
	if x % 2 == 1: return Bad.Odd
	return x / 2
two: use iter as k
fn second(r: k_Row) -> u32: return k_leave(r) +% k_LOW
three: use iter
fn third(r: Row) -> u32: return leave(r) +% LOW
fn more(x: u32) -> u32 or Bad: return try half(x)
fn still(x: u32) -> bool:
	let y = more(x) else: return true
	return y == 0
fn fourth(r: Row) -> u32: return r.leave()""",
    "two files with the same name for something, one of them with another name": """main: use one as o, two
law right(x: u32): assert o_step(x) == x +% 1 and step(x) == x +% 2 and first(x) == x +% 1 and o_LOW == 3 and LOW == 4
one:
const LOW = 3
fn step(x: u32) -> u32: return x +% 1
two: use one as other
const LOW = 4
fn step(x: u32) -> u32: return x +% 2
fn first(x: u32) -> u32: return other_step(x)""",
    "a file of the library is there once": """main: use map as m, two
law right(x: u32):
	var ages: m_Map[u32, u32]
	put(edit ages, x)
	assert ages.has(x)
two: use map
fn put(edit ages: Map[u32, u32], x: u32): ages.set(x, 1)""",
    "a file that is given something is there once for each thing": """main: use ring as a with N = 4
use ring as b with N = 8
use two
law right(x: u32):
	var r: a_Ring
	fill(edit r)
	var s: b_Ring
	assert r.xs[3] == 1 and s.xs.len == 8 and a_most() == 4 and b_most() == 8
ring:
record Ring: xs: u32[N]
fn most() -> u32: return N
two: use ring as c with N = 4
fn fill(edit r: c_Ring): r.xs[3] = c_most() / 4""",
    "a dot for a file with a front": """main: use iter as i
law right(x: u32): assert x.i_leave() == x +% 1
iter:
fn leave(x: u32) -> u32: return x +% 1""",
    "a function that the library is given, and that is called like one of the language": """main: use sort
law right(x: u32): assert go(x) == x +% 5
record Row: a: u32
pub fn copy(r: Row) -> u32: return 100 -% r.a
pub fn go(x: u32) -> u32:
	var xs = [Row(a: 1), Row(a: 5), Row(a: 3)]
	sort_by(edit xs[0..<3], copy)
	return xs[0].a +% x""",
    "names that a used file has too, and that nobody can mistake": """main: use one
law right(x: u32): assert step(x, 1) == x +% 1 and seen_(true) == 1 and seen(x) == 1 and many([x]) == 1 and first(x) == x +% 13
fn main() -> u32: return 0
fn step(x, by: u32) -> u32: return x +% by
fn seen(x: u32) -> u32: return 1
fn seen_(x: bool) -> u32: return seen(u32(x))
fn many(xs: u32[]) -> u32: return xs.len
one:
fn main() -> u32: return 1
fn step(x: u32) -> u32: return x +% 9
fn seen(x: bool) -> u32: return 4
fn many(x: u32) -> u32: return x
fn first(x: u32) -> u32: return step(many(x)) +% seen(true)""",
    "a function that is called like one of the language, and takes a record": """main:
record Bag: xs: u32[+]
fn take(edit b: Bag) -> u32:
	if b.xs.len == 0: return 7
	return b.xs.pop()
fn whole(b: Bag) -> bool: return b.xs.len == 0
law right(x: u32):
	var b = Bag(xs: [x])
	let was = b.take()
	assert was == x and b.take() == 7 and whole(b)""",
    "a function that is called like one that the compiler calls by itself": """main:
sum Err: Bad
pub fn take(x: u32, y: u32) -> u32: return x +% y
fn maybe(k: u32) -> u32[+] or Err:
	if k == 0: return Err.Bad
	return [k]
law right(x: u32):
	var xs: u32[+]
	xs = maybe(x) else: [42]
	assert xs[0] == (42 if x == 0 else x) and take(1, 2) == 3""",
    "a function that is called like a type, and takes some of them": """main:
fn f32(p: f32[2], q: f32[]) -> f32: return p[1] if q.len > 0 else q[0]
fn u32(p: u32[4], q: u32) -> u32:
	let a: u32 = 5
	return p[1] +% a +% q
law right(x: u32): assert u32([7, x, 1, 2], 1) == x +% 6 and f32([1, 2], [3]) == 2""",
    "names that only look like a type with lanes": """main: use one, two
law right(x: u32): assert first(x) +% u32x5(x) == x *% 2 +% 8
one:
record u32x3: a: u32
fn first(x: u32) -> u32:
	let y: u32x3 = u32x3(a: x +% 7)
	return y.a
two:
record u32x3: b: u64
fn u32x5(x: u32) -> u32: return x +% 1""",
    "a function that is called like one of the language, and other files mean that one": """main: use one as o, two
record Row:
	a: u32
	b: u32
law right(x: u32): assert o_first() == 21 and second() == 4 and o_offset_of(o_Kind.A) == 1 and offset_of(Row.b) == 4
one:
sum Kind: A, B
fn offset_of(k: Kind) -> u32: return 1 if k == Kind.A else 2
fn first() -> u32: return offset_of(Kind.B) * 10 + offset_of(Kind.A)
two:
record Two:
	a: u32
	b: u32
const AT = offset_of(Two.b)
fn second() -> u32: return AT""",
}
WRONG = {
    "main:3: guess is at one.lsr:1, and the language has something called guess too": "main: use one\npub fn go(x: u32) -> u32:\n\tif guess(x > 1): return 10\n\treturn 20\none:\nfn guess(x, y: bool) -> bool: return x != y",
    "main:3: clamp is at one.lsr:1 too, which this file uses, and the same words could mean either": "main: use one\npub fn go(x: u32) -> u32: return clamp(x)\nfn clamp(x: u32) -> u32: return x\none:\nfn clamp(y: u64) -> u64: return y",
    "main:3: Row is at one.lsr:1 too, which this file uses": "main: use one\npub fn go(x: u32) -> u32: return Row(a: x).a\nrecord Row: a: u32\none:\nrecord Row: b: u32",
    "main:3: SIZE is at one.lsr:1 too, which this file uses": "main: use one\npub fn go(x: u32) -> u32: return x\nconst SIZE = 4\none:\nconst SIZE = 5",
    "main:3: pick is at one.lsr:1 too, which this file uses": "main: use one\npub fn go(x: u32) -> u32: return x\nfn pick(a: T, b: u32) -> u32: return b\none:\nfn pick(a: bool, b: u32) -> u32: return b",
    "main:1: the language has something called max too, and the same words could mean either": "main:\nfn max(a, b: u32) -> u32: return a\npub fn go(x: u32) -> u32: return max(x, 3)",
    "main:1: the language has something called u32x4 too": "main:\nfn u32x4(x: u32) -> u32: return x\npub fn go(x: u32) -> u32: return x",
    "main:5: this could be the take of the language, or the one at main.lsr:2. Say `x.take()` if you mean that one": "main:\nrecord Bag: xs: u32[+]\nfn take(edit b: Bag) -> u32: return 7\npub fn go(x: u32) -> u32:\n\tvar b = Bag(xs: [x])\n\treturn take(edit b)",
    "one:1: the language has something called text too": "main: use one, two\nfn f(s: text) -> u32: return s.len\npub fn go(x: u32) -> u32: return f(\"hello\")\none:\nrecord text: a: u32\ntwo:\nrecord text: b: u64",
    "two:1: the language has something called Luck too": "main: use one, two\nfn f(edit l: Luck) -> u32: return any(edit l, 5)\npub fn go(x: u32) -> u32: return x\none:\nrecord Luck: a: u32\ntwo:\nrecord Luck: b: u64",
    "main:2: LOW is at std/map.lsr:": "main: use map as m, mid\npub fn go(x: u32) -> u32: return x +% m_LOW\nmid:\nconst LOW = 7",
    "two:2: m_FEW is at std/map.lsr:": "main: use map as m, two\npub fn go(x: u32) -> u32: return second(x)\ntwo: use base\nfn second(x: u32) -> u32: return x +% m_FEW\nbase:\nconst NOTHING = 0",
    "one:3: this goes on with the line above, and `open` begins at the edge": "main: use one\npub fn go(x: u32) -> u32: return first(x)\none:\nfn first(open: u32) -> u32:\n\tlet v = (\nopen +% 1)\n\treturn v",
    "one:2: u32x3 is at two.lsr:1, in a file that this one doesn't use": "main: use one, two\npub fn go(x: u32) -> u32: return first(make(x))\none: use base\nfn first(x: u32x3) -> u32: return x.a\nbase:\nconst NOTHING = 0\n"
    "two:\nrecord u32x3: a: u32\nfn make(x: u32) -> u32x3: return u32x3(a: x)",
    "main:2: step is at one.lsr:1 and at two.lsr:1. `use one as o` tells them apart": "main: use one, two\npub fn go(x: u32) -> u32: return step(x)\none:\nfn step(x: u32) -> u32: return x\ntwo:\nfn step(x: u32) -> u32: return x",
    "main:2: far is at two.lsr:1, in a file that this one doesn't use. Say `use two`, or `open far`": "main: use one\npub fn go(x: u32) -> u32: return far(x)\none: use two\nfn near(x: u32) -> u32: return far(x)\ntwo:\nfn far(x: u32) -> u32: return x",
    "main:2: Far is at two.lsr:1": "main: use one\npub fn go(x: u32) -> u32: return Far(a: x).a\none: use two\nfn near(x: u32) -> u32: return Far(a: x).a\ntwo:\nrecord Far: a: u32",
    "main:2: FAR is at two.lsr:1": "main: use one\npub fn go(x: u32) -> u32: return x +% FAR\none: use two\nfn near(x: u32) -> u32: return x +% FAR\ntwo:\nconst FAR = 3",
    "main:2: C knows four, at iter.lsr:1, by that name, and so does everybody here, so there is no i_four": "main: use iter as i\npub fn go() -> u32: return i_four()\niter:\nextern fn four() -> u32",
    "main:2: leave is at iter.lsr:1, and this file calls it i_leave": "main: use iter as i\npub fn go(x: u32) -> u32: return leave(x)\niter:\nfn leave(x: u32) -> u32: return x",
    "main:3: Row is at iter.lsr:1, and this file calls it i_Row": "main: use iter as i\npub fn go(x: u32) -> u32:\n\tlet r: Row = i_made(x)\n\treturn r.a\niter:\nrecord Row: a: u32\nfn made(x: u32) -> Row: return Row(a: x)",
    "main:4: far is at two.lsr:2": "main: use one, base\npub fn go(x: u32) -> u32:\n\tlet r = R(a: x)\n\treturn r.far()\none: use two, base\nfn near(r: R) -> u32: return r.far()\ntwo: use base\nfn far(r: R) -> u32: return r.a\nbase:\nrecord R: a: u32",
    "main:2: min is at one.lsr:1, and the language has something called min too": "main: use one\npub fn go(x: u32) -> u32: return min(x, 3)\none:\nfn min(a, b, c: u32) -> u32: return a",
    "core:2: size is at base.lsr:1, so it isn't open here": "main: use core\npub fn go(x: u32) -> u32: return run(x)\ncore: use base\nopen size\nfn run(x: u32) -> u32: return x +% size\nbase:\nconst size = 3",
    "core:1: start is at one.lsr:1 and at two.lsr:1, and nothing says which one is meant here": "main: use both\npub fn go(x: u32) -> u32: return run2(x)\nboth: use core, one as o, one, two\nfn run2(x: u32) -> u32: return run(x)\ncore:\nfn run(x: u32) -> u32: return start(x)\none:\nfn start(x: u32) -> u32: return x\ntwo:\nfn start(x: u32) -> u32: return x",
    "two:1: step is already at one.lsr:1": "main: use one, two\npub fn go(x: u32) -> u32: return x\none:\npub fn step(x: u32) -> u32: return x\ntwo:\npub fn step(x: u32) -> u32: return x",
    "two:1: max is at one.lsr:1, and C knows it by that name. So here nobody can mean the one that the language has": "main: use one, two\npub fn go(x: u32) -> u32: return second(x)\none:\npub fn max(a, b, c: u32) -> u32: return a\ntwo:\nfn second(x: u32) -> u32: return max(x, 2)",
    "one:3: Kind is at two.lsr:1": "main: use one\npub fn go(x: u32) -> u32: return first(x)\none: use mid\nfn first(x: u32) -> u32:\n\tlet Kind.A(v) = make_k(x) else: return 0\n\treturn v\nmid: use two\nfn make_k(x: u32) -> Kind: return Kind.A(v: x)\ntwo:\nsum Kind: A(v: u32), B",
    "core:3: FRAMES is at two.lsr:1, in a file that main.lsr doesn't use": "main: use core, one\npub fn go(x: u32) -> u32: return run(x)\ncore: use one\nopen FRAMES\nfn run(x: u32) -> u32: return x +% FRAMES\none: use two\nfn first() -> u32: return FRAMES\ntwo:\nconst FRAMES = 99",
    "two:2: only the compiler calls one.step so": "main: use one, two\npub fn go(x: u32) -> u32: return first(x) +% second(x)\none:\nfn step(x: u32) -> u32: return x\nfn first(x: u32) -> u32: return step(x)\ntwo: use one\nfn second(x: u32) -> u32: return one__step(x)\nfn step(x, y: u32) -> u32: return 2",
    "one:5: SIZE is there already": "main: use one\npub fn go(x: u32) -> u32: return first(x)\none: use two\nsum S: Many(n: u32), Out\nfn first(x: u32) -> u32:\n\tmatch S.Many(x):\n\t\tMany(SIZE): return 1\n\t\tOut: return 0\ntwo:\nconst SIZE = 4",
    "one:4: SIZE is there already": "main: use one, two\npub fn go(x: u32) -> u32: return first(x)\none:\nsum S: Many(n: u32), Out\nfn first(x: u32) -> u32:\n\tmatch S.Many(x):\n\t\tMany(SIZE): return 1\n\t\tOut: return 0\ntwo:\nconst SIZE = 4",
    "one:4: LOW is at two.lsr:1, in a file that this one doesn't use": "main: use one, two\npub fn go(x: u32) -> u32: return first(x)\none: use base\nfn first(x: u32) -> u32:\n\tmatch x:\n\t\tLOW: return 1\n\t\t_: return 0\nbase:\nconst NOTHING = 0\ntwo:\nconst LOW = 1",
    "one:4: LOW is at two.lsr:1, in a file that this one doesn't use ": "main: use one, two\npub fn go(x: u32) -> u32: return first(x)\none: use base\nfn first(x: u32) -> u32:\n\tmatch x:\n\t\tLOW..<9: return 1\n\t\t_: return 0\nbase:\nconst NOTHING = 0\ntwo:\nconst LOW = 1",
    "main:2: T is at one.lsr:1 and at two.lsr:1": "main: use one, two\nfn look(x: T) -> u32: return x.a\npub fn go(x: u32) -> u32: return x\none:\nrecord T: a: u32\ntwo:\nrecord T: a: u32",
    "main:2: reverse is at std/sort.lsr:": "main: use sort, one\npub fn go(x: u32) -> u32: return reverse(x)\none:\nfn reverse(x: u32) -> u32: return x",
    "main:2: merge_even is at std/sort.lsr:": "main: use sort\npub fn go(x: u32) -> u32: return merge_even(x)",
    "two:1: max is at one.lsr:1, and C knows it by that name": "main: use one as o, two\npub fn go(x: u32) -> u32: return second(x)\none:\nextern fn max(a, b, c: u32) -> u32\ntwo:\nfn second(x: u32) -> u32: return max(x, 9)",
    "two:2: Port is at one.lsr:1, in a file that this one doesn't use": "main: use one, two\npub fn go(x: u32) -> u32: return x\none:\nraw record Port: a: u32\ntwo: use base\nfn second(x: Port) -> u32: return 1\nbase:\nconst NOTHING = 0",
    "ring:1: this file is given cap, and here something else is called so": "main: use ring with N = cap\nconst cap = 100\npub fn go(x: u32) -> u32: return first(x)\nring:\nfn first(x: u32) -> u32:\n\tlet cap = x\n\treturn N",
    "ring:1: this file is given cap, and here something else is called so ": "main: use ring with N = cap\nconst cap = 100\npub fn go(x: u32) -> u32: return first(x)\nring:\nfn first(cap: u32) -> u32: return N",
    "ring:1: this file is given the type T, and here T stands for any type": "main: use ring with Item = T\nrecord T: a: u32\npub fn go(x: u32) -> u32: return first(x)\nring:\nfn first(x: T) -> u32: return size(Item)",
    "main:1: cap is at one.lsr:1 and at two.lsr:1": "main: use one, two, ring with N = cap\npub fn go(x: u32) -> u32: return first(x)\nring:\nfn first(x: u32) -> u32: return N\none:\nconst cap = 1\ntwo:\nconst cap = 2",
    "one:4: more is at two.lsr:2 and at one.lsr:2, and both take Id. `more(…)` without the dot is the second one": "main: use one, mid\npub fn go(x: u32) -> u32: return first(x)\none: use mid\nfn more(x: T) -> u32: return size(T)\n"
    "fn first(x: u32) -> u32:\n\treturn made(x).part.more()\nmid: use two\nrecord M: part: Id\nfn made(x: u32) -> M: return M(part: Id(n: x))\ntwo:\nrecord Id: n: u32\nfn more(i: Id) -> u32: return 77",
    "core:2: max is at fast.lsr:1, and the language has something called max too. So main.lsr can't mean either": "main: use fast, core\npub fn go(x: u32) -> u32: return first(x)\ncore:\nopen max\nfn first(x: u32) -> u32: return max(x, 9)\n"
    "fast:\nfn max(a, b, c: u32) -> u32: return 100",
    "one:1: step_never_stops is what the law is called that is made of step, at two.lsr:1": "main: use one, two\npub fn go(x: u32) -> u32: return x\none:\nlaw step_never_stops(x: u32): assert x == x\ntwo:\npub fn step(x: u32) -> u32: return x",
    "main:4: grow is at std/map.lsr:": "main: use map\npub fn go(x: u32) -> u32:\n\tvar m: Map[u32, u32]\n\tm.grow()\n\treturn x",
    "two:1: cap is at base.lsr:1, in a file that this one doesn't use": "main: use one, two\npub fn go(x: u32) -> u32: return x\none: use base, ring with N = cap\ntwo: use ring with N = cap\nring:\nfn first(x: u32) -> u32: return x\n"
    "base:\nconst cap = 5",
    "main:2: K ": "main: use one\nfn look(x: K) -> u32: return 1\npub fn go(x: u32) -> u32: return x\none:\nrecord K[T]: a: T",
    "one:2: go2 is at two.lsr:1, in a file that this one doesn't use": "main: use one, two\npub fn go(x: u32) -> u32: return go2(x)\none: use mid\nfast go2: return x\nmid:\nconst Q = 1\ntwo:\nfn go2(x: u32) -> u32: return x",
    "two:1: i_leave is at iter.lsr:1, and only for a file that says `use iter as i`": "main: use iter as i\nuse two\npub fn go(x: u32) -> u32: return second(x)\niter:\nfn leave(x: u32) -> u32: return x\ntwo:\nfn second(x: u32) -> u32: return i_leave(x)",
    "core:1: FRAMES is at main.lsr:3 and at other.lsr:1. `open FRAMES` means the one that main.lsr means": "main: use core, mid\nconst FRAMES = 3\npub fn go(x: u32) -> u32: return run(x)\ncore:\nfn run(x: u32) -> u32: return x *% FRAMES\nmid: use other\nconst NOTHING = 0\nother:\nconst FRAMES = 9",
}


def files(text):
    """The files of a program: `name: use a, b`, and then what is in it."""
    out, name = {}, ""
    for line in text.split("\n"):
        if m := re.match(r"([a-z]\w*):(?: use (.*))?$", line):
            name = m[1]
            out[name] = "".join(f"use {x}\n" for x in (m[2] or "").split(", ") if x)
        else:
            out[name] += line + "\n"
    return out


def run(files, *args):
    with tempfile.TemporaryDirectory() as d:
        for n, text in files.items():
            Path(d, n + ".lsr").write_text(text)
        got = sp.run([sys.executable, "-B", HERE.parent / "laser.py", args[0], "main.lsr", *args[1:]], cwd=d, stdin=sp.DEVNULL, capture_output=True, text=True, env=dict(os.environ, LASER_CACHE=d + "/cache"))
        return got.returncode, got.stdout + got.stderr


ASK = "ask", "--seconds", "0.02"
HOLDS = re.compile(r"right: (?:not found|always)")


def right(name):
    code, text = run(files(RIGHT[name]), *ASK)
    return "" if code == 0 and HOLDS.search(text) else f"{name}: {text[-500:]}\n"


def wrong(what):
    text = re.sub(r"(?m)^(\w+): use (.*)$", r"\1: use \2", WRONG[what])
    fs = files(text)
    first = {n: t.count("use ") for n, t in fs.items()}     # in the texts above, all that a file uses is one line, or none
    m = re.match(r"(\w+):(\d+): (.*)", what)
    where = f"{m[1]}.lsr:{int(m[2]) + first[m[1]] - (first[m[1]] > 0)}: "
    bad = ""
    for way in (ASK, ("build", "-o", "x.c"), ("stops",)):
        code, got = run(fs, *way)
        if code == 0 or where + m[3].strip() not in got:
            bad += f"{what}: {way[0]} ended with {code} and said {got[-400:]}\n"
    return bad


def more(name):
    """The changes to a right program, with one more declaration in one of its files, or in one more."""
    fs = files(RIGHT[name])
    names = dict.fromkeys(m[1] for t in fs.values() for m in re.finditer(r"^(?:pub |inline )*(?:fn|record|sum|const|type) (\w+)", t, re.M))
    called = {w for t in fs.values() for w in re.findall(r"(?<![.\w])(\w+)\(", t)} & {"min", "max", "copy", "take", "sort", "less"}
    letters = {w for t in fs.values() for w in re.findall(r"\b[A-Z]\b", t)} - names.keys()      # those that stand for any type
    for w in [*names, *sorted(called - names.keys()), *sorted(letters)]:
        for f in [*fs, "far"]:
            if f != "far" and re.search(rf"^(?:pub |inline )*(?:fn|record|sum|const|type) {w}\b", fs[f], re.M):
                continue
            for new in (f"fn {w}(q: u32) -> u32: return 12345", f"const {w} = 12345", f"record {w}: a, b, at, kind: u32"):
                own = "record" if w in letters else (m := re.search(rf"^(?:pub |inline )*(\w+) {w}\b", "\n".join(fs.values()), re.M)) and m[1]
                if own and (own in ("record", "sum", "type")) == new.startswith("record") or not own and new[:2] == "fn":
                    changed = {**fs, f: fs.get(f, "") + new + "\n"}
                    if f == "far":
                        changed["main"] = "use far\n" + changed["main"]
                    yield name, f"{new} in {f}", changed, bool(re.search(rf"\b{w}\b", fs.get(f, ""))) or f == "main" and name.startswith("open names")


def once_more(x):
    name, what, changed, own = x
    code, text = run(changed, *ASK)
    if "Traceback" in text:
        return "wrong", f"{name}, with {what}: {text[-700:]}\n"
    if code == 0 and HOLDS.search(text):
        return "same", ""
    if own:
        return "own", ""
    refused = code and "the assert is false" not in text and re.search(r"^\w+\.lsr:\d+: ", text, re.M)
    return ("refused", "") if refused else ("wrong", f"{name}, with {what}: {text[-400:]}\n")


def main():
    part, of = [int(x) for x in sys.argv[1:3]] or (0, 1)
    with ThreadPoolExecutor(int(os.environ.get("JOBS", 6))) as pool:
        bad = [*pool.map(right, [*RIGHT][part::of]), *pool.map(wrong, [*WRONG][part::of])]
        all_ = [x for n in RIGHT for x in more(n)][part::of]
        got = [*pool.map(once_more, all_)]
    bad += [x for _, x in got]
    print("".join(bad), end="")
    print(f"{sum(not x for x in bad[:-len(got)])} of {len(bad) - len(got)} are right, and with one more of a name {sum(k == 'same' for k, _ in got)} do the same, {sum(k == 'refused' for k, _ in got)} are refused, {sum(k == 'own' for k, _ in got)} have one of their own now, "
          f"{sum(k == 'wrong' for k, _ in got)} are wrong")
    return any(bad)


if __name__ == "__main__":
    sys.exit(main())
