# Machine

[The guide](../README.md) comes first.

**Lanes.** `u8x16` is sixteen bytes side by side. There are vectors of 64, 128, 256 and 512 bits of every word and float: `i16x8`, `u32x4`, `f32x4`, `u64x8`. No feature of the
processor is asked for: what is wider than its registers takes several.

| | |
| --- | --- |
| Make one | `u8x16(7)`, `u8x16([1, 2, …])`, `u8x16(text[i..+16])`, with a check. **`u8x16(text[i..<n], 0)` may be shorter, and has zeros where nothing is.** It costs about as much as a full one. The processor reads whole units of 16 bytes that some of the piece lies in, on x86-64 all 16 bytes if they are on one page. What stands beside the piece is dropped, and no page and no memory tag minds |
| Store it | `to[i..+16] = v` |
| Words | `+% -% *% & \| ^ ~`, `x <<% 3`, `x >> 3`, or by another vector, lane by lane. `add_sat`, `sub_sat`, `avg`, `abs`, `min(x, y)`, `max(x, y)` |
| Floats | `+ - * /`, `sqrt`, `floor`, `ceil`, `trunc`, `nearest`, `abs`, `min`, `max`, `fused(a, b, c)` |
| Ask | `x.lt(y)`, `le`, `gt`, `ge`, `eq`, `ne`: lanes of ones or zeros. `mask.pick(a, b)` takes from `a` where there are ones. `any()`, `all()`, `first()` and `last()` (its number, or how many lanes there are), `bits()` (a bit for each lane) |
| One answer | `sum()` drops what doesn't fit, `total()` has room for all, `least()`, `most()`, and `x[2]` is one lane |
| Move | `x.order(3, 2, 1, 0)`, also from two: `x.join(y).order(…)`. `low()`, `high()`, `evens(y)`, `odds(y)`, `even_pairs(y)`, `odd_pairs(y)`. `table.look(numbers)`: bytes from a table of 16 or more, and 0 for a number beyond it. `v[3]` takes a number that is known now, and for another one there is `v.look(u8x16(n))[0]` |
| Other lanes | `x as u32x4`: the same bytes. `u16x8(bytes)`: each lane larger, `narrow()`: smaller, and drops what doesn't fit. `rounded()`: floats from words, `whole()`: words from floats, as near as they get, and NaN is 0. `whole(x)` does it for one number, an `i64` from an `f64` and an `i32` from an `f32`, in one instruction on Arm64. `x.dot(y)`: products of bytes, four and four added up |

**Every hit of a block, on Arm64:** `bits()` takes eight instructions there. `let n = (hits as u16x8 >> 4).narrow()` and `(n.join(n) as u64x2)[0]` take two, and give four bits for each of 16 lanes.

**One instruction.** These are one instruction where the processor has it, and a loop that does the same where not:

- `ones(x)`, `leading(x)`, `trailing(x)` (zeros, before and after the ones), `reverse_bits(x)`, `reverse_bytes(x)`, `rotl(x, n)`, `high(x, y)`: the upper half of a product.
- `crc32(sum, x)` and `crc32c(sum, x)` for a word of any size. Turning the bits around before and after is up to you. `carryless(x, y)` gives a `u64x2`.
- `sha256_next(w0, w1, w2, w3)` gives the next four words of the message, `sha256_abcd(top, low, words)` and `sha256_efgh(low, top, words)` do four rounds. `tests/special.lsr` has all of SHA-256.
- `aes(x, key)`, `aes_last`, `aes_back`, `aes_back_last` are one round, and `aes_back_key` turns a key around.
- `js_i32(x)`: what `x | 0` is in JavaScript. To ask if a float is an index, write `let i = i32(x) else: …`, which takes hardly more than the turning itself and says yes to -0, too.
- `soon(xs, i)` tells the memory that `xs[i]` will be needed. `i` may be anything.

## A heap in bytes, where nothing needs a check

An engine or a database often keeps its objects in one block of 4 GB, and refers to them with 32-bit numbers. An array in a record may be that long, and a bit longer:

```
record Heap: b: u8[0x100100000]                 // 4 GB, and 1 MB behind them
record Node:
	next, kind: u32
	val: u64

pub fn next(h: Heap, r: u32) -> u32:
	read o = h.b[r..+16] as Node            // any `u32` and 16 bytes behind it lie inside: no check
	return o.next

pub fn nth(h: Heap, data, i: u32) -> u64:
	return h.b[data +% i *% 8..+8] as u64   // `+%` and `*%` wrap, so this is a `u32` again: no check
```

