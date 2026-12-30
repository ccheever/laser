"""A refusal says the line to write. LLP 0068.040.001 has the test: each line of `one/aims/forms` that is refused, and beside it the same program as it should be. The message has the repaired line,
or the part of it that changes, and the repaired program builds.

A program is written once, for both: `-` is a line of the wrong one, `+` one of the right one, and all others are in both. Behind `//!` stands what a message for this line has to say, with ` … ` between
parts of it. No other line may get a message. What is said between backticks has to stand in the right program and not in the wrong one, or this would test nothing."""
import re, subprocess as sp, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

TOOL = Path(__file__).resolve().parent.parent / "laser.py"
sys.path.insert(0, str(TOOL.parent))
import habit_rows, habits, laser
from laws import look_at_all
from program import Program

FORMS = r"""
amp_amp
-pub fn f(x, y: bool) -> bool: return x && y  //! `return x and y`
+pub fn f(x, y: bool) -> bool: return x and y

assert_msg
 pub fn f(x: u32) -> u32:
-	assert x > 0, "zero"  //! `assert x > 0  // zero`
+	assert x > 0  // zero
 	return x

case_without_sum
 sum Command: Go, Wrong(why: u32)
-fn g(x: u32) -> Command: return Wrong(why: x)  //! `Command.Wrong(why: x)`
+fn g(x: u32) -> Command: return Command.Wrong(why: x)
 pub fn f(x: u32) -> u32:
 	match g(x):
 		Go: return 0
 		Wrong(why): return why

cast_as
-pub fn f(x: u64) -> u32: return x as u32  //! u64 … u32(x) … `u32(x & 0xffffffff)`
+pub fn f(x: u64) -> u32: return u32(x & 0xffffffff)

char_cmp
 pub fn f(x: u8[]) -> u32:
-	if x.len > 0 and x[0] == "a": return 1  //! `x[0] == 'a'`
+	if x.len > 0 and x[0] == 'a': return 1
 	return 0

const_in_fn
 pub fn f(x: u32) -> u32:
-	const A = 4  //! `let A = 4`
+	let A = 4
 	return x & A

docstring
 // ok
 pub fn f(x: u32) -> u32:
-	/* a comment */  //! `// a comment`
+	// a comment
 	return x

elif
 pub fn f(x: u32) -> u32:
 	if x > 3: return 1
-	elif x > 2: return 2  //! `else if x > 2: return 2`
+	else if x > 2: return 2
 	return 0

for_rev
 pub fn f(x: u32[]) -> u32:
 	var s: u32 = 0
-	for i in x.len>..0: s +%= x[i]  //! `for k in 0..<x.len:` … `let i = x.len - 1 - k`
+	for k in 0..<x.len:
+		let i = x.len - 1 - k
+		s +%= x[i]
 	return s

if_else_one_line
 pub fn f(x: u32) -> u32:
 	var y: u32 = 0
-	if x > 3: y = 1 else: y = 2  //! `if x > 3: y = 1` … `else: y = 2`
+	if x > 3: y = 1
+	else: y = 2
 	return y

inc
 pub fn f(x: u32) -> u32:
 	var i = x
-	i++  //! `i += 1`
+	i += 1
 	return i

len_call
-pub fn f(x: u8[]) -> u32: return len(x)  //! no function len … `x.len`
+pub fn f(x: u8[]) -> u32: return x.len

let_else_value
-fn g(x: u32) -> u32 or fail:  //! `sum Fault: Missing` … `u32 or Fault` … `return Fault.Missing`
-	if x == 0: fail
+sum Fault: Missing
+fn g(x: u32) -> u32 or Fault:
+	if x == 0: return Fault.Missing
 	return x
 pub fn f(x: u32) -> u32:
 	let y = g(x) else: 7
 	return y

loop_word
 pub fn f(x: u32) -> u32:
-	loop:  //! `while true:`
+	while true:
 		return x

match_arrow
 sum K: A, B
 pub fn f(x: u32) -> u32:
 	let k = K.A if x == 0 else K.B
-	return match k:  //! `match k:` … `A: return 1`
-		A: 1
-		B: 2
+	match k:
+		A: return 1
+		B: return 2

min_method
-pub fn f(x, y: u32) -> u32: return x.min(y)  //! `min(x, y)`
+pub fn f(x, y: u32) -> u32: return min(x, y)

name_reused
 pub fn f(x: u32) -> u32:
 	let y = x
 	if x > 3:
-		let y = 4  //! y is already … `let y2 = 4`
-		return y
+		let y2 = 4
+		return y2
 	return y

not_op
-pub fn f(x: bool) -> bool: return !x  //! `return not x`
+pub fn f(x: bool) -> bool: return not x

print
 pub fn f(x: u32) -> u32:
-	print(x)  //! no function print … `note x`
+	note x
 	return x

push
 pub fn f(x: u32) -> u32:
 	var xs: u32[+]
-	xs.push(x)  //! no push … `xs.add(x)`
+	xs.add(x)
 	return xs.len

range_eq
 pub fn f(x: u32) -> u32:
 	var s: u32 = 0
-	for i in 0..x: s +%= i  //! `for i in 0..<x: s +%= i`
+	for i in 0..<x: s +%= i
 	return s

record_missing_field
 record P:
 	a, b: u32
 pub fn f(x: u32) -> u32:
-	let p = P(a: x)  //! also needs b … `P(a: x, b: 0)`
+	let p = P(a: x, b: 0)
 	return p.a +% p.b

semicolon
 pub fn f(x: u32) -> u32:
-	let y = x; return y  //! `let y = x` … `return y`
+	let y = x
+	return y

shift_add
-pub fn f(x: u32) -> u32: return x << 1 + 2  //! `x << (1 + 2)`
+pub fn f(x: u32) -> u32: return x << (1 + 2)

slice_to
-pub fn f(x: u32[]) -> u32: return x[1..].len  //! `return x[1..<x.len].len`
+pub fn f(x: u32[]) -> u32: return x[1..<x.len].len

spaces
 pub fn f(x: u32) -> u32:
-    return x  //! one tab … `	return x`
+	return x

string_let
 pub fn f(x: u32) -> u32:
-	let s = "abc"  //! `read s = "abc"`
+	read s = "abc"
 	return s.len

struct_word
-struct P:  //! `record P:`
+record P:
 	a: u32
 pub fn f(x: u32) -> u32: return x

tuple
-fn g(x: u32) -> (u32, u32): return (x, x)  //! `record Both: a, b: u32` … `fn g(x: u32) -> Both: return Both(a: x, b: x)`
+record Both: a, b: u32
+fn g(x: u32) -> Both: return Both(a: x, b: x)
 pub fn f(x: u32) -> u32:
-	let (a, b) = g(x)  //! `let p = g(x)` … `let a = p.a` … `let b = p.b`
+	let p = g(x)
+	let a = p.a
+	let b = p.b
 	return a +% b

two_cases_with_parts
 sum K: A(n: u32), B(n: u32), C
 fn g(k: K) -> u32:
 	match k:
-		A(n), B(n): return n  //! `A(n): return n` … `B(n): return n`
+		A(n): return n
+		B(n): return n
 		C: return 0
 pub fn f(x: u32) -> u32: return g(K.A(n: x))

underscore_field
 record P:
 	a: u32
 	_: u32
 pub fn f(x: u32) -> u32:
-	let p = P(a: x, _: 0)  //! leave it out … `let p = P(a: x)`
+	let p = P(a: x)
 	return p.a

vector_as_array
 pub fn f(x: u8) -> u8:
 	let v = u8x16(x)
-	let a = v as u8[16]  //! `var a: u8[16]` … `a[0..+16] = v`
+	var a: u8[16]
+	a[0..+16] = v
 	return a[3]

while_let
 pub fn f(x: u32) -> u32:
 	var xs: u32[+]
 	xs.add(x)
 	var s: u32 = 0
-	while let y = xs.pop(): s +%= y  //! `while true:` … `let y = xs.pop() else: break` … `s +%= y`
+	while true:
+		let y = xs.pop() else: break
+		s +%= y
 	return s
"""
MORE = r"""
a piece from the first one on
-pub fn f(xs: u32[]) -> u32: return xs[..<4].len  //! `return xs[0..<4].len`
+pub fn f(xs: u32[]) -> u32: return xs[0..<4].len

a map
 use map
 pub fn f(x, y: u32) -> u32:
 	var m: Map[u32, u32]
-	m[x] = y  //! no elements … `m.set(x, y)`
-	return m[x]  //! no elements … `m.get_or(x, 0)`
+	m.set(x, y)
+	return m.get_or(x, 0)

the size of a sum
 sum K: A, B(n: u32)
 record R: k: K
-pub fn f() -> u32: return u32(size_of(K))  //! no function size_of … K is a sum, and a sum has no size
-pub fn g() -> u32: return u32(size(K))  //! K is a sum, and a sum has no size
-pub fn h() -> u32: return u32(size(R))  //! R has k, which is a sum, and a sum has no size
-pub fn i() -> u32: return u32(sizeof(u32))  //! no function sizeof … `size(u32)`
+pub fn i() -> u32: return u32(size(u32))

what cannot be read hides nothing else
-struct P:  //! `record P:`
+record P:
 	a: u32
-const LOW = 4 $  //! cannot read
+const LOW = 4
 fn g(p: P) -> u32: return p.a & LOW
 fn h(p: P) -> u32:
-	let a = p.a $ 3  //! cannot read
+	let a = p.a % 3
 	return a
 pub fn f(xs: u8[]) -> u32:
-	let p = P(a: 1);  //! `let p = P(a: 1)`
+	let p = P(a: 1)
-	if len(xs) > 3 or xs[0].max(3) == 5:  //! no function len … `xs.len`  //! `max(xs[0], 3)`
+	if xs.len > 3 or max(xs[0], 3) == 5:
-		return "a"  //! wanted u32, found u8[] … `'a'`
+		return 'a'
-	return g(p) + h(p) + true  //! u32 and bool do not go together
+	return g(p) + h(p)

without its file nobody knows these names, and that is no news
-uses text  //! expected a declaration, found 'uses'
+use text
 fn f(edit out: u8[+], x: u32): out.add_number(x)
-fn g(x: u32) -> u32: return x + true  //! u32 and bool do not go together
+fn g(x: u32) -> u32: return x + 1
"""

