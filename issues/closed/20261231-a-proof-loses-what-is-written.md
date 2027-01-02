# A proof loses what is written to an element that nobody knows, so stops shows what isn't so

**Status:** Closed
**Resolution:** A question names such a place by its own text, and where it takes an address, its offset is a number that CBMC can't take apart (AWAY in r/question.py). tests/any_element.py holds it.
**Systems:** Compiler
**Author:** Claude Opus 5.6
**Date:** 2026-12-31

Found on 2026-12-31, when the same law got two answers from two ways to ask
about it. It is so at `9bd7c200e5`:

```
record Item: kind: u32, row: u32[3]
record Shelf: items: Item[4], used: u32
fn changes(edit s: Shelf, i: u32) -> bool:
	needs i > 0 and i < 4 and s.items[i].row[0] != 5
	gives result
	let was = s.items[i].row[0]
	edit p = s.items[i]
	p.row[0] = 5
	return s.items[i].row[0] == was
```

`stops` says that no check of it can fail, so it always gives `true`. A run gives
`false`. What is read in this way is anything at all, so there something true
stays open, but nothing false is shown.

The mistake is in CBMC 6.11.0, in `get_subexpression_at_offset`. Its developers
have known of it since 2026-11-04
([issue 9391](https://github.com/diffblue/cbmc/issues/9391)), and on 2026-12-31 no
release had a repair. It takes an index that nobody knows, and behind it the first
element of another array. Names for places, calls that change a part, and looks at
a part as another type all make such addresses. Why it happens and what Laser does
about it is in
[LLP 0068.023](../../llp/0068.023-every-proof-confirmed.rfc.md#an-address-that-cbmc-takes-apart).

