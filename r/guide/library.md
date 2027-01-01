# The library

[The guide](../README.md) comes first.

`use map` takes `map.lsr` beside your file, or the one in `r/std` if there is none. If one of yours could mean the same, S says so. In there each function has its head and what it is for.

| `use` | what is there |
| --- | --- |
| `map` | `Map[K, V]`: any key without floats, and a key `u8[+]` is asked for with any `u8[]`. `m.set(k, v)`, `m.get(k)` gives a copy or `Missing.NotThere`, `m.get_or(k, v)`, `m.has(k)`, `m.remove(k)`: was it there? `m.entries` is a list of `Entry[K, V]` with `key` and `value`, in the order in which keys came in. `m.find(k)` is a number in there, or `Missing.NotThere`, and `m.entry(k)` too, but makes a new one of zeros if there is none. `remove` keeps the order and moves all that is behind. `remove_unordered` puts the last one there, at once. Once `m.entries` is sorted, a map doesn't find its keys any more, so sort a copy |
| `sort` | `sort(edit xs)` for numbers and texts, `sort_by(edit xs, key)`, `sort_with(edit xs, before)`. What is equal keeps its order. `search(xs, x)`: the first place in a sorted list that is not less. `reverse(edit xs)` |
| `text` | `out.add_number(n)` for every kind of number, a float with the fewest digits that read back as it, `out.add_fixed(x, 2)` with the nearest two digits, and of two that are as near the even one (it takes less than 20), `out.add_hex(n, 8)`, `out.add_char(c)` in UTF-8. `to_u64(text)` takes only digits, `to_i64` and `to_f64` also a sign, and all give a number, or `NotANumber.NoNumber` or `.TooLarge`. `index_of(text, what)` or `Absent.NotFound`, `starts_with`, `ends_with`, `split(text, by)` gives `Part`s, and `trim(text)` one: `text[p.from..<p.to]`. `out.said(a, b, c)` adds three texts, `join(texts, by)`, `is_space(c)`, `is_utf8(text)`, `char_size(text)` |
| `pool` | `Pool[T]`: `let id = p.insert(x)`, `p.at(id)` gives its number in `p.places`, or `Stale.Gone`: `p.places[i].value`. `p.get(id)` gives a copy, `p.has(id)`, `p.remove(id)` gives it back. `p.count` is how many there are. An `Id` that is out of date is noticed, also in another pool or a copy |
| `heap` | `Heap[K, V]`: `h.push(k, v)`, `h.pop()` gives the `Item` with the smallest `key`, or `Empty.Nothing`. Before that it is `h.items[0]`, if `h.items.len > 0` |
| `bits` | `Bits`: `b.set(n)`, `b.unset(n)`, `b.has(n)`, `b.count()`, `b.next(from)` or 0xffffffff, `b.join(other)`, `b.keep_common(other)` |
| `floats` | `copysign(x, sign)`, `bits16_of(x)`, a float of 16 bits, rounded once |
| `line` | `Line[T]`: messages from one of the [tasks](threads.md#tasks) to another |

- A law is given only maps, pools and heaps that are in order. For a record of your own, where `each` can't say all that has to hold, write `fn tidy(edit r: R)` beside it: it puts right what a law is given.
- What a map, a sort and a pool ask of any type is there for your own functions too: `hash(x, seed)`, `<` between texts, `rank(x)`, which is a `u64` in the order of `x`, and `unique()`, a number that nothing else in the process gets. A `fork` copies what comes next, too: there, start with `secret()`.
- `secret()` is a `u64` from the system that nobody can guess, to start a hash that strangers can't fill with collisions. In a law it is any number.
