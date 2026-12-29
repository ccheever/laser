# Log of the Rust version

rustc 1.97.0, edition 2024. Line numbers are those of the finished files.

## Builds

1. All five source files at once: compiled without an error or a warning, and was the right version already. `check.py` refused it (see below), a corrected copy of the check passed seeds 1 to 5.
2. The same after `rustfmt`, plus an `#![allow]` with a reason for one clippy lint (`missing_safety_doc`). No change in what it does.

The tests compiled and passed the first time as well, optimised and not.

## What the compiler refused

Nothing. That isn't because the borrow checker had nothing to say, but because the shape was chosen beforehand so that it wouldn't: numbers into tables everywhere, no reference stored in any value. The price is in the next section. I wrote this log at the end, since there was no refusal to write down on the way.

## Detours that the language forced

- **A hash table of my own, about 110 lines** (`object.rs:112-224`). By far the largest. The names lie in the document's text, and `std::collections::HashMap` wants keys that it can hash and compare by themselves. A key that is a place in another table can't do that. The interface that would allow it (`raw_entry`, `HashTable`) isn't in stable std, and crates were not allowed. The alternative was a copy of every name as `Box<str>`. With `hashbrown` this would be some 15 lines.
- **Places instead of references** (`Span`, `document.rs:45`). A value can't hold a `&str` into the text that the same document owns. So each value has start and length, every access checks bounds again, and there are casts from `u32` to `usize` and back all over (13 `as usize` in the two table files, and `narrow` for the other way). The compiler no longer knows that a span belongs to this text and not to another table: `Number`, `String` and `Array` all carry the same `Span`, and mixing them up would compile.
- **Text and hasher handed through** (`Names`, `object.rs:19`). An `Object` can't get at its own names, so `find`, `insert` and `remove` all take a second thing that says where names are. That is the consequence of the point before.
- **Split borrow, three times** (`document.rs:212`, `document.rs:227`, `parse.rs:145`). There is a method `self.names()`, but it borrows the whole document, and at the same moment `self.tree.objects` is needed as `&mut`. So the struct is written out by hand each time, field by field. The method serves only `find`.
- **`mem::replace` to grow the table** (`object.rs:176`). Going over the old slots while entering them in the same `self` isn't possible.
- **Undoing by hand** (`document.rs:134-137`). A refused `json_set` has to leave nothing behind: four tables are cut back to the lengths they had. Forget one and nothing warns.
- **Decoding in place by index** (`parse.rs:202`, `parse.rs:209`). Reading from and writing to the same buffer as two slices isn't possible, so it goes by `copy_within` and `encode_utf8` into `text[end..]`. Both check bounds that can't be exceeded.

## Detours that were my choice, not the language's

- `json_set` puts the name into the text before it knows whether it is needed, and cuts it off again if not (`document.rs:207`, `document.rs:218`), because `insert` takes a member with a place.
- `write` looks at the innermost open value twice, once for the next item and once for the bracket (`write.rs:34`).
- `json_write` takes the buffer out of its box and puts it into a new one (`lib.rs:174`): one small allocation per call.
- `json_remove` takes time in proportion to the size of the object: members move up, and all numbers in the index are corrected.

No clone and no extra pass over the text, except that UTF-8 is checked in a pass of its own before parsing.

## `check.py` is wrong in one place

`{"a":"\ude00","a":1}` has half a surrogate pair. SPEC.md refuses that without exception. `check.py` expects it to be accepted: `json.loads` throws the first value of `a` away before `look` sees it. It happens in 3 to 6 of 20,000 documents, so seeds 1 to 5 all stop there (seed 1 at number 432). I kept to SPEC.md and didn't change `check.py`. With `object_pairs_hook` checking the values that are thrown away too, all five seeds pass.
