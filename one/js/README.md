# Laser S for JavaScript

LLP 0068.001 says what JavaScript hands to a function of Laser and what it gets back. This folder has what does it, what tests it, and what it
costs.

[LLP 0068.012](../../llp/0068.012-one-program-with-javascript.rfc.md) has all rules, what the tests found and what is missing. This page says where things are and what was measured for LLP 0068.001.

**By the table of LLP 0068.001 one line still fails:** an empty list takes 1.8 to 2.2 times as long as copying, where 1.1 was allowed. For 10 objects against Ibex's record view, where it had failed before, the answer is now undecided. The RFC says: "If 1 fails, keep `serde` and Ibex's record
view." Charlie Cheever decided before the measurement that reading in place stays.

The prototype from before (`src/`, `eager.c`, `run.txt`) is still here, because the numbers in the RFC are from it.

| | |
|---|---|
| `../../r/js.py`, `js.h` | `laser.py build FILE.lsrr --js -o OUT.dylib`: one door of the same form for each `pub fn`, and a text that says what goes through |
| `bridge/` | a Rust crate that opens such a library and makes its functions callable from JavaScript in Ibex |
| `bridge/rows.lsrr` | the functions that the tests and the clock call |
| `../../r/js_wasm.py`, `js_wasm.mjs`, `js_wasm.h` | `laser.py build FILE.lsrr --wasm FOLDER`: the same functions for Node and browsers |
| `bridge/tests/` | `same.rs` holds the quick way against the slow one, `table.rs` runs the table in `../../r/tests/js`, `stops.rs`, `node.mjs` and `jsc.mjs`, and `mistakes.py` looks whether these notice anything |
| `bridge/examples/run.rs` | runs a module of JavaScript in Ibex, with libraries |
| `share/` | the race of LLP 0068.012: `share.py` against C, WebAssembly by hand and JavaScript, with the numbers in `share.txt` |
| `clock.py`, `node-clock.mjs` | what a call costs. The numbers are in `clock-1.csv` to `clock-3.csv`, `clock.txt`, `node-clock.csv` and `node-clock.txt` |

## What is measured, written down before the first measurement

The limits are those of rows 1 and 2 of the table in the RFC. "Copying" is what somebody would write by hand today: `from_js_with_limits::<Vec<Row>>`
with a derived `Row`, and the same sum in Rust. "The view" is Ibex's `ArrayView::iter_records`. All of them are called from Rust with the same
list from the same heap, `laser_js::call` too, and that one includes everything that a call from JavaScript does after Ibex has found the function.
All are built with the same settings (release, thin LTO, one unit), and the library with what `laser.py` always uses (`-O3`).

| workload | what | limit |
|---|---|---|
| `total` and `count`, 1,000 objects | `{ id, price, qty, active }`, small whole numbers, all of one shape | at most 0.1 of copying, and at most 0.65 of the view |
| `total` and `count`, 10 objects | the same | at most 0.2 of copying, and at most 1.0 of the view |
| `total`, 0 objects and 1 object | the same | at most 1.1 of copying |
| `total`, 1,000 and 10 objects, the last one made in another order | the quick pass sees all of the others for nothing | at most 1.1 of copying |
| `total`, 1,000 and 10 objects, each with one more field that holds an object | the quick pass gives up at the first | at most 1.1 of copying |

Without a limit, to know what they cost: the same sum over a piece of the list (which gets flat records), `money` over 1,000 objects with floats,
a call with two words, a typed array of 1,000 floats, a stop, and the same functions called from JavaScript beside the same loop in JavaScript.

The rule: thread CPU time. 41 rounds; in each round every way has one turn, and the first one is another one each time. One turn repeats the call for
about 100 microseconds. For each round there is the ratio of two ways in that round. What counts is the median of these 41 ratios with the interval
from the 14th to the 28th, which holds the true median in 97 of 100 cases. The whole is run three times, as a process of its own each time. A limit
is met if the upper end of the interval is not above it in any of the three runs, and missed if the lower end is above it in any of them. Anything
else is undecided. A second copy of the library, loaded from another file, runs beside the first. If that differs from the first by more than what
somebody wants to conclude, there is no conclusion. All single numbers are in the CSV files, also those of runs that went badly.

## What came out

The table is `clock.txt`, made by `clock.py` from the CSV files. Shown is Laser's time as a part of the other's: the medians of the three runs, and
in brackets the lowest and the highest end of the three intervals. The bridge is that of LLP 0068.012. The one before it had missed three of the limits and the two lines with a typed array.