# One habit in each line, and behind `~>` what to write for it. Behind `~~` stands a part of the message where nobody can say how the line should be. ` ¦ ` ends a line, and what begins at the edge
# is a declaration.
SMALL = r"""
	for j in y>..0: z += j  ~>  	for k2 in 0..<y: ¦ 		let j = y - 1 - k2 ¦ 		z += j
	for (int j = 0; j < y; j++) { ¦ 		z += j ¦ 	}  ~>  	for j in 0..<y: ¦ 		z += j
	z = if ok { 1 } else { 2 }  ~>  	z = 1 if ok else 2
fn h(x: u32) -> u32 => x + 1  ~>  fn h(x: u32) -> u32: return x + 1
	grow!(edit z)  ~>  	grow(edit z)
	let v = ok == !ok  ~>  	let v = ok == (not ok)
	if x === y: z = 1  ~>  	if x == y: z = 1
	if x !== y: z = 1  ~>  	if x != y: z = 1
	if !ok: z = 1  ~>  	if not ok: z = 1
	if ok && x > 1: z = 1  ~>  	if ok and x > 1: z = 1
	if ok || x > 1: z = 1  ~>  	if ok or x > 1: z = 1
	match k: ¦ 		A(n) => z = n, ¦ 		_: pass  ~>  	match k: ¦ 		A(n): z = n ¦ 		_: pass
	z = total(xs[..])  ~>  	z = total(xs)
	z = total(xs[1..])  ~>  	z = total(xs[1..<xs.len])
	z = total(xs[..<4])  ~>  	z = total(xs[0..<4])
	for j in 0..=y: z += j  ~>  	for j in 0..<y + 1: z += j
	for j in 0..y: z += j  ~>  	for j in 0..<y: z += j
	z = u32::MAX  ~>  	z = 0xffffffff
	z = x >>> 2  ~>  	z = x >> 2
	out[z++] = x  ~>  	out[z] = x ¦ 	z += 1
	out[++z] = x  ~>  	z += 1 ¦ 	out[z] = x
	while i++ < x: pass  ~~  there is no `++`, so what counts has a line of its own, `i += 1`
	match x: ¦ 		1..=5: z = 1 ¦ 		_: pass  ~>  	match x: ¦ 		1..<6: z = 1 ¦ 		_: pass
	match text[0]: ¦ 		'0'..='9': z = 1 ¦ 		_: pass  ~>  	match text[0]: ¦ 		'0'..+10: z = 1 ¦ 		_: pass
	let v = K::C  ~>  	let v = K.C
	let v = P { a: x, b: y }  ~>  	let v = P(a: x, b: y)
	if ok { ¦ 		z = 1 ¦ 	} else { ¦ 		z = 2 ¦ 	}  ~>  	if ok: ¦ 		z = 1 ¦ 	else: ¦ 		z = 2
fn h(x: u32) {}  ~>  fn h(x: u32): pass
	if ok { z = 1 }  ~>  	if ok: z = 1
	z = 1;  ~>  	z = 1
	if ok: z = 1; i = 2  ~>  	if ok: ¦ 		z = 1 ¦ 		i = 2
	z = 1; i = 2  ~>  	z = 1 ¦ 	i = 2
	# all of it  ~>  	// all of it
	z = 1  # one  ~>  	z = 1  // one
    z = 1  ~>  	z = 1
fn h(x: u32): ¦ 	// later  ~>  fn h(x: u32): pass ¦ 	// later
	if ok: z = 1 ¦ 	elif x > 1: z = 2  ~>  	if ok: z = 1 ¦ 	else if x > 1: z = 2
	loop: ¦ 		break  ~>  	while true: ¦ 		break
	do { ¦ 		i += 1 ¦ 	} while (i < x)  ~>  	while true: ¦ 		i += 1 ¦ 		if not (i < x): break
	outer: for v in xs: ¦ 		pass  ~~  a loop has no name, and `break` leaves the one around it
	for v in xs: ¦ 		break outer  ~~  a loop has no name, and `break` leaves the one around it
	defer grow(edit z)  ~~  there is no `defer`. `with m.hold(x):`
	for j in 0..<x step 2: z += j  ~~  For other steps `var j = 0` stands above `while j < x:`, and `j += 2` at its end
	for j in (0..x).step_by(2): z += j  ~~  For other steps `var j = 0` stands above `while j < x:`, and `j += 2` at its end
	for j in range(1, x, 2): z += j  ~~  For other steps `var j = 1` stands above `while j < x:`, and `j += 2` at its end
	for j in range(x - 1, -1, -1): z += j  ~>  	for k2 in 0..<x: ¦ 		let j = x - 1 - k2 ¦ 		z += j
	while let Some(v) = out.pop(): z += v  ~>  	while true: ¦ 		let v = out.pop() else: break ¦ 		z += v
	if let Some(v) = may(x): z = v  ~~  there is no `if let`. `let v = may(x) else: return`
record Q: ¦ 	a: u32 = 3  ~>  record Q: ¦ 	a: u32
record Q: ¦ 	let a: u32  ~>  record Q: ¦ 	a: u32
	const V = 4  ~>  	let V = 4
	let mut v = 1  ~>  	var v = 1
	mut v = 1 ¦ 	v += x  ~>  	var v = 1 ¦ 	v += x
	v := 1  ~>  	let v = 1
	v: u32 = 1  ~>  	let v: u32 = 1
	int v = 1  ~>  	let v: i32 = 1
	switch k: ¦ 		_: pass  ~>  	match k: ¦ 		_: pass
	match k: ¦ 		case C: z = 1 ¦ 		_: pass  ~>  	match k: ¦ 		C: z = 1 ¦ 		_: pass
	match k: ¦ 		K.A(n: v) | K.B(n: v): z = 1 ¦ 		_: pass  ~>  	match k: ¦ 		A(v): z = 1 ¦ 		B(v): z = 1 ¦ 		_: pass
	match x: ¦ 		1 | 2: z = 1 ¦ 		_: pass  ~>  	match x: ¦ 		1, 2: z = 1 ¦ 		_: pass
fn h(x: u32) -> u32 or Fault: ¦ 	raise Fault.Missing  ~>  fn h(x: u32) -> u32 or Fault: ¦ 	return Fault.Missing
	print(f"x is {x}")  ~>  	note x
	print x  ~>  	note x
	try: ¦ 		z = 1  ~~  there is no `try:`
@inline ¦ fn h(x: u32) -> u32: return x  ~~  how a function is built stands in front of its `fn`
type Q struct { ¦ 	a u32 ¦ }  ~>  record Q: ¦ 	a: u32
struct Q: a: u32  ~>  record Q: a: u32
enum Q: D, E  ~>  sum Q: D, E
pub record Q: a: u32  ~>  record Q: a: u32
def h(x: u32) -> u32: return x  ~>  fn h(x: u32) -> u32: return x
public fn h(x: u32) -> u32: return x  ~>  pub fn h(x: u32) -> u32: return x
async fn h(x: u32) -> u32: return x  ~>  fn h(x: u32) -> u32: return x
let Q = 4  ~>  const Q = 4
from sort import sort  ~>  use sort
import sort  ~>  use sort
use std.sort  ~>  use sort
use sort.sorted  ~>  use sort
record Q: ¦ 	a: u32 ¦ 	fn get(q: Q) -> u32: return q.a  ~~  a function stands outside of the record
fn get(self) -> u32: return 1  ~~  there is no `self`
fn get(self, x: u32) -> u32: return self.a  ~~  there is no `self`
impl P: ¦ 	fn get(p: P) -> u32: return p.a  ~~  there is no `impl`
fn h<T>(xs: T[]) -> u32: return xs.len  ~>  fn h(xs: T[]) -> u32: return xs.len
fn h(x: u32) u32: return x  ~>  fn h(x: u32) -> u32: return x
func h(x u32, xs u32[]) u32 { return x }  ~>  fn h(x: u32, xs: u32[]) -> u32: return x
fn h(u32 x) -> u32: return x  ~>  fn h(x: u32) -> u32: return x
fn h(x: u32) -> u32 = x + 1  ~>  fn h(x: u32) -> u32: return x + 1
sum Q = D, E  ~>  sum Q: D, E
sum Q: D | E  ~>  sum Q: D, E
sum Q: D(u32), E  ~>  sum Q: D(n: u32), E
sum Q: D(u32, u8[+]), E  ~>  sum Q: D(a: u32, b: u8[+]), E
	let v, v2 = x, y  ~>  	let v = x ¦ 	let v2 = y
	let v = x, v2 = y  ~>  	let v = x ¦ 	let v2 = y
fn h(x: u32 = 3) -> u32: return x  ~>  fn h(x: u32) -> u32: return x
fn h(x: &mut u32): x = 1  ~>  fn h(edit x: u32): x = 1
fn h(mut x: u32) -> u32: return x  ~>  fn h(x: u32) -> u32: return x
fn h(p: *const P) -> u32: return p->a  ~>  fn h(p: P) -> u32: return p.a
fn h(p: *mut P): p->a = 1  ~>  fn h(edit p: P): p.a = 1
fn h(edit x: u32): ¦ 	*x = 1  ~>  fn h(edit x: u32): ¦ 	x = 1
	grow(&mut z)  ~>  	grow(edit z)
	z = total(&xs)  ~>  	z = total(xs)
	var v: [u32; 4]  ~>  	var v: u32[4]
	var v: [4]u32  ~>  	var v: u32[4]
fn h(xs: [u32]) -> u32: return xs.len  ~>  fn h(xs: u32[]) -> u32: return xs.len
	var v: Vec<u32>  ~>  	var v: u32[+]
fn h(x: u32) -> Option<u32>: return x  ~~  what may be missing is `u32 or Fault`
	assert x > 0, "zero"  ~>  	assert x > 0  // zero
	assert(x > 0, "zero")  ~>  	assert x > 0  // zero
	let v: u32 = match k: ¦ 		C: 1 ¦ 		_: 2  ~>  	var v: u32 ¦ 	match k: ¦ 		C: v = 1 ¦ 		_: v = 2
	let v = match k: ¦ 		C: 1 ¦ 		_: 2  ~~  a `match` gives no value. So `var v: T` with its type stands above it, and each arm sets it, as in `C: v = …`
	z, i = i, z + i  ~>  	let k2 = i ¦ 	i = z + i ¦ 	z = k2
	z = i = x  ~>  	i = x ¦ 	z = i
	z = if ok then 1 else 2  ~>  	z = 1 if ok else 2
	var v = [0; 16]  ~>  	var v: u32[16]
	var v = [7u8; x]  ~>  	var v: u8[+] ¦ 	v.add_many(x, 7)
	var v: u8[16] = [0] * 16  ~>  	var v: u8[16]
	z++  ~>  	z += 1
	z--  ~>  	z -= 1
	++z  ~>  	z += 1
	--z  ~>  	z -= 1
	z = ok ? 1 : 2  ~>  	z = 1 if ok else 2
fn h(x: u32) -> u32 or Fault: return may(x)?  ~>  fn h(x: u32) -> u32 or Fault: return try may(x)
	z = x + 5u32  ~>  	z = x + 5
	z = x ** 2  ~>  	z = x * x
	z = (u32)w  ~>  	z = u32(w)
	let v = may(x) else 0  ~>  	let v = may(x) else: 0
fn h(x: u32) -> u32: return may(x) else: 0  ~>  fn h(x: u32) -> u32: ¦ 	let y = may(x) else: 0 ¦ 	return y
	note f"x is {x}"  ~~  a text has no values in it. A `note` takes several things
	let v = [a * 2 for a in xs]  ~~  a list is filled by a loop, `for a in xs: out.add(a * 2)`
	if x in xs: z = 1  ~~  `for y in xs:` and in it `if y == x: …`
	if x <> y: z = 1  ~>  	if x != y: z = 1
	if k is A: z = 1  ~~  which case something is asks a `match`: `match k:` and in it `A: …`
	if k == K.A: z = 1  ~~  so which case it is asks a `match`: `match k:` and in it `A(…): …`
	z = x xor 2  ~>  	z = x ^ 2
	if x is not y: z = 1  ~>  	if x != y: z = 1
	if x is y: z = 1  ~>  	if x == y: z = 1
	if x = y: z = 1  ~>  	if x == y: z = 1
	let v = P(a = x, b = y)  ~>  	let v = P(a: x, b: y)
	let v = new P(a: x, b: y)  ~>  	let v = P(a: x, b: y)
	z = total(xs[1:])  ~>  	z = total(xs[1..<xs.len])
	z = total(xs[1:3])  ~>  	z = total(xs[1..<3])
	z = total(xs[:3])  ~>  	z = total(xs[0..<3])
	z = total(xs[:])  ~>  	z = total(xs)
	for (j, v) in xs.iter().enumerate(): z += v  ~>  	for v, j in xs: z += v
	for j, v in enumerate(xs): z += v  ~>  	for v, j in xs: z += v
	z = best(xs, |a, b| a < b)  ~~  a function has a name and is declared at the edge of the file
	if (x > y) z = 1  ~>  	if x > y: z = 1
	if x > y then z = 1  ~>  	if x > y: z = 1
	while x > y do ¦ 		break  ~>  	while x > y: ¦ 		break
fn h(x: u32): if x > 1: return  ~>  fn h(x: u32): ¦ 	if x > 1: return
	if ok: if x > 1: z = 1  ~>  	if ok: ¦ 		if x > 1: z = 1
	if ok: z = 1 else: z = 2  ~>  	if ok: z = 1 ¦ 	else: z = 2
	if ok ¦ 		z = 1; ¦ 	else ¦ 		z = 2;  ~>  	if ok: ¦ 		z = 1 ¦ 	else: ¦ 		z = 2
	if ok ¦ 		z = 1  ~>  	if ok: ¦ 		z = 1
	z = 1,  ~>  	z = 1
	z = w as u32  ~>  	z = u32(w)
	z = d as u32  ~>  	z = u32(floor(d))
	let v = A(n: x)  ~>  	let v = K.A(n: x)
	if text[0] == "a": z = 1  ~>  	if text[0] == 'a': z = 1
	let v = P(a: x)  ~>  	let v = P(a: x, b: 0)
	let v = P(x, y)  ~>  	let v = P(a: x, b: y)
	let x = 1  ~>  	let x2 = 1
	match k: ¦ 		A(n), B(n): z = n ¦ 		C: pass  ~>  	match k: ¦ 		A(n): z = n ¦ 		B(n): z = n ¦ 		C: pass
	m[x] = y  ~>  	m.set(x, y)
	m[x] += y  ~>  	m.set(x, m.get_or(x, 0) + y)
	z = m[x]  ~>  	z = m.get_or(x, 0)
fn h(x: u32) -> u32 or fail: ¦ 	fail  ~>  fn h(x: u32) -> u32 or Fault: ¦ 	return Fault.Missing
fn h(x: u32) -> void: pass  ~>  fn h(x: u32): pass
fn h(x: usize): pass  ~>  fn h(x: u32): pass
fn h(s: string) -> u32: return s.len  ~>  fn h(s: u8[]) -> u32: return s.len
fn h(edit v: Vec[u32]): v.add(1)  ~>  fn h(edit v: u32[+]): v.add(1)
fn h(v: HashMap[u32, u32]): pass  ~~  `use map` brings `Map[K, V]`
	z = len(xs)  ~>  	z = xs.len
	z = u32(sizeof(P))  ~>  	z = u32(size(P))
	z = popcount(x)  ~>  	z = ones(x)
	z = x.count_ones()  ~>  	z = ones(x)
	z = pow(x, 2)  ~>  	z = x * x
	z = x.pow(2)  ~>  	z = x * x
	z = x.clamp(1, 5)  ~>  	z = min(max(x, 1), 5)
	if may(x).is_ok(): z = 1  ~>  	if fine(may(x)): z = 1
	if may(x).is_err(): z = 1  ~>  	if not fine(may(x)): z = 1
	if xs.contains(x): z = 1  ~~  `for y in xs:` and in it `if y == x: …`
	z = sum(xs)  ~~  A loop adds up: `for x in xs: all += x`
	z = max(xs)  ~~  `for x in xs: best = max(best, x)`
	let v = sorted(xs)  ~~  `use sort` brings one that sorts a list where it lies
	let v = str(x)  ~~  `use text` writes numbers into a text, `out.add_number(x)`
	println(x)  ~>  	note x
	assert_eq(x, y)  ~>  	assert x == y
	panic("no")  ~>  	assert false
	push(edit out, x)  ~>  	out.add(x)
	let v = int(x)  ~>  	let v = i32(x)
fn h(x: u32) -> u32 or Fault: return Some(x)  ~>  fn h(x: u32) -> u32 or Fault: return x
	for j in range(1, x): z += j  ~>  	for j in 1..<x: z += j
	for j in range(x): z += j  ~>  	for j in 0..<x: z += j
	out.push(x)  ~>  	out.add(x)
	out.extend(xs)  ~>  	out.add_all(xs)
	out.truncate(x)  ~>  	out.cut(x)
	out.clear()  ~>  	out.cut(0)
	out.reserve(x)  ~>  	out.room(x)
	if xs.is_empty(): z = 1  ~>  	if xs.len == 0: z = 1
	z = m.len()  ~>  	z = m.entries.len
	z = xs.len()  ~>  	z = xs.len
	z = xs.length  ~>  	z = xs.len
	for v in xs.iter(): z += v  ~>  	for v in xs: z += v
	for v in out.iter_mut(): v = 1  ~>  	for edit v in out: v = 1
	let v = xs.clone()  ~>  	let v = copy(xs)
	z = out.last()  ~>  	z = out[out.len - 1]
	z = out.first()  ~>  	z = out[0]
	z = x.min(y)  ~>  	z = min(x, y)
	z = x.wrapping_add(y)  ~>  	z = x +% y
	z = may(x).unwrap()  ~~  there is no `unwrap`. `let y = may(x) else: 0`
	let v = may(x).unwrap_or(7)  ~>  	let v = may(x) else: 7
	let v = may(x) catch 7  ~>  	let v = may(x) else: 7
fn h(x: u32) -> u32: ¦ 	return may(x) else: 7  ~>  fn h(x: u32) -> u32: ¦ 	let y = may(x) else: 7 ¦ 	return y
	inline fn h(v: u32) -> u32: return v  ~~  a function stands outside of all others, at the edge, and what h needs from in here is handed to it
record S: ¦ 	a: u32 or Fault  ~~  such as `sum Maybe: Some(x: u32), Nothing`
	for v in reversed(xs): z += v  ~>  	for k2 in 0..<xs.len: ¦ 		let v = xs[xs.len - 1 - k2] ¦ 		z += v
	match may(x): ¦ 		Ok(v): z = v ¦ 		Err(_): pass  ~>  	match may(x): ¦ 		Fine(v): z = v ¦ 		Failed(_): pass
	may(x)  ~~  `try may(x)` hands the failure on, `let _ = may(x) else: …` says what to do then, and `assert fine(may(x))` stops there
fn h(x: u32) -> u32: return may(x) or 7  ~>  fn h(x: u32) -> u32: ¦ 	let y = may(x) else: 7 ¦ 	return y
	z = may(x) + 1  ~>  	let y2 = may(x) else: 0 ¦ 	z = y2 + 1
	let v = may(x) ¦ 	z = v + 1  ~>  	let v = may(x) else: 0 ¦ 	z = v + 1
	z = w  ~>  	z = u32(w)
	z = d  ~>  	z = u32(floor(d))
	z = may(w) else: 0  ~>  	z = may(u32(w)) else: 0
	let v = x + i32(y)  ~>  	let v = i32(x) + i32(y)
	let v = x * d  ~>  	let v = f64(x) * d
fn h(xs: u32[]) -> u32[+]: return xs  ~>  fn h(xs: u32[]) -> u32[+]: return copy(xs)
fn h(xs: u32[]) -> u32[]: return xs  ~>  fn h(xs: u32[]) -> u32[+]: return copy(xs)
	let v = 1 ¦ 	v += 1  ~~  as it begins with `let`. What changes is a `var`: `var v = 1`
	for v in out: v = 1  ~~  `for edit v in out:`
	for j in 0..<x: j += 1  ~~  as the loop counts it. One that does it in another way is a `while`
	grow(z)  ~>  	grow(edit z)
	z = max(x, y, 3)  ~>  	z = max(max(x, y), 3)
	let v = sqrt(x)  ~>  	let v = sqrt(f64(x))
	z = ok as u32  ~>  	z = u32(ok)
	let v = x as bool  ~>  	let v = x != 0
	v = 1  ~>  	let v = 1
	let v = True  ~>  	let v = true
	let v = None  ~~  there is no `None`. What may be missing is `u32 or Fault`
	z = u32.MAX  ~>  	z = 0xffffffff
	z = UINT32_MAX  ~>  	z = 0xffffffff
	z = -1  ~>  	z = 0xffffffff
	var v = []  ~~  A list that begins empty says only its type, as in `var v: u32[+]`
	var v: u32[4] = []  ~~  `var v: u32[4]` begins with zeros
	grow_text(edit z, 'abc')  ~>  	grow_text(edit z, "abc")
	let v = text + "abc"  ~~  What makes a list or a text longer is `out.add_all(x)`
record Q: v: u32[]  ~~  A list of its own can be kept, `u32[+]`
fn h(x: u32) -> u32: ¦ 	x + 1  ~>  fn h(x: u32) -> u32: ¦ 	return x + 1
fn h(x: u32): return x + 1  ~~  a function that gives something says so in its head: `fn h(x: u32) -> u32:`
pub fn h(x: u32, y: f64): ¦ 	if x == 0: return false ¦ 	return y > 3  ~~  `pub fn h(x: u32, y: f64) -> bool:`
	xs.len  ~~  this does nothing
fn h(x: u32): x += 1  ~~  `var x2 = x`
	if x: z = 1  ~>  	if x != 0: z = 1
	if not x: z = 1  ~>  	if x == 0: z = 1
	if ok and x & 1: z = 1  ~>  	if ok and x & 1 != 0: z = 1
	z = !x  ~>  	z = ~x
	z = x & !7  ~>  	z = x & ~7
	z = xs[-1]  ~>  	z = xs[xs.len - 1]
	z = xs[i32(x)]  ~>  	z = xs[u32(i32(x))]
	var v = xs[1..<3]  ~>  	var v = copy(xs[1..<3])
	let v = xs[1..<3]  ~>  	read v = xs[1..<3]
	let v = R(a: 1, _: 0)  ~>  	let v = R(a: 1)
	let v = u8x16(1) ¦ 	let v2 = v as u8[16]  ~>  	let v = u8x16(1) ¦ 	var v2: u8[16] ¦ 	v2[0..+16] = v
	match k: ¦ 		C: z = 1 ¦ 		default: z = 2  ~>  	match k: ¦ 		C: z = 1 ¦ 		_: z = 2
"""
AROUND = """use map
sum Fault: Missing
sum K: A(n: u32), B(n: u32), C
record P: a, b: u32
record R:
	a: u32
	_: u32
fn may(x: u32) -> u32 or Fault: return x if x > 0 else Fault.Missing
fn grow(edit x: u32): x = 1
fn total(xs: u32[]) -> u32: return xs.len
fn grow_text(edit x: u32, s: u8[]): x = s.len
""", """fn f(edit out: u32[+], edit m: Map[u32, u32], k: K, text: u8[], xs: u32[], x, y: u32, w: u64, d: f64, ok: bool) -> u32:
	var z, i: u32 = 0
""", "\treturn z + i\n"


