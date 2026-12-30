# The matching engine trial once more: what a week of work on Laser has changed, and what comes next

Written 2026-12-29, 16:20, before anybody of this round began. The first round and its rules are in [first](../first/RULES.md).

- **Question:** the first round cost $6.87 per author in Laser and $4.76 in Rust. What does it cost with Laser as it is today (arm A), and what with the changes of the RFCs that follow (arm B)?
- **Versions:** A is `r/` at `4ccd405dba`, with its guide. B is `r/` once those changes have landed on the branch, frozen before anybody of B begins. Nothing that lands later touches a folder.
- **Who:** four fresh Opus 5.6 agents for A, four for B, with the same words as in the first round (`TASK.md`, `SPEC.md` and the same prompt). Two more for Rust now, because the harness around the agents may have changed since 24 December. If the mean of these two lies outside $4.0 to $5.9, the old Rust side isn't used, and two more run.
- **They begin in waves of three,** two Laser and one Rust, so that both meet the same load and this Mac isn't overloaded.
- **Until it is right:** as in the first round. When an agent hands in, `check.py` runs with 2,000 scripts of each kind and seed 1. If something is wrong, the agent hears that, with the lines printed, at most three times. Then seed 2 for what is left, which nobody hears about.
- **What counts, in this order:** defects; cost until right, in dollars at list prices as in the first round, and beside it output tokens, calls and tokens of guide that were read; speed with `speed.py`, all libraries in turns; lines and words.
- **What it can show:** with four a side only a large difference. What A and B say about a cause is checked against the transcripts, with the same script for all (`effort.py`).
- **What is unfair, and to whom:** Laser was improved since with what the first round had shown, so for this task it is ahead of itself. A second task that nobody has tuned for decides whether a saving is more than that. It isn't written yet, and gets rules of its own before anybody begins.
- **B is better than A** if its mean cost is at least 20 % lower with no more defects at the first hand-in and libraries no slower than 5 % in the geometric mean. The goal that Charlie Cheever set, half of Rust's cost, is $2.38 on this task.

## Amendment 1, 2026-12-29, 16:54

Nobody had handed in. The three that were at work had paid $6.8 and $7.6 (Laser) and $6.1 (Rust) so far, and I had seen that. The [panel](../../../llp/0068.040.003-two-tasks-three-sides.rfc.md#what-the-reviews-changed) had read the rules above, and all three objected to one of them.

- **Four fresh authors for Rust, and none of the old ones,** wherever the first two come out. Two begin beside arm A and two beside arm B. The rule above would have chosen the comparison by its result.
- **What A and B say about each other** is for getting to know the changes. Whether they are worth it is decided on the second task ([0068.040.003](../../../llp/0068.040.003-two-tasks-three-sides.rfc.md)), as I know this one too well.
- Half of what Rust costs is half of what these four pay, and no longer $2.38.

## Amendment 2, 2026-12-29, 17:26

Nobody has handed in yet. The three authors have paid $13.0 and $12.6 (Laser) and $12.1 (Rust) so far, about twice as much as those of the first round at the same point, in both languages. So something has changed that isn't the language: the effort that agents work with here, or how busy the Mac is, which makes each race of two versions uncertain.

**This task ends after these three.** Nine more authors would cost some $120, and what they could say isn't what decides ([0068.040.003](../../../llp/0068.040.003-two-tasks-three-sides.rfc.md)). The second task gets the money, with four authors for each side as planned.

- So there is no arm B on this task, and nothing is said here about whether the changes help. RFCs that name arm B as their test are judged on the second task instead, with the same limits.
- "Programs that nobody had seen" are those of a1 and a2, and what the authors of arm A hand in for the second task.
- What a1, a2 and r1 cost and hand in is told as it is.

## What came out, 2026-12-29, 21:00

| | a1, Laser | a2, Laser | r1, Rust |
|---|---:|---:|---:|
| Wrong in 10,000 scripts with seed 1, at the first hand-in | 0 | 0 | 0 |
| Wrong in 10,000 scripts with seed 2 | 0 | 0 | 0 |
| Dollars | 23.43 | 18.86 | 17.86 |
| Calls | 174 | 144 | 108 |
| Refused builds | 15 | 13 | 5 |
| Time against r1 (95 % of new samples of the rounds) | 0.857 (0.850 to 0.874) | 0.817 (0.795 to 0.822) | 1 |

The programs and notes are in [a1](a1), [a2](a2) and [r1](r1). All three are right, both Laser libraries are faster, and the mean author in Laser paid 1.18 times what the one in Rust paid. In the first round that was 1.44 times. With two authors and one, neither ratio is told from luck. The time is that of the processor on a quiet M4 Pro, 15 rounds of five workloads, all in turns ([speed.csv](speed.csv), `python3 ../first/ratios.py speed.csv`). Nearly all of the lead is one workload, `apart`, with 0.57 and 0.35 of Rust's time. In the other four they lie between 0.92 and 1.06.

**What everybody paid** is three to four times what the authors of the first round paid, in both languages. Amendment 2 says why this round ended there.

**What the judge overlooked.** `check.py` never has more than 36 different prices in one script. `doubt --ran` found that, on the hand-in of a2: a whole branch of its price levels could be taken out, and all scripts were still right ([0068.038.003](../../../llp/0068.038.003-do-the-tests-notice.rfc.md#what-came-out)). [wide.py](wide.py) makes scripts with 80 to 5,000 prices. All eleven libraries of both rounds are right in 138 of those, with seeds 1 and 2.

**Two limits that `SPEC.md` doesn't have,** found by a fresh agent that looked for inputs:

- a1 stops with "there is no memory left" if the answer to a single command is longer than 1 GiB. It takes a text of 676 MB, with 36 million orders and one that trades with all of them. Its notes don't say so.
- a1 and a2 stop if they are lent 2 GiB or more for the answer, because no piece in Laser is that long. Both authors say this in their notes. Lent less, both say how long the answer is.
