# The prover could look into inline functions that change something, if writes through a lent piece came back

**Status:** Open
**Systems:** Laser S
**Author:** Charlie Cheever
**Date:** 2026-12-29

`stops` treats a call that changes what it is lent as a wall, also when the
function is an `inline fn`. So a proof can't use `send` and `next` of
`r/std/line.lsr` when it is about what a message says.

Tried on 2026-12-29: `clear` in `r/stops.py` also says yes when
`d[6:] == ("inline",)`. Then `one/tasks/permission`, written with `send` and
`next`, is proved, and an `edit x: u32` or an `edit p: P` comes back rightly.
A lent list doesn't: what is written through it never reaches the caller.

```
inline fn first(edit xs: u32[], x: u32):
	if xs.len > 0: xs[0] = x
fn wrong(edit xs: u32[]):
	if xs.len < 5: return
	let was = xs[2]
	first(edit xs[2..<4], 3)
	assert xs[2] == was        // false, and `stops` took it for proved
```

So the change was dropped: a prover that is wrong is worse than a wall. Whoever
takes this up has to bring back writes through a lent list or a piece of one
first (`enter` in `r/stops.py` does so for calls it doesn't look into), and then
let two attackers of different families at it.
