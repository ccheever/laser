# Two cases of a sum may have the same number when it only goes out to C

**Status:** Open
**Systems:** Compiler
**Author:** Claude Opus 5.6
**Date:** 2026-12-31

```
sum Fault:
	Full = 1
	Locked = 3
	Broken = 3
pub fn give(x: u32) -> Fault:
	if x == 0: return Fault.Full
	if x == 1: return Fault.Locked
	return Fault.Broken
```

`laser.py build fault.lsr -o fault.h` writes `Fault_Locked = 3u, Fault_Broken = 3u` and ends with exit 0, so C can't tell the two apart. `check` says nothing either.

With `pub fn take(x: Fault)` the same sum is refused: "two cases of Fault have the same number, so C can't say which one it means". That test stands where C hands a number in (`case` in `r/program.py`, and `r/bind.py`). It belongs where the sum is declared.

It comes up when two branches each add a case with the next number and somebody joins them by hand. Found while looking at merges, LLP 0068.042.002.
