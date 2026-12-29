# Log: a JSON library in Laser S, written with only the guide

## Until the first right version (3 builds)

**Build 1, refused.** `for c in text[1..<size]:`, `for m in d.open[first..<d.open.len]:` and `for edit x in d.index[a..+n]: x = NONE`.
Message: `` `for` goes through a list that has a name, so give this one a name first: `read xs = ...` ``. The guide says "`for x in xs:` goes through a list, a piece or an array", so a
piece should do. Works with a line `read rest = text[1..<size]` before it. A detour, three times (now text.lsrr `char_size`, doc.lsrr `remove_member`, read.lsrr `close_array`). The
message says exactly what to write, and all three came at once, so it cost one minute.

**Build 2, refused.** `Member()` and `Node()` for a record of zeros: `Member also needs from, hash, to, value`. The guide shows `Tree()` ("a list that is left out is empty") and
`var x: T` ("starts as zeros"), so I took it that a word that is left out is 0. It isn't. For a blank value in the middle of an expression I now need a name and a line:
`var blank: Member`, then `d.members.add_many(room, blank)`. Same for `Member(from:, to:, hash:)`, which has to say `value: 0`. The guide should have a sentence on it.

**Build 2, refused.** `at = skip_space(text, try string(edit d.text, text, at))`: `a list or a piece is used here, and what comes after it in the same line may change a list`.
That can't happen: `text` is a loan of its own, and `d.text` can't be the same place, because that is what the door looks at. Two lines instead of one.

**Build 3** was right, as far as the test can tell: the repaired check.py passes it with seeds 1 to 5. 11 builds in all, 4 of them refused.

## check.py had a hole, and it was not the language's fault

`{"a":"\ud800","a":1}` has half of a surrogate pair in it, and SPEC.md refuses that. check.py let Python read it, which drops the first `a`, and only then looked for halves in what was left. So
it wanted such a text to be accepted, and all five seeds found one. The library stayed as SPEC.md says. check.py has been repaired since then by whoever wrote it, and the library passes it with
seeds 1 to 5, 20,000 documents each. Nothing had to change here.

## Facts for `stops`

First list, without any fact: 20 of 45 functions fail no check (5 s). What I tried on small files, because the guide doesn't say:

- `gives` on a function that can fail works, and means *if it didn't fail*. Also `gives result.a < xs.len` for a record. Good, but the guide should say so.
- **There is no word for *before*.** `gives d.xs.len >= old(d.xs.len)`: `there is no function old`. The tool guesses by itself that a list is not shorter after a call, and that is enough
  nearly everywhere, but not for a function that calls itself. So `value` in read.lsrr has a parameter `waiting` that does nothing in the finished program: its caller hands over how much of `d.open`
  has to be left, and `gives` says that it is. A word for *before* would make it go away.
- 512 levels are allowed, and `value` and `many` called each other, so that made 1,026 calls, and the limit is 1,000. They had to become one function. That turned out clearer, by luck.
- Half-finished things don't go together with `each`. Version 1 added the node of an array first and filled it in at the end, and took back what was read if the text was wrong. To take back,
  nodes have to go after items (items lead to nodes) and items after nodes (nodes lead to items). Now a node comes after what is in it, and `json_set` reads into a document of its own
  and grafts it (doc.lsrr `graft`). It costs a copy and about 20 lines where `truncate` five times would do elsewhere. What I like about it: a wrong text can't change anything, one sees that.
- Even in `graft` there is a circle: nodes lead to items and items to nodes, so all nodes are added blank first and written a second time at the end.

**Build 5, refused.** The same as in build 2, `skip_space(text, try string(edit d.text, text, from))`. One forgets it, because nothing is wrong with it.
**Build 7, refused.** `keep` in `for x, i in new.items:`. Message: `` `keep` stands at the start of a loop ``, three times and then the same three again. It does stand there. What is meant is
that such a loop can't have one. Works with `for i in 0..<new.items.len:` and `new.items[i]` (doc.lsrr `graft`, three loops). The guide doesn't say it, and the message leads the wrong way.

**`stops` forgets the other words of an element.** After `d.nodes[v].to = x` it no longer knows what `d.nodes[v].kind` is, so everything after it "is called without what it needs". I looked for the
mistake in my facts first. Six small functions showed it: writing the whole element is fine, writing one word of it isn't, also not through `edit n = d.nodes[v]`. So now I copy the node, change the
copy and put it back (doc.lsrr `add_member`, `remove_member`). The smallest program:

    sum Kind: Null, Object
    record Node:
    	kind: Kind
    	from, to: u32
    record D:
    	nodes: Node[+]
    fn four(edit d: D, v: u32):
    	needs v < d.nodes.len and d.nodes[v].kind == Kind.Object
    	let n = d.nodes[v]
    	d.nodes[v].to = n.from
    	assert d.nodes[v].kind == Kind.Object          // stops: the assert is false. It never is

