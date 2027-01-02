# What a call gives about an element of a large array is not known afterwards

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2027-01-02

`stops` and `check` don't believe what a function `gives` about an element that
it was lent, if the array has more than 16 elements:

```
record Disk: word: u32, on: bool
fn bell(edit d: Disk):
	gives d.on
	d.on = true
pub fn after(edit ds: Disk[32]):
	edit d = ds[1]
	bell(edit d)
	assert d.on
```

`the assert is false`, and with `Disk[16]` it is shown. `ds[1].on = true` in
place of the call is shown with both. So a true program is refused, and no
false one is taken.

[observed] Such an array is one number for the prover (`vague` in
`r/stops.py`). The call works on a copy of the element. After the call `enter`
makes the element in the array anything, and what the function gives is said of
the copy alone.

[inferred] The copy can be put back there. In `enter`, where it says
`self.moved(p.near, p.span)` for what isn't exact:

```
self.put_element(p, c) if self.whole_element(p) else self.moved(p.near, p.span)
```

[observed] With that line, tried in a copy of the compiler, the program above is
shown, and these stay open, as they must: another element `ds[j]` if `j` may be
`i`, and a field that the function changes and says nothing of. It isn't in, as
it decides what is believed, so it wants its own tests and hunters.

Until then, lend the element to a function that does the work, as there it is a
place of its own: `fn use_disk(edit d: Disk): …`.

Found on 2027-01-02 in a driver for a row of 32 devices.