- **No check is left,** and the machine code is that of C. In words (`u64[…]`, with `r >> 3`) an object costs three instructions more, and one behind a sum needs a check. If you stay with words, give them the margin too and let the sums wrap. That is about half of the way.
- **A field of an object is `h.b[u64(r) + at..+4] as u32`, with `+` and in 64 bits.** It costs no check, and if `at` is a constant in the end, also through an `inline fn`, it goes into the
  instruction. With `+%` nobody knows that it fits, and `at` takes an instruction of its own. The same for a place in a stack: `m.roots[u64(fp) + k]`, with `fp` cut to size once.
- **Nobody notices a wrong number.** It leads to something else in the heap, as in C, and never out of it. Whether it is the right object is for laws and tests to say. So take this for what runs all the time, and `T[]` for the rest.
- **`read o = h.b[r..+16] as Node` is a name and no copy.** After each write to the same heap its fields are loaded again, as that write may have changed them. In a loop that writes, take a copy: `let o = h.b[r..+16] as Node`.
- **Give the head of a list or a text a record, too,** and no place in it has to be a number that you count out by hand: `record List: kind, items, len, cap: u32`, then
  `read l = h.b[r..+size(List)] as List`, and `h.b[l.items +% i *% 8..+8] as u64` is its `i`th value. `offset_of(List.len)` is for the one place that a function of your own wants as a number.
- **A list inside of it** that begins at `data` is `read xs = h.b[u64(data)..+0x800000000] as f64[0x100000000]`, and `xs[i]` with an `i: u32` takes no check, if the heap has room for 4 + 32 GB. That is one instruction less than `h.b[data +% i *% 8..+8]`, because the 8 becomes a part of the load. Only the room for addresses has to be yours, not memory. A piece of a constant length that is too long for a slice is an array.
- **Numbers, too, can be seen as other numbers:** `x as u64` are the bits of an `f64` or an `i64`, and `h.b[r..+4] as u32 = x` writes without a name.
  `size(Plan)` is how many bytes a record takes, and `offset_of(Plan.items)` how many lie in front of that field, its place in the record.
- **All of it has to be there,** and be yours: whoever lends a `Heap` lends 4 GB and 1 MB that can be read and written. C reserves them with one `mmap`, and a page counts only once somebody touches it. What is behind a page that nobody may touch isn't lent.
- With 0x80000000 elements or more, or more than 4,000,000,000 bytes, an array can be read and written by the element and by the piece, and `for` goes over it. It can't be lent, copied, compared or shown as a whole, and a record that holds one can only be lent: `clear(edit h)` makes all of it zeros. From 0x80000000 elements on `.len` is a `u64`.
- Laws run with such a heap as with any other. **A proof doesn't know what is in it:** it takes each element for any, and after each write again. So `stops` can show that no check fails, and that a name for a piece holds what was written to it, but not that something is still there later. For a heap in words it can.

## Numbers that are not to be mixed up

Two numbers of one type can mean different things. A place in one list and a place in another are both a `u32`, and nobody hears about it if you swap them. `record Slot: n: u32` is a number that only goes where a `Slot` is
wanted. In a function that becomes part of its caller it costs nothing. Any other is handed its place and not the number: an engine that had it in every signature
needed up to 5 % more instructions. Take it for the one or two kinds that you would mix up, most of all for *a value or a sign that there is none*, and write functions like
`next(at: Slot) -> Slot` for what you do with them.

## What ships

`inline fn` always becomes part of whoever calls it, and with a line `ships` at its start a function never does. `ships no check, no call, 12 a turn` also promises that no check is left, that
it calls nothing, and that a turn takes at most 12 instructions, and `no memory` that nothing asks for any. `build` fails if that isn't so.

Clang decides which functions become a part of their callers. Where you know better, one line at the start of a function says so, beside `needs` and `gives`:

```lsr
fn grown(edit log: u32[+], x: u32):                     // the slow path, which hardly anybody takes
	ships                                           // so it stays out of its callers, and they stay short
	log.add_many(8, x)
fn note_down(edit log: u32[+], x: u32):
	if x > 0xfffffff0: grown(edit log, x)
fn mixed(text: u8[]) -> u32:
	ships no check, no call, 5 a turn               // `build` looks at the machine code, and fails if it isn't so
	var h: u32 = 0x811c9dc5
	for c in text: h = (h ^ c) *% 0x01000193
	return h
```

`inline fn` is the opposite, and always becomes a part of its callers. It may be given a function that changes something, `same: fn(edit Cage, u64, u64) -> bool or Thrown`. So one loop is enough, whatever is done in it:

```
inline fn first(edit m: Cage, xs: u32, key: u64, same: fn(edit Cage, u64, u64) -> bool or Thrown) -> u32 or Thrown:
	for i in 0..<count(m, xs):
		if try same(edit m, item(m, xs, i), key): return i
	return NONE
fn by_bits(m: Cage, a, b: u64) -> bool or Thrown: return a == b
```

