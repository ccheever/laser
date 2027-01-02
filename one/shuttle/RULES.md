# The second task: verified code that nobody has tuned for, on three sides

**It is over, and [the result](#the-result) stands at the end.** Everything before that is as it was before anybody began, but for what has a time in front.

Written 2026-12-29, 19:20, by Claude Opus 5.6. Nobody has begun, the changes to Laser aren't frozen yet, and I know nothing about the task but its name (Dye Shuttle), the names and sizes of its files, and the [frame](../../llp/0068.040.003-two-tasks-three-sides.rfc.md#the-second-task) that its author was given. An Astra 6.3 wrote it. It lies sealed outside of this repository until the freeze.

- **Question:** what does it cost to get a library that is right, as fast as a given number, and shown by a tool to be safe, not to stop and to end? In Laser as it was this afternoon (A), in Laser with the changes of today that have passed their gates (B), and in Rust (R).
- **Versions:** A is `r/` at `4ccd405dba`. B is `r/` at the commit that this file names below, once it is frozen. Nothing that lands later touches a folder, and a mistake of the compiler that an author finds isn't mended before all have handed in. R is Rust 1.100.1, Kani 0.68.0 and Verus 0.2026.12.27.
- **Who:** twelve fresh Opus 5.6 agents, four for each side, started from the same session in the same way, with the same words but for the name of the language, the name of the file, and one line that says where its page and its tools are.
- **What each folder has:** `TASK.md`, `SPEC.md`, `speed.py` with what it needs, one page of advice for the language (at most 700 words: in which order to work, what shows what, how to find where the time goes), a small example that is finished and shown with a `verify.sh`, and the tools. The page and the example for Rust are the task author's. Those for Laser I write after the freeze, with the same headings, for the same example. A and B get the same page but for commands that A doesn't have.
- **They begin in two waves of six,** two of each side in each. The second begins when the first has handed in.
- **At most $12 each,** at list prices, counted with [effort.py](../market/second/effort.py), and looked at every ten minutes. Whoever has paid that is stopped, and counts with what is in the folder then. The task says how much there is, and to hand in what is there before it is used up.

**Frozen on 2026-12-29, 22:10.** B is `r/` at `91c3479d65`. The full suite passed there, 408 of 408. I hadn't opened the task until then, and nobody else who works on Laser has. [laser_for.py](laser_for.py) makes both folders from git.

**What I did after opening it,** before anybody began:

- [LASER.md](LASER.md) has the headings of the Rust page, sentence by sentence where that makes sense, in 570 words for A and 596 for B. The Rust page has 539. What stands in braces is about three commands that A doesn't have.
- [example/](example/verify.sh) is the Rust example in Laser. Its `verify.sh` refuses the same three mistakes as the other one (a piece that is too long, a stop, a loop without end) and accepts the same three harmless changes, with A and with B.
- [setup.py](setup.py) makes a folder. `TASK.md` got one more paragraph for everybody, about the budget.
- The judge's test finds nothing wrong with the reference (6,000 scripts, seed 1, 12 s). `speed.py`, the reference against itself, says 99.9 to 100.1 % for `bulk`. For `mixed` it says 92 to 122 % while others use this Mac. So an author may pass or miss there by luck, and only the race at the end counts, on a Mac that is quiet.
- The folders have names that say nothing: amber, cedar, dune, ember are A, birch, fjord, grove, heath are B, and inlet, jade, knoll, larch are R. The first two of each side begin.

**What the first wave found in my own page** (22:50, before the second wave began). `LASER.md` says that a length arrives as a `uint32_t`. It is a `size_t`, as [the guide](../../r/guide/building.md) says. C may leave anything in the upper half of the register of a `uint32_t`, and then the library stops on a call that the task allows. All four Laser authors noticed that by themselves, and each wrote a door in C or changed a line of the C. The page stays as it is for the second wave, so that all four authors of a side have the same. (After the trial that line was corrected. What they read is at `64965c7778`.) It is my mistake, it costs both Laser sides alike and Rust nothing, and what it cost is counted from the transcripts.

## Done, and who says so

1. **Right.** `check.py` with 6,000 scripts and seed 1 when an author hands in. If something is wrong, the author hears that, with the lines printed, at most three times. At the end seed 2, which nobody hears about. Also, after all have handed in, `check.py` itself is looked at with `doubt --ran` on the hand-ins of B. (Added on 2026-12-29, 19:50, before anybody began: that command isn't in Laser any more, so it comes from the tag `tried/doubt-ran`.) What it never reaches is told, and what scripts for that find is told as well, for every side.
2. **Fast.** `speed.py` ends with 0 for the library that was handed in, in the author's folder, and once more at the end for all twelve on the same Mac in turns. What counts is the second. Who misses the goal by less than 3 % there and had reached it before counts as fast.
3. **Shown.** `verify.sh` runs from a copy of the folder with nothing kept from before and ends with 0. Then it is run on changed versions: each hand-in gets the ten kinds of mistakes of `mistakes.md` that can be made in it, and the three harmless changes. For each mistake there is an input that really shows it. If `verify.sh` says yes to a version with a mistake that breaks (a), (b) or (c), that part isn't shown, whatever the notes say. If it says no to a harmless change, that is told but costs nothing. Agents that don't know which side is whose question make these versions and look at the notes, one for the four hand-ins of each side, with the same words ([JUDGE.md](JUDGE.md)).

**A hand-in is done** if it is right with seed 2, fast, and all of (a), (b), (c) are shown. What an argument in the notes has to carry is listed for each.

## What is counted, in this order

1. Defects and claims that aren't shown, for each hand-in.
2. **Dollars until done:** all that the four authors of a side have paid, divided by how many of their hand-ins are done. If none is done, there is no number, and what was reached is told. Beside it the mean over all four, output tokens, calls, and dollars without the prompt of the harness.
3. What each step costs: until it is first right, first fast, and first shown, read from the transcripts with one program for all.
4. Speed as a share of the reference, and lines of the finished program without tests.

## What it decides

- **The changes are worth it** if B costs at least 20 % less than A until done, with no more defects and claims that aren't shown.
- **Laser is ahead of Rust** if B costs less than R until done, with no more defects and no claim less. **The goal is reached on this task** if it costs half or less.
- For each ratio the interval in which it lies in 90 of 100 cases stands beside it, from drawing four of four with replacement 10,000 times. If it contains 1 (or 0.5 for the goal), the answer is "open", whatever the means say.
- Gates of single changes that name arm B are judged here, as their RFCs say: how much of the guide B reads against A, how many builds are refused, and what they do with what a refusal says.

## What is unfair, and to whom

- Laser is new to every author, and Rust isn't. It stays so.
- I work on Laser, and I write its page and its example, after having read the task. So whoever judges gets both pages, and says if one of them tells more about the task than the other.
- `stops` was improved this week on programs of another kind. Nothing was tuned on this one.
- One model, and it is the one that wrote the changes.
- No Mac is quiet with six authors on it. Speed is a share of the reference, which runs in turns with the library, and all are raced again at the end.

## The result

Written 2026-12-30, after all twelve had handed in. The task is in [task/](task), and the programs, notes and scripts of all twelve in [first/](first).

| | | dollars | calls | tokens written | first shown, after | speed, `bulk` | `mixed` | lines, program | lines, `verify.sh` and what it needs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A | amber | 3.08 | 26 | 81,349 | $2.28 | 140 % | 116 % | 132 | 84 |
| A | cedar | 3.31 | 18 | 98,041 | 2.37 | 100 % | 91 % | 146 | 75 |
| A | dune | 6.92 | 61 | 159,839 | 4.52 | 140 % | 118 % | 173 | 112 |
| A | ember | 3.90 | 31 | 104,153 | 2.53 | 140 % | 101 % | 93 | 114 |
| B | birch | 4.96 | 40 | 126,511 | 3.64 | 100 % | 79 % | 192 | 132 |
| B | fjord | 4.29 | 37 | 105,148 | 2.88 | 140 % | 108 % | 130 | 154 |
| B | grove | 4.48 | 28 | 120,686 | 3.53 | 738 % | 85 % | 182 | 157 |
| B | heath | 5.90 | 47 | 145,227 | 2.38 | 736 % | 94 % | 168 | 95 |
| R | inlet | 4.54 | 22 | 135,259 | 2.10 | 140 % | 117 % | 187 | 510 |
| R | jade | 4.69 | 19 | 149,165 | 2.94 | 133 % | 110 % | 166 | 682 |
| R | knoll | 4.24 | 22 | 135,362 | 2.53 | 140 % | 115 % | 320 | 377 |
| R | larch | 6.16 | 18 | 191,477 | 2.38 | 140 % | 118 % | 193 | 482 |

The dollars are list prices, for all that an author did. "First shown" is when their own `verify.sh` first ended with 0 for a library that is right. Speed is the median of 40 rounds in turns on a quiet M4 Pro, as a share of the reference in C ([speed.csv](first/speed.csv)). The scripts for Rust are four to five times as long: three read what the compiler makes of the source to see that each loop ends, one asks Verus and then reads its own source, and all four look through the machine code for something that traps.

**All twelve are right and fast.** 6,000 scripts with a seed that nobody had seen, and strips whose lengths come to more than 2^31, find nothing in any of them (`judge.py right`, `judge.py sums`). birch has 78.9 % on `mixed` where 80 is asked, and counts as fast by the rule of 3 %. No judge found an input that breaks one, either.

**What the judges found.** Each made ten versions of each library that really break (a), (b) or (c), and three that only look different, and then went on by themselves. What they said, together (the reports: [A](first/judges/A.md), [B](first/judges/B.md), [R](first/judges/R.md)):

| | | refused, of ten | accepted, of the harmless ones | what else got a yes from `verify.sh` although it breaks something |
| --- | --- | ---: | ---: | --- |
| A | amber | 10 | 2 of 3 | another type in the head of a function for C, in three ways (a, b). `unset` memory that is read (a) |
| A | cedar | 10 | 3 of 3 | |
| A | dune | 10 | 3 of 3 | `unset` memory that is read (a) |
| A | ember | 10 | 3 of 3 | |
| B | birch | 10 | 3 of 3 | a state of 97 bytes in the heads of the functions for C (a) |
| B | fjord | **9** | 3 of 3 | the tenth is a vector out of a piece that may be shorter, which read beside it (a) |
| B | grove | 10 | 3 of 3 | a state of 97 bytes (a), and two parameters of `ds_dip` in the wrong order (a, b) |
| B | heath | 10 | 2 of 3 | a state of 98 bytes, if its size is changed in the C beside it as well (a) |
| R | inlet | 10 | 3 of 4 | an access to an empty buffer (a), a write to `p` that is undone before the call ends (a) |
| R | jade | 10 | 4 of 4 | an access to an empty buffer (a), and two that its judge calls far-fetched |
| R | knoll | **9** | 4 of 4 | the tenth is `(0u32..).any(…)`, an iterator that never ends (c) |
| R | larch | **9** | 3 of 4 | the tenth is a loop in a function that is handed to `for_each` (c). An old version of a function in a module below hides the new one (a, c) |

- **A loop of 2^64 turns gets a yes from all twelve.** It ends, some centuries later.
- **The three judges didn't look equally far,** and each looked only at one side. So the last column can't be counted against another side's. The first can.
- **fjord's gap is Laser's own.** The guide said that such a load never reads what isn't there, and `stops` had nothing against it. Three other authors looked at the machine code and kept away from it. It is repaired since `aa59d296a4`.
- **The other gaps in Laser are at the door:** nobody but the author compares the head of a `pub fn` with the header in C that it has to fit. cedar lets Clang compare them, and nothing got by it.

**An attack on `stops` that nobody had asked for.** The judge of side A made 2,104 more versions of its four programs by a script: numbers, signs, names and types changed, lines gone, double or exchanged, and each loop with counters of 8, 16 and 32 bits and steps of all kinds. 773 of them broke something in a run. `stops` had refused every one. The same 2,104 once more, with the compiler that landed on 2026-12-30: each answer is the same as before, but for one version that had taken too long and is refused now.

**Dollars until done.** By the letter of the rules a hand-in isn't done if its script says yes to one of the ten. That leaves 4, 3 and 2.

| | A | B | R |
| --- | ---: | ---: | ---: |
| all four authors | $17.21 | $19.63 | $19.63 |
| for one author | $4.30 | $4.91 | $4.91 |
| for a hand-in that is done | $4.30 | $6.54 | $9.82 |

| | for one author, in 90 of 100 cases | for a hand-in that is done |
| --- | --- | --- |
| B against A | 1.14 (0.84 to 1.55) | 1.52 (0.99 to 3.13) |
| B against R | 1.00 (0.85 to 1.17) | 0.67 (0.00 to 1.67) |
| A against R | 0.88 (0.64 to 1.19) | 0.44 (0.00 to 0.90) |

(0.00 stands where a draw has no hand-in in Rust that is done.) The right column hangs on three of 120 mistakes that three judges chose, and another choice gives another number: if everything counted that got a yes, two hand-ins of A, one of B or none, and none in Rust would be done. I put no weight on it, also where it is good for Laser.

Tokens written: B against A 1.12 (0.89 to 1.43), B against R 0.81 (0.69 to 0.95), A against R 0.73 (0.57 to 0.93). Calls: 1.12 (0.76 to 1.76), 1.88 (1.56 to 2.19) and 1.68 (1.09 to 2.39).

**What each step cost.** All twelve had a version that reaches 80 % after $0.71 to $1.32: it is the first one that each of them raced. So the number for speed asked for nothing, and what they did for speed after that was their own wish. First shown was after $2.92 on the average in A, $3.11 in B and $2.49 in Rust. What the calls were for stands in [the study](../../llp/0068.040-what-an-author-pays-for.research.md#6-what-the-second-task-showed).

**What it decides,** in the words of the rules:

- **The changes aren't worth it.** B had to cost a fifth less than A. It cost more, and one claim more isn't shown.
- **If Laser is ahead of Rust is open.** Both cost $4.91 for each author. What they paid for a hand-in that is done speaks for Laser, and its interval contains 1.
- **The goal, half of Rust, isn't reached.**

**And three things about the trial itself:**

- **The two pages of advice were about even,** say all three judges. Laser's comes closer to this task in one place: it names `edit q: u8[]` and `edit s: u8[96]`, nearly the head of a function. It is the same place that is wrong. Rust's page says more about how a proof can be empty.
- **My mistake with the lengths** cost each author in Laser a door in C, and between 4 and 20 % of what they wrote was about it. Rust paid nothing. The task has lengths of 32 bits, so they would have needed the door with a right page as well.
- **The hidden test had a gap,** and `doubt --ran` found it, as was planned ([the numbers](../../llp/0068.038.003-do-the-tests-notice.rfc.md#used-once-more)). `sums` closes it.

The twelve authors cost $56.47 at list prices, and the three judges $37.24.
