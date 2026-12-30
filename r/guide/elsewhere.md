# Words from elsewhere

[The guide](../README.md) comes first.

What C, C++, Rust, Go, Swift, Python and JavaScript have a word for, and what Laser has. Lines that are only written in another way stand in [the first page](../README.md#elsewhere-you-write-here-you-write).

## What is made of what

| Elsewhere | Here |
| --- | --- |
| `struct`, `class`, `dataclass` | `record P:`, and its fields one tab further in |
| `enum`, `union`, `variant` | `sum K: A, B(n: u32)`, and `match` takes it apart |
| `Vec`, `vector`, `ArrayList`, `append` | a list, `T[+]`: `xs.add(x)`, `xs.pop()`, `xs.len` |
| `slice`, `span`, `&[T]`, `&mut [T]` | a loan: `xs: T[]`, or `edit xs: T[]` if the function changes it. A part of it is `xs[a..<b]` |
| `xs[-1]`, `last()`, a negative index | `xs[xs.len - 1]` |
| `String`, `str`, `char *`, `bytes` | `u8[+]`, and `u8[]` for whoever only reads it. A letter is a `u8`, as in `'a'` |
| `concat`, `+` between strings, `f"…"`, to put texts together | `out.add_all(text)`, and with `use text` also `out.said(a, b, c)` and `join(texts, by)` |
| `HashMap`, `dict`, `unordered_map`, `BTreeMap` | `use map` and `Map[K, V]`. It keeps the order in which keys came in |
| `HashSet`, `set` | `Map[K, bool]`, or `use bits` and `Bits` for numbers from 0 on |
| `BinaryHeap`, `priority_queue`, `heapq` | `use heap` and `Heap[K, V]` |
| `VecDeque`, `deque`, `queue`, `ring buffer` | a record with an array, where it begins and how many there are: the program at the top of [the first page](../README.md) |
| `arena`, `slab`, `Rc`, `Arc`, `shared_ptr` | one list for all of them, and the number of an element wherever it is needed. `use pool` and `Pool[T]` notice a number that is out of date |
| `pointer`, `reference`, `*p`, `&x` | the number of an element, or a loan for as long as a call: `f(edit x)` |
| `Option`, `Optional`, `None`, `nil`, `null` | `u32 or Missing`, with `sum Missing: NotThere`. In a list of numbers one that means none, `const NONE = 0xffffffff` |
| `Result`, `Error`, `throw`, `raise`, `exception`, `errno` | `u32 or Fault`, with `sum Fault: Full, Empty`. `return Fault.Full` fails, `try f()` hands it on, and an `else:` takes it |
| `unwrap_or`, `getOrDefault`, `??` | another value in place of the failure: `let x = f() else: 0` |
| `unwrap`, `expect`, the `?` of Rust | `let x = f() else: …`, or `try f()`. In a law `fine(f())` |
| `panic`, `abort`, `exit` | a check that fails: `assert false` |
| `switch`, `case`, `default` | `match x:`, and `_:` for all others |
| `interface`, `trait`, `protocol`, `virtual`, `dyn` | a `sum` and a `match`, or a function for any type |
| `template`, `generic`, `<T>` | one capital letter: `record Stack[T]:`, `fn largest(xs: T[], …)` |
| `closure`, `lambda`, `callback`, a pointer to a function | `key: fn(T) -> u32` is given the name of a function. It can't bring values along: then write the loop. To choose one while the program runs, a `match` over a number |
| `impl`, `method`, `self`, `this` | functions. `x.f(a)` is `f(x, a)` |
| `static`, `global` | there are no variables outside of functions. Lend a record, `edit g: Game` |
| `#define`, `constexpr`, `static const` | `const N = 4` at the top of a file |
| `import`, `#include`, `mod`, `namespace` | `use name`, or `use name as n` |
| `public`, `export`, `extern "C"` | `pub fn` for C and others. A file that says `use name` has what is in there anyway |
| `mut`, `inout`, `&mut` | `var` for a name of your own, `edit` for what is lent |
| `typedef`, `newtype` | a record with one field |
| `int`, `long`, `usize`, `size_t`, `float`, `double` | `i32`, `i64`, `u32` for each length and place, `f32`, `f64` |
| `main`, `argv` | `fn main():` for `laser.py run`. It is given nothing |

## Memory

| Elsewhere | Here |
| --- | --- |
| `malloc`, `new`, `Box`, `free`, `delete` | a list, `T[+]`, asks for memory when it grows and gives it back when its name ends. Nobody writes that |
| `clone`, `deepcopy`, `move` | `let b = a` copies a record without lists. For one with lists `copy(a)`, or `take(edit a)`, which leaves an empty one |
| `lifetime`, `borrow checker` | none to write. A loan ends with the call or the block that it is for |
| `restrict`, `noalias` | nothing to write. What a call may change is never the same place as something else that it is lent, except for `shared`. The compiler sees that, or the program looks |
| `unsafe`, `unchecked` | no such word, as every check stays. `raw` is for instructions of your own, and `extern fn` for C |
| `defer`, `finally`, `RAII`, `Drop`, `destructor` | lists end by themselves. For something of your own `with m.hold(x):` |
| `memcpy`, `memmove`, `copy_from_slice` | `xs[a..+n] = ys[b..+n]`, also within one list |
| `= {0}`, `[0; n]`, `calloc`, to initialize an array or a record | nothing to write: `var xs: u32[64]` is all zeros, and so is `P()`. `[1, 2, 3]` for others |
| `std::swap`, `a, b = b, a`, to swap two elements | `let was = xs[i]`, `xs[i] = xs[j]`, `xs[j] = was` |
| `memset`, `fill` | `clear(edit xs)` for zeros, or a loop |
| `[7; n]`, `vec![7; n]`, `[7] * n` | for many equal values make an empty list and then `x.add_many(how_many, value)` |
| `memcmp`, `strcmp`, to compare strings | `a == b` and `a < b`, byte by byte |
| `sizeof`, `offsetof` | `size(P)` and `offset_of(P.x)` |
| `reinterpret_cast`, `transmute`, `type punning` | `read b = p as u8[4096]`: the same bytes. `bits(x)` for a float |

## Numbers

| Elsewhere | Here |
| --- | --- |
| `wrapping_add`, `overflow`, `unsigned` arithmetic of C | `+% -% *% <<%` drop what doesn't fit. All others stop the program |
| `checked_add`, `saturating_sub` | `let s = a + b else: …`, and `a - min(a, b)` |
| a shift by too much | `x << 32` and `x >> 32` stop the program if `x` is a `u32`. `x <<% 32` is 0 |
| `u128`, `__int128`, a word with 128 bits | `high(x, y)` and `x *% y` are the two halves of a product |
| `popcount`, `count_ones`, `clz`, `ctz`, `leading_zeros`, `trailing_zeros` | `ones(x)`, `leading(x)`, `trailing(x)` |
| `rotate_left`, `bswap` | `rotl(x, n)`, `reverse_bytes(x)` |
| `UINT32_MAX`, `u32::MAX` | `0xffffffff` |
| `isnan`, `INFINITY` | `is_nan(x)`, and `inf` and `nan` are names |
| `atoi`, `strtod`, `parse`, `int(s)` | `use text`: `to_u64(text)`, `to_i64`, `to_f64` |
| `itoa`, `to_string`, `sprintf`, `format`, `str(n)` | `use text`: `out.add_number(n)`, `out.add_fixed(x, 2)` with two decimals, `out.said(a, b, c)` |
| `qsort`, `sorted`, `binary_search`, `lower_bound` | `use sort`: `sort(edit xs)`, `sort_with(edit xs, before)`, `search(xs, x)`. For descending order `before` says `a > b` |
| `f16`, `half`, `_Float16` | a `u16`. `bits16(x)` makes one of an `f32`, `of_bits16(h)` goes back, and `bits16_of(x)` from `use floats` is the nearest float of 16 bits to an `f64` |
| `rand`, `random` | `secret()` in a program. A law draws what it is given, and more from a `Luck` |
| `sin`, `pow`, `exp`, `log` | not there. `extern fn` takes them from C |

## What a program does

| Elsewhere | Here |
| --- | --- |
| `print`, `printf`, `println`, `console.log` | `note "x", x`, which speaks in `run` and in what `ask` shows. A finished program writes into something that it is lent, `edit out: u8[+]` |
| `open`, `file`, `stdin`, `socket`, `clock` | not there, so nothing reads a file or asks for the time. `extern fn` does, with its C in the file of the same name |
| `FFI`, `ctypes`, to call a C function | `extern fn f(x: u32) -> u32`, written in C in the file of the same name with `.c` |
| `thread`, `spawn`, `async`, `await`, `rayon`, `OpenMP`, `channel` | `at once` for equal pieces, and `tasks:` for what hands things on, at its own pace |
| `mutex`, `lock`, `atomic`, `volatile` | nothing with `at once`. `shared` lends a word that others change meanwhile |
| `enumerate`, `zip`, one loop over two arrays | `for x, i in xs:`, and in it `ys[i]` |
| `recursion`, `stack overflow` | a function may call itself. If it is given a `left: u32` that counts down, `stops` says how much stack it takes: [how](proofs.md) |
| `goto`, a `break` with a label, out of nested loops | a function that says `return`, or a `match` over a number in a `while true:` |
| `do … while` | `while true:` with an `if …: break` at its end |
| `likely`, `unlikely`, `cold`, `__builtin_expect` | `if guess(c):` keeps a jump. What is rare goes into a function that `ships` |
| `always_inline`, `noinline` | `inline fn`, and a line `ships` at the start of a function |
| `SIMD`, `intrinsics`, `__m128i`, `uint8x16_t`, `AVX`, `NEON` | `u8x16`, `f32x4` and others |
| `prefetch` | `soon(xs, i)` |
| `asm` | `raw` functions, and blocks with instructions |
| `unit test`, `pytest`, `proptest`, `quickcheck`, `fuzz`, `assert_eq` | a `law`, for `ask` and `check` |
| `requires`, `ensures`, `invariant`, `precondition` | `needs`, `gives`, `keep` and `each` |
| `old`, `\old`, `pre`, what something was before a call | `old(xs)`, in `gives` and `keep` |
| `profiler`, `perf`, `flamegraph`, `benchmark` | `laser.py where`, `laser.py show --ran`, `laser.py time` |
