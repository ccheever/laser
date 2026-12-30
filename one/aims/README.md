# Evidence for the three aims

What [LLP 0068.037](../../llp/0068.037-what-sets-laser-apart.rfc.md) and the documents below it measured on 2026-12-29, with `r/` at `a77b9a068c`.

| File | What it is |
|---|---|
| `kinds.py FILE [SECONDS]` | how many checks of each kind a program has, and how many the prover has shown. For [0068.038](../../llp/0068.038-verification-while-you-work.research.md) |
| `within.py FOLDER FILE …` | after a change of one line, how much `stops --within 10` knows of what a run without a limit knows, and with `--nothing` how much after 10, 30 and 60 s from nothing. For [0068.038.001](../../llp/0068.038.001-where-a-program-stands.rfc.md) |
| `linked.lsr`, `linked_more.lsr` | the matching engine `../market/first/s3.lsr` with the facts written by hand that its open places need: 4 lines, and 29 more |
| `pairs.lsr`, `loops.lsr`, `free.lsr` | functions in pairs: `NAME_w` with plain numbers, `NAME_k` or `NAME_s` with an abstraction |
| `table.py [FOLDER]` | builds these and counts what each pair compiles to. For [0068.039](../../llp/0068.039-abstractions-that-cost-nothing.research.md) |
| `race.c`, `race_eq.c`, `race_more.c` | the times of those that differ |
| `records.c`, `records_more.c`, `race_records.c` | three ways to compare small records, for [0068.039.000](../../llp/0068.039.000-free-and-kept-free.rfc.md) |
| `builds.py FILE FOLDER` | one matching engine without checks, without those that are shown, with `restrict`, a profile, and aligned loops |
| `shell.py IN.c OUT.c`, `pairs.py ROUNDS OLD NEW` | puts a shell around each function that is handed a number with `edit`, in C that `build` wrote, and races two libraries of the matching engine in pairs. For [0068.029.009](../../llp/0068.029.009-numbers-come-back-in-registers.rfc.md) |
| `orders.py write, race, say` | one program as two versions of the compiler build it, each with its functions in many random orders, and each order is a trial. Where a function lies moves a time by some percent, so one library against another says little |
| `forms/` | 42 lines that agents write from habit, one file each. `before.tsv` has what the compiler says to each |

What authors paid is in [../market/second](../market/second): `effort.py` and `split.py` read the transcripts of the agents, which are not in here.
