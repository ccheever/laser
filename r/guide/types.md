# Types

[The guide](../README.md) comes first.

## One text for many types

```lsr
record Stack[T]:
	items: T[+]
	most: u32                                       // as many as there ever were
fn push(edit s: Stack[T], x: T):
	gives s.items.len > 0
	s.items.add(copy(x))
	s.most = max(s.most, s.items.len)
fn largest(xs: T[], key: fn(T) -> u32) -> u32:      // the number of the first one with the largest key
	needs xs.len > 0
	gives result < xs.len
	var best: u32 = 0
	for x, i in xs:
		if key(x) > key(xs[best]): best = i
	return best
fn length(word: u8[+]) -> u32: return word.len
law longest(a, b: u8[]):
	var words: Stack[u8[+]]
	words.push(a)                                   // the same as push(edit words, a)
	words.push(b)
	let i = largest(words.items, length)
	assert words.items[i].len == max(a.len, b.len) and words.most == 2
```

- **One capital letter in a type stands for any type.** A record lists its letters, and whoever uses it says which types they are: `Stack[u32]`. A function lists nothing. What its letters are follows from what it is given.
- Each type that is used gets a copy, and that is an ordinary function or record for `ask`, `check`, `stops`, `doubt`, `show`, C and JavaScript. `stops FILE push` is about all copies, and `stops FILE 'push[u32]'` about one.
- What a function does with its `x: T` has to work for the types that it is used with, and there is nothing to write about that. If it doesn't, the message has your line first, and then the line in the function and the types.
- In such a function, `copy(x)` and `take(edit x)` are right for every type: a word is just copied. Write `let y: T = copy(x)`, because without the `T` a copied `u32[4]` is a list. An `x: T` that is only read may be given a `u8[]` where `T` is `u8[+]`.
- `key: fn(T) -> u32` is given a function by its name. It is filled in like a type, so the call costs nothing. It can't bring values of its own along: if it needs some, write the loop.
- **`x.f(a)` is `f(x, a)`** for any function `f`, and `edit` goes without saying. The file where the record of `x` stands comes first.

## Floats

`f64` and `f32`. What you write is what is done: each operation is rounded by itself, to the nearest, on every machine.

```
fn mean(xs: f64[]) -> f64:
	var sum: f64 = 0
	for x in xs: sum += x
	return sum / f64(xs.len) if xs.len > 0 else 0
law of_two(a, b: f64):
	let xs: f64[2] = [a, b]
	assert alike(mean(xs), (0 + a + b) / 2)
```

- Nothing stops: `1 / x` may be `inf`, and `inf - inf` is `nan`. Those two are names, unless you use the names yourself. If they must not be there, ask `is_finite(x)` or `is_nan(x)`.
- `nan == nan` is false and `0 == -0` is true, as everywhere. **`alike(a, b)`** asks whether two values are the same: NaN is like NaN, and 0 is not like -0. A law nearly always wants that.
- `floor`, `ceil`, `trunc`, `nearest` (halves to the even side), `sqrt`, `abs` (also for `i8` to `i64`), `min` and `max` (NaN if one is NaN), `min_number` and `max_number` (the other one then), and
  `fused(a, b, c)`, which is `a * b + c` and rounds once. Nobody fuses for you.
- **A float and a word never mix by themselves.** `f64(n)` stops if no float is equal to `n`, and `rounded(n)` takes the nearest one. `u32(x)` stops for a fraction, so say which way it goes:
  `u32(floor(x))`. `whole(x)` cuts to an `i64` and never stops: NaN is 0. `f32(x)` rounds an `f64`.
- What is worked out from numbers alone has the type of the float beside it, on whatever side that stands: `0.1 * 3 == x` and `x == 0.1 * 3` say the same for an `x: f32`.
- `bits(x)` is the word with the same bits, and `of_bits(w)` the way back. There is one NaN: `bits` never gives another.