**Order that the prover wanted.** `json_set` first makes room for the member and then grafts its value, because after `graft` nobody knows any more that `v` is an object. That is as good as the
other way round (doc.lsrr `member_named`), but for a moment the new member has the value 0.

**Facts that say what the program knows.** `value` takes `open, said: u32`, two numbers which are only there for `needs` and `gives`: how much of `d.open` and `d.text` belongs to those around it. They
go into every call of the finished program too. In `write_value` the stack of steps had to become a record `Path` with the number of nodes beside it, because only a record can have an `each`.

**Two facts in one line:** `gives result <= text.len and result - from == all.len` makes the caller fail: `the result does not fit`, in the line of the fact, listed under the caller. The fact itself
is computed with checks, so it also needs `result >= from` in front. Right, but it took a second look to see whose mistake it was.

**Waiting.** On this machine (load 40 to 60) six functions had no answer in the 10 s that are the default. With `--seconds 100` they have one, but a round takes minutes, and what is slow is
always what grows two lists of the same document in one function.
## Laws

- `fn make_string(edit plain, spaced: u8[+], …)` lends only `plain` for changing. For types the comma groups, for `edit` it doesn't. Message: `this list may not change`, 27 lines of it, each at a
  place where the list is used, and none at the parameter where the mistake is.
- **`ask` crashed** with a Python traceback, `ValueError: invalid literal for int() with base 0: '07'`. It collects numbers out of the source with a pattern, and mine was inside of a string,
  `"-0.50E+07"`. Smallest program: `law seven(x: u8): assert "07".len == 2` (the assert on a line of its own). Only `ask`, not `build`. Now the law says `E+70`.
- `(first - 0xd800) * 0x400` with `first: u16` is worked out as `u16` and doesn't fit. That is what the language says, and `ask` found it in 9 ms, with the numbers. But it wrote `in add_char, called at
  laws.lsrr:160`, and add_char had not begun yet: the sum was the argument.
- `ask --blocks` was the best tool of the day. It showed that my law about `json_set` never set anything but a digit, so three loops of `graft` had never run, and that `string` looked for a quote that both
  callers had seen already (now a `needs`).
- `ask` starts one process for each law, 22 here, whatever the machine is doing. There is no option for fewer. I named at most six laws at a time.
- The guide says that a door "stops at a null". With length 0 it doesn't, which is what one wants. The guide should say so.
- **`doubt` believes any law name.** `doubt h.lsrr no_such_law --in h` says `Nothing gets here` for every line and `0 of n small mistakes are noticed`, where `ask` says `there is no law no_such_law`. My
  shell had handed over six names as one, and for a moment I thought that my laws were worthless.
- `doubt` found real gaps: no law would have noticed `01`, `1x` or `nulx`, two names with one hash, or an old document that is still there after a wrong text. All have a law now. What it still lists
  is mostly about speed (index or no index, 16 bytes at once or not), and there it can't know better. It used about nine cores for a while, also with four laws.
- The crash with `07` came back in the most natural test there is, `"00179-+..eE"` as a set of characters for numbers. It is `"17900-+..eE"` now, for no other reason.

## Every detour that the language or `stops` asked for (final lines)

| Where | What | Elsewhere |
| --- | --- | --- |
| text.lsrr:39, doc.lsrr:142, read.lsrr:173 | a name for a piece before `for` can go through it | none |
| read.lsrr:134 | the call that may grow a list gets a line of its own | one line |
| doc.lsrr:86 | `var blank: Member`, because there is no value *all zeros* | `Default` or `{0}` |
| doc.lsrr:86 to 88 | a list can't be told to append a piece of itself, so I didn't try: blank members first, then a loop | `extend_from_within` |
| doc.lsrr:110 to 117, 133 to 140 | copy the node, change it, put it back, because `stops` forgets the words beside the one that was written | `n.to += 1` |
| doc.lsrr:156 to 171 | all new nodes are written twice, because items lead to nodes and nodes to items and both have to be right at any time | once |
| doc.lsrr:158 to 167 | loops by number with `keep` for the length, because `for x in` takes no `keep` | `for x in` |
| doc.lsrr:129, json.lsrr `json_set` | the member comes before its value, because after `graft` nobody knows that `v` is an object | either order |
| read.lsrr:140 | `open, said`: two parameters only for facts, because there is no word for *before* | none |
| read.lsrr:140 | arrays and objects in one function, because 2 times 513 calls are more than 1,000 | free choice |
| write.lsrr:40 | a record around the stack of steps, only so that it can have an `each` | a plain list |
| write.lsrr:70 | an arm that never comes, because a step can't say that its node is an array or an object | same in Rust |
| text.lsrr `hash_of` | no secret in the hash, because nothing gives a random number without a file in C | the standard map has one |

The last one has a price: 505 KB of names that are chosen to collide take 1.2 s to read, and it grows with the square. So a text of 1 MB made for this misses the 100 ms of SPEC.md. Every other text of 1 MB that I
tried takes 0.1 to 5 ms.