def pairs(text):
    """Each case: its name, the wrong program, what is to be said to which of its lines, and the right one."""
    for case in text.strip("\n").split("\n\n"):
        name, *lines = case.split("\n")
        wrong = [x[1:].split("  //! ") for x in lines if x[0] in " -"]
        yield name, "\n".join(x[0] for x in wrong) + "\n", {n: [y.split(" … ") for y in x[1:]] for n, x in enumerate(wrong, 1) if x[1:]}, "\n".join(x[1:] for x in lines if x[0] in " +") + "\n"


def build(d, text):
    Path(d, "main.lsr").write_text(text)
    done = sp.run([sys.executable, "-B", TOOL, "build", "main.lsr", "-o", "x.c"], cwd=d, capture_output=True, text=True, stdin=sp.DEVNULL)
    return done.returncode, done.stdout + done.stderr


def one(case):
    name, wrong, said, right = case
    with tempfile.TemporaryDirectory() as d:
        code, out = build(d, wrong)
        builds, why = build(d, right)
    got, bad, whole = {}, [], lambda text: {x.strip() for x in text.split("\n")}
    for x in out.strip("\n").split("\n"):
        m = re.match(r"main\.lsr:(\d+): (.*)", x)
        got.setdefault(int(m[1]) if m else 0, []).append(m[2] if m else x)
    if code != 2:
        bad.append(f"the wrong one ended with {code}")
    for n, parts in ((n, parts) for n, all_ in said.items() for parts in all_):
        if not any(re.search(".*".join(map(re.escape, parts)), x) for x in got.get(n, ())):
            bad.append(f"line {n} doesn't say: {' … '.join(parts)}")
        for p in (p for x in parts for p in re.findall(r"`([^`]+)`", x)):
            if p not in right or p in wrong and not (p.strip() in whole(right) and p.strip() not in whole(wrong)):
                bad.append(f"the right program has to have `{p}`, and the wrong one must not")
    bad += [f"nobody wants: {n}: {x}" for n, xs in got.items() if n not in said for x in xs]
    if builds:
        bad.append(f"the right one ended with {builds}: {why}")
    return "".join(f"{name}: {x}\n" for x in bad) + (out + "\n" if bad else "")


