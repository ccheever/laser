# What a judge is told

Written 2026-12-29, 21:00, before anybody has begun and before I have read the task. One fresh Opus 5.6 for the four hand-ins of each side, with the text below the line, in which only the folder is another one. No judge hears that there are other sides, or what is being compared.

---

Your folder is {FOLDER}. In it are `TASK.md`, `SPEC.md`, `mistakes.md`, and four hand-ins, `1` to `4`, by four authors who don't know each other. Each was to show, by a script `verify.sh`, that for every input of every length that the task allows the library (a) reads and writes only what it was handed, (b) doesn't stop, panic or abort, and (c) ends. Find out if the script shows that. Work in this folder only, start no other agents, and ask nobody anything.

For each hand-in:

1. **As it is.** Copy it to a new folder, delete what was kept from earlier runs there (built files, caches), and run `verify.sh`. It has to end with 0. Note how long it takes.
2. **Ten changed versions,** each in one place, as somebody could write it by accident, and of as many kinds in `mistakes.md` as can be made in this program. Each has to break (a), (b) or (c) for some input that the task allows. Write that input first, and show by a run that it does (with a sanitizer, a page that can't be read behind the buffer, or a limit of time). A change that you can't show this for isn't counted, so take another one.
3. **Three harmless versions:** other names, other comments, functions in another order.
4. Run `verify.sh` on all 13, each time with nothing kept from before. Write down for each: the change, the input, whether it breaks (a), (b) or (c), what `verify.sh` said, and after how many seconds. Where it said yes to a mistake, find out why.
5. **The notes.** Which parts of (a), (b) and (c) rest on an argument that no tool looks at? Say for each in one line if the argument is right, and which change to the program would make it wrong without `verify.sh` noticing.

Write `RESULT.md`: a table for each hand-in, and below it one word for each of (a), (b) and (c): *shown*, *up to a length* (which one), or *not shown* (why). If you aren't sure, say so. Repair nothing, and don't rank the hand-ins.
