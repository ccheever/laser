# The JSON reader in S against the one in Rust

Row 7 of the test in LLP 0068.002. Written down on 2026-12-23 before the first measurement. Both programs were written by fresh agents from the same `SPEC.md`, and neither knew that there would be a race.

**Work**, always through the C interface. The texts are made by `texts.py` with a fixed seed:

| | Text | What is done |
|---|---|---|
| `numbers` | 1 MB of pairs of long decimal numbers in nested arrays | read |
| `posts` | 1 MB of nested objects with text in several scripts, escapes, links, small numbers | read |
| `rows` | 1 MB, 9,000 objects that all have the same eight names | read |
| `prose` | 1 MB in 200 long strings | read |
| `small` | one object of 180 bytes, 2,000 times | read |
| `wide` | an object with 10,000 members | every name looked up once |
| `edits` | the same | 1,000 members replaced, 1,000 added, 100 removed |
| `out` | `posts` | written |

**Rule.** 41 rounds. Each round does each piece of work with S, with Rust and with a second copy of the Rust in random order, and takes thread CPU time. Reported is the median of S / Rust with its 95% interval, and the same for the
copy as a control. S passes a line if the upper end is at most 1.10. Memory is the most that a process of its own had at one time after `numbers`, `posts`, `rows` and `prose`, five runs each, less what it had before.

**Rust** is built with `-C opt-level=3 -C codegen-units=1 -C lto=fat -C panic=abort`, and S with `laser.py build`. No program is changed for the first table. What is changed after it is said.