| workload | against | limit | run 1 / 2 / 3 | lowest and highest | |
|---|---|---:|---|---|---|
| total of 1000 objects | copying | 0.1 | 0.062 / 0.071 / 0.061 | [0.060, 0.072] | met |
| total of 1000 objects | the view | 0.65 | 0.341 / 0.460 / 0.334 | [0.331, 0.469] | met |
| count of 1000 objects | copying | 0.1 | 0.058 / 0.064 / 0.066 | [0.057, 0.067] | met |
| count of 1000 objects | the view | 0.65 | 0.397 / 0.463 / 0.502 | [0.365, 0.521] | met |
| total of 10 objects | copying | 0.2 | 0.097 / 0.098 / 0.094 | [0.093, 0.113] | met |
| total of 10 objects | the view | 1.0 | 0.773 / 0.720 / 0.765 | [0.719, 1.094] | **undecided** |
| count of 10 objects | copying | 0.2 | 0.099 / 0.096 / 0.095 | [0.093, 0.115] | met |
| count of 10 objects | the view | 1.0 | 0.878 / 0.933 / 0.846 | [0.844, 1.255] | **undecided** |
| total of 0 objects | copying | 1.1 | 1.836 / 2.232 / 1.875 | [1.832, 2.234] | **missed** |
| total of 1 object | copying | 1.1 | 0.216 / 0.227 / 0.221 | [0.214, 0.233] | met |
| total of 1000 objects and the last is odd | copying | 1.1 | 0.846 / 0.835 / 0.841 | [0.821, 0.849] | met |
| total of 10 objects and the last is odd | copying | 1.1 | 0.960 / 0.931 / 0.953 | [0.926, 1.003] | met |
| total of 1000 objects with an object in them | copying | 1.1 | 0.066 / 0.050 / 0.062 | [0.050, 0.067] | met |
| total of 10 objects with an object in them | copying | 1.1 | 0.099 / 0.098 / 0.097 | [0.091, 0.099] | met |
| total of 1000 objects with a typed array in them | copying | 1.1 | 0.060 / 0.062 / 0.061 | [0.050, 0.067] | met |
| total of 10 objects with a typed array in them | copying | 1.1 | 0.087 / 0.088 / 0.092 | [0.087, 0.093] | met |

- **An empty list costs 12 ns, and copying 6.** About 3.5 ns of that are the way into C and back out of a stop.
- **For 10 objects** Laser took 0.72 to 0.93 of the view, but some intervals end at 1.09 to 1.26. The clock of the machine has two speeds, and that decides it.
- A field that nobody asked for costs nothing any more, whatever is in it, because nobody looks at it.
- A list whose last object is odd takes 0.84 to 0.96 of copying. Before it was 0.62 to 0.89, because then serde did it, and now a reader for all types does.

`node-clock.txt` has the numbers for Node from the same day, and `share/share.txt` has more of them.

## A stop

`stops` ends a program. In a library for JavaScript it does `_longjmp` to the door through which the call came in. That is safe here because only C
that `laser.py` wrote lies between the two: no Rust frame, no destructor, no lock. Each block of a growing list is on a list of its call, and the
door gives back what is left there. A function that may call itself looks at each call if 512 KB of the stack are left (or half of a small one), and
stops otherwise. In WebAssembly `stops` calls out to JavaScript, which throws; that leaves the frames behind, and the `.mjs` sets the stack back.

The other way would have been a result to test after every call inside of the library. It needs no `setjmp`, but costs something at each call, and
every function would have to be compiled in another way.

## Read in place

`js_laid.py` compiles a function a second time if it takes a list of records whose fields are all words of up to 32 bits, floats or booleans. In that
version a list has the type "laid", and all that is allowed with one is `xs[i].field`, `xs.len`, `for x in xs`, a copy of a whole `xs[i]`, and
handing it on to a function for which the same is true. Anything else, and the version is thrown away, also for a function with blocks. Its loops do
one turn at a time. The bridge has both doors, and takes the second if every such list of a call passed the quick pass.

## To run it again

```sh
cd one/js/bridge
cargo test --release --offline --features shared -- --nocapture --test-threads 1     # rows 3 and 4 of the RFC, 10,000 stops, and the table of LLP 0068.012
node --expose-gc tests/node.mjs                         # what only Node has, and JavaScriptCore
COLLECTING=100000 cargo test --release --offline --features shared --test same collecting -- --nocapture --test-threads 1        # row 4 with as many lists as row 3
python3 -B tests/mistakes.py                            # about an hour. Writes tests/mistakes.txt
python3 -B ../clock.py                                  # two minutes, writes clock-*.csv and clock.txt
node ../node-clock.mjs
```
