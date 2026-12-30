# The second task: verified code that nobody has tuned for, on three sides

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

**What the first wave found in my own page** (22:50, before the second wave began). `LASER.md` says that a length arrives as a `uint32_t`. It is a `size_t`, as [the guide](../../r/guide/building.md) says. C may leave anything in the upper half of the register of a `uint32_t`, and then the library stops on a call that the task allows. All four Laser authors noticed that by themselves, and each wrote a door in C or changed a line of the C. The page stays as it is for the second wave, so that all four authors of a side have the same. It is my mistake, it costs both Laser sides alike and Rust nothing, and what it cost is counted from the transcripts.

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