`first(edit m, xs, key, by_program)` is a loop of its own, with `by_program` in it. What is handed over changes no more than the type says, and may also only read, like `by_bits`. If `by_program` may collect, "Who holds it" asks about this loop, and not about the
one with `by_bits`. Three functions are three loops in the library, so give this to a loop and not to all that is around it.

For elements of several kinds, write the loop once for any type and a `match` with a line for each kind:

```
fn sums(xs: T[]) -> f64:
	var sum: f64 = 0
	for x in xs: sum += f64(x)
	return sum
fn total(bytes: u8[], kind: u32) -> f64:
	var r: f64 = 0
	match kind:
		0: r = sums(bytes as i8[]) else: return 0       // also if the length doesn't fit
		1: r = sums(bytes as u16[]) else: return 0
		_: r = sums(bytes as f32[]) else: return 0
	return r
```

After `ships` may stand what the function promises, any of these three. Then `build` reads the finished library, and if a promise doesn't hold,
it says which instruction breaks it, and there is no library:

| | |
| --- | --- |
| `no check` | nothing in there can stop the program, also not in what it calls. An `if` or an `else:` of your own is no check |
| `no call` | it calls nothing, also not as the last thing it does. Where a check fails it goes to `stops`, and that is none, because nobody comes back from there |
| `12 a turn` | from where a loop is entered, at most 12 instructions run until it is there again. What is called in a turn counts, and so does each loop in what the function calls |

- **A turn is one of the machine.** Clang may do eight of yours at once, and then has another loop for the rest. The longest of its loops counts, and `show FILE NAME` lists them.
- **What can't be looked at is an error too:** a turn of a loop around another loop or in a function that calls itself, a loop that became `memcpy` or is gone, a call of something that isn't in the library.
- **In plain C (`.c`) nobody can look,** so `build` says how many promises nobody has checked.
- It holds for every copy of a function for many types, and for each kind of processor that a library has code for. Another machine needs other numbers: x86-64 may take 13 where Arm64 takes 9, and WebAssembly two to four times as many.
- What a `pub fn` is handed by C is looked at in front of it, in the function that C calls. The promise is about what comes after that.
- Only `build` looks. A promise changes no answer, so `ask`, `stops` and `check` don't ask for it.
- There is no word for the way that is rarely taken, and none for a call in the place of its caller. Clang did both as well without one wherever that was counted.

**How fast is that?** Eight kernels written this way, SHA-256, CRC-32, a scan of short strings, sums of products, a sound mixer, hexadecimal digits, counting lines and 4x4 matrices, take 0.94 to 1.01 of the
time of C with Arm's intrinsics, with every check that Clang can't drop. `one/control` has both. Only Arm64 was measured. x86-64 has single instructions for CRC, SHA-256, AES, `carryless` and `look`, too, and nobody has measured these.

- `ask` runs the real instructions, and `stops` takes the loops that say what they mean. `tests/lanes.py` holds the two against each other, for each operation and type.
- What the checks cost, and where: `show FILE NAME`. A check stays in a loop if C can't see that it holds. Ask for the same thing in the same words: `while xs.len - i >= 16:` and then `xs[i..+16]`.

**What it leads to** is another promise, for the function and all that it calls. It changes nothing in what ships, and holds in `.c` too. If it is broken, `build` tells the way there, with the line of each call:

```lsr
extern fn send(x: u32)
fn mixed(edit out: i32[], step: i32):
	ships no memory, no extern                      // for a thread that may never wait for anybody
	for edit o in out: o +%= step
fn told(x: u32):
	ships only send                                 // of all that is `extern` or `raw`. `only a, b` allows two
	if x > 9: send(x)
```

- `no memory`: until it returns or a check fails, nothing asks for memory or gives it back. A list that ends or is written over gives back, `xs.cut(0)` doesn't, and `add` may ask. So lend it a list that has its length.
- What nobody can follow is a no: an `extern` for `no memory`, `at once` with `--cores`, `br x9` or `svc` in a `raw` function. So are two texts of one list that trade places, because they may be the same one. `stops FILE` lists what each `pub fn` leads to, without any promise.

## A device, and a program with nothing under it

A device is a record that says where it is, and what it does with a word is a function. `raw NAME arm64:` beside that function has the instructions that ship in its place, **on your word: nobody looks at them.**

