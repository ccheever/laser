# Independent fit schedule

I changed the order of 38 of the 128 words in the original fit companion, keeping the instructions, physical registers, clobbers, alignment and ABI. Positions are zero-based.

- At words 30–53, I interleaved the four independent scalar pair sums with NEON reductions, then prioritized the running sums that feed the 12th and 24th widths. The scalar pairs use values loaded before this block. The exact endpoint comparison and retry branch stay at 54–55.
- At 56–76, I started the leading vectors of both halves first and moved the broadcasts of the incoming widths into the shuffle sequence. Each TRN1 still reads its pair sums before TBL overwrites them. Both uses of v6 and v7 as addends finish before their reuse for broadcasts. The x8 update follows the final read of the old width.

These are straight-line, register-only integer operations and bit transfers. All loads, stores and control transfers stay fixed. `schedule.py` checked all 75 reversed pairs for read/write, write/read and write/write conflicts using the inspected register sets. Each pair can commute. This reasoning depends on the instruction effects being modeled correctly.

Inspection accepted `fit-schedule.lsrm`. The checker confirmed the exact intended word permutation, unchanged clobbers and matching inspection rows with the corresponding new positions. The original linked demand exited 1 at word 32 as expected. Nothing was executed from the image or the candidate. No runtime, proof or performance claim follows.

```sh
python3 schedule.py
./laser query entry line.lsrk fit-schedule.lsrm --symbol-prefix gold_ --json > fit-schedule.json
python3 schedule.py check
./laser query entry line.lsrk fit-schedule.lsrm --symbol-prefix gold_ --require-linked-entries target --json > fit-schedule-negative.txt 2>&1
```