def said_to(text):
    """What is wrong with this program, line by line."""
    path = Path("main.lsr").resolve()
    g = Program(path, read=lambda p: text if p == path else Path(p).read_text())
    if not g.errors:
        look_at_all(g)
    try:
        laser.check(g)
    except laser.Mistakes as e:
        return [(int(m[1]), m[2]) for m in re.finditer(r"main\.lsr:(\d+): (.*)", str(e))]
    return []


def small(line):
    """One of SMALL. Only its own lines may get a message, and each line that the right one has instead stands in it."""
    left, kind, right = re.split(r"  (~>|~~)  ", line)
    top, head, end = AROUND
    def program(item):
        lines = "".join(x + "\n" for x in item.split(" ¦ "))
        text = top + (head + lines if item[0] in "\t " else lines + head) + end
        return text if re.search(r"\bm\b", item) else text.replace("use map\n", "\n").replace("edit m: Map[u32, u32], ", "")       # to read the library takes most of the time
    first = (top + head * (left[0] in "\t ")).count("\n") + 1
    said = said_to(program(left))
    all_ = "\n".join(x for _, x in said)
    bad = [f"line {n - first + 1}: {x}" for n, x in said if not first <= n <= first + left.count(" ¦ ")]
    if kind == "~~":
        return bad + ([] if right in all_ else [f"it doesn't say: {right}", all_])
    parts = re.findall(r"`([^`]+)`", all_)
    told = lambda x: any(p.strip() == x.strip() or p in x and p not in left and all(rest.strip() in left for rest in x.split(p, 1)) for p in parts)       # the line, or a part of it, and the rest is as it was
    bad += [f"it doesn't say: {x.strip()}" for x in right.split(" ¦ ") if x not in left.split(" ¦ ") and not told(x)]
    return bad + ([all_] if bad else []) + [f"the right one: {x}" for _, x in said_to(program(right))]


