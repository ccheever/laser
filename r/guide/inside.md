# Working on Laser S

[The guide](../README.md) comes first.

It was called Laser R until 2026-12-22, so the folder, the file names and some messages still say R. [LLP 0068](../../llp/0068-laser-s.rfc.md) says what it is for, and its parts how each piece came
about and what it is worth.

`python3 -B tests/test.py` runs everything once, in a few minutes. It needs Python 3.9 and `clang`. `check` and `stops` also need `cargo install kani-verifier`, and blocks need `lake build` in `blocks/`.

| | |
| --- | --- |
| Reading a program | `syntax.py`, `program.py` for declarations and types, `names.py`, `naming.py` for what a word means in its file, `generic.py` for one text for many types, `keys.py` for what a map asks of a key |
| What functions do | `body.py`, `jumps.py` for a `match` at the end of a loop, `places.py`, `lists.py`, `reals.py`, `halves.py` for floats of 16 bits, `lanes.py`, `special.py` and `x86.py` for single instructions, `share.py`, `once.py` and `adds.py` for several cores |
| Facts | `every.py`, `each.py` for what a record says of its lists, `counts.py`, `change.py` |
| C | `laws.py`, `rt.h`, `runner.h`, `units.py` for several C files, `kept.py` for what is known from before, `fold.py` for copies that are equal in C, `targets.py` for other machines, `bind.py` for what C and Rust need to call it, `fromc.py` for constants from C, `show.py`, `promised.py` and `leads.py` for what a function promises with `ships` |
| Fast loops | `own.py` and `roomy.py` write down plain loops, `lower.py` blocks, `asm.py` those with instructions. `judge.py` asks the checker, which is `blocks/`. `tests/planted.py` makes mistakes in all this |
| The prover | `stops.py`, `question.py` for what it is asked, `stands.py` for the last lines, `content.py` and `points.py` for elements, `guess.py`, `folds.py` and `pure.py` for what functions give, `products.py`, `lawful.py`, `bounded.py` and `check.py` for laws, `race.py` and `remember.py`. `clock.py` limits how long a proof may work, `until.py` is `--within`, and `beside.py` starts a process for something else meanwhile |
| `same` | `same.py`, `ir.py` for what Clang makes of the two bodies, `terms.py` |
| JavaScript | `js.py`, `js_units.py`, `js_laid.py` for objects and columns, `js_types.py`, `js_ts.py`, `js_glue.py`, `js_wasm.py`, and `one/js/bridge` is the part for Ibex |
| `std/` | the library, in S, with its laws in `std/laws` |

`judged.py` is what happens around a judged loop. **From source to a core that the checker reads, `lower.py` and `own.py`, is the step that nobody proves**, and both sides of a proof go through it. So whoever changes how `body.py` finds a type
changes it there as well, and runs `tests/lowered.py`, `tests/loops.py` and `tests/caught.py` with new seeds.

**The prover never gets the plain address of an element whose index nobody knows,** nor that of an array in there, which has no `&` in C. CBMC takes some of these apart wrongly, and then what is written there is lost. `unsure_of` in `content.py` tells which ones,
`AWAY` in `question.py` hides how they came about, and [LLP 0068.023](../../llp/0068.023-every-proof-confirmed.rfc.md#an-address-that-cbmc-takes-apart) has the reason. If you write a place in a new way, run
`tests/any_element.py SEED 400`, which makes promises that such a write breaks, and `tests/any_element.py --questions`, which looks for such addresses in the C.

**The prover reads C by itself, and not always as Clang does.** So it isn't enough that the C for the prover and the C that ships give the same when both are compiled. If you write an operation in a new way, run `tests/lanes_proved.py SEED`: it asks the prover if what the processor gives can come.