```lsr
raw record Serial at 0x09000000, 4096: room: u32        // where its registers are and how many bytes, and the port as we believe it is
fn put(edit s: Serial, c: u8):                          // what we believe that a write does
	needs s.room > 0
	s.room -= 1
raw put arm64:                                          // what ships, and x0 is where the port is
	str w1, [x0]
	ret
raw record Gate at 0x08000000, 4096: shared more: u32   // `shared`: it changes that by itself
pub fn interrupted(edit g: Gate, shared ticks: u64): ticks.store(ticks.load() +% 1)
fn listen(edit g: Gate, shared ticks: u64):             // its instructions let `interrupted` in, until `silence`
	undone by silence
	while g.more.load() != 0: interrupted(edit g, shared ticks)
pub fn kernel(edit s: Serial, edit g: Gate):            // nobody hands these over, as they are always there
	var ticks: u64
	with listen(edit g, shared ticks):
		while ticks.load() < 20: pass                   // here nobody can use `g`, and `ticks` only in steps
```

- **Only laws make a device. In a program it comes in through a `pub fn`** and is lent on, also as `edit ds: Disk[32]`. Nobody can look into it or copy it: ask it, with a `raw` function that gives a word. What the core has in itself needs no `at`, like the flag that holds interrupts back: `raw record Mask: held: bool`.
- **`edit` is alone with it.** Instructions may call a `pub fn` at any time, so only one of these has a device. It lends it to the other as above, in a loop that lasts for as long as a word says that changes by itself. Or both take it as `shared`, and nobody knows its state. Or it is two: `raw record Keys at Serial: many: u32` is the half of the port that hears, and on your word neither half changes what you say of the other. For two disks use one driver twice: `use disk as mine with AT = 0x0a003e00`, with `raw record Disk at AT, 512:` in it.
- **The compiler knows of one core.** If a second one, or C that calls into your object, is in a `pub fn` at the same time, nobody notices.
- **What instructions are lent they have until what undoes them.** Then what was `shared` can be anything, and what was `edit` is what their plain function left in it. So that one says what the disk writes into `page` in the block of `with reading(shared q, edit page):`, and what undoes it waits for the disk. Without `undone by` they have `edit` until they return, and `shared` memory for ever, so that comes from a `pub fn`.
- What changes by itself is made of words, and in a law any number. So let a function that takes the number decide, and give that one any. How long a device may take is a small number, `busy: u8`, or a law waits for hours.
- **The instructions are the whole function,** called as C calls: what is `edit`, `shared` or a slice's place comes as an address in `x0`, `x1` and so on, and the answer goes in `x0`. Save what C wants saved. The last one is `ret`, `eret`, `b` or `br`. `raw vectors 2048 arm64:` begins at a multiple of 2,048.
- **All but `build` and `show` take the plain function.** `check` and `stops` name each `raw` function that they believe, and whose stack they haven't counted. An interrupt comes on top of what is there.
- It ships only for a machine that you name: `-o NAME.o`, `--target arm64-macos`, or `--target arm64-bare -o NAME.elf` with nothing under it.

**An interrupt between two steps:** in a law one function runs after the other, so none comes. Let the law bring it along. Each step at shared memory gets a name, and the function that ships takes any type with these steps. In the file with the laws another record has them too, and before each it does what an interrupt would do:

```lsr
fn byte_at(shared r: Ring, n: u32) -> u8: return r.bytes[n % 16].load()         // a step of the program is one load or one store
fn byte_at(shared t: Typing, n: u32) -> u8:             // in the laws some bytes are typed before it
	types(shared t)
	return t.ring.byte_at(n)
```

`one/raw/between.lsr` and its laws have all of it. If `next` there frees a place before it has read the byte, a plain law sees nothing in 676,723 runs, and this one sees it in the second.

**`arm64-bare`** has no system, no C library, no lists, no floats and no vectors. So of `text` you can use `digits`, `index_of`, `starts_with` and `trim`, and not `to_u64`. It begins at `raw start`, which sets the stack and goes on, and lies in memory from `--at`, which is 0x40080000 if you don't say. `build` refuses a device that lies in there, but it doesn't know where your stack is. A check that fails calls your
`pub fn stopped(why: u8[])` with "stopped: what, file:line", and if that comes back or fails as well, the core stands still. An interrupt is one more thread, so what it has in common with the program is `shared`.
`one/raw/kernel.lsr` is all of this in one program: a serial port, a timer that interrupts, and laws for both. `one/raw/virt` has drivers for two disks, a page table, and two processes that take turns.

[Calls and limits](limits.md) shows how to see the calls through a callback, demand a promise at build time and check this board’s linked timer and stack budget.

## Half the memory for floats

`bits16(x)` rounds an `f32` to a float of 16 bits and gives it as a `u16`, and `of_bits16(h)` makes an `f32` of it again. Both are one instruction, also for 4, 8 or 16
lanes. So keep large tables in `u16[]`, and calculate with `f32`. For the other kind, bfloat16, take the upper half of `bits(x)`.