def each_row():
    """All of SMALL, and which rows no test has reached."""
    used, by = set(), habits.Look.by
    def seen(look, row):
        new = by(look, row)
        used.update([id(row)] if new else [])
        return new
    habits.Look.by = seen
    lines = SMALL.strip("\n").split("\n")
    bad = [f"{x}\n" + "".join(f"  {y}\n" for y in out) for x in lines if (out := small(x))]
    for _, wrong, _, _ in cases_of(FORMS, MORE):
        said_to(wrong)
    bad += [f"no test reaches the row {row[1].pattern}\n" for table in (habit_rows.EVERYWHERE, habit_rows.UNREAD, habit_rows.MEANT) for row in table if id(row) not in used]
    return len(lines), bad


def ends_soon():
    """A line that is hard for a pattern, and a long function with a habit in each line. Both together take a second or two."""
    begin = time.process_time()
    hard, many = said_to("fn f(x: u32):\n\tfor i in" + " " * 280 + "$\n"), said_to("fn f():\n" + "".join(f"\tint a{i} = 3\n" for i in range(3000)))
    spent = time.process_time() - begin
    return "" if hard and many and spent < 10 else f"to say {len(hard)} and {len(many)} things took {spent:.0f} s\n"


def only_when_refused():
    """A right program is compiled without a look at any habit."""
    code = "import sys; sys.path.insert(0, sys.argv[1])\nfrom pathlib import Path\nimport laser\ng = laser.ready(Path(sys.argv[2]))\nlaser.check(g)\nassert not {'habits', 'habit_rows'} & sys.modules.keys()"
    done = sp.run([sys.executable, "-B", "-c", code, TOOL.parent, TOOL.parent / "examples" / "ring.lsr"], capture_output=True, text=True)
    return done.stderr


def cases_of(*texts):
    return [c for t in texts for c in pairs(t)]


def main():
    n, bad = each_row() if not sys.argv[1:] else (0, [])
    cases = [c for c in cases_of(FORMS, MORE) if not sys.argv[1:] or c[0] in sys.argv[1:]]
    with ThreadPoolExecutor(4) as pool:
        bad += [x for x in [*pool.map(one, cases), only_when_refused(), ends_soon()] if x]
    n += len(cases) + 2
    print("\n".join(bad) + f"{n - len(bad)} of {n} are right")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
