# The matching engine trial, S against Rust. Written before anybody began (2026-12-23, 21:45)

- **Version:** `d63bf5358c`, if the full suite passes on it. Nothing that lands later touches this trial.
- **Who:** eight fresh Opus 5.6 agents, four a side, the same words to all of them. They begin in pairs, one of each side at the same time, so that both meet the same load.
- **Until it is right:** when an agent hands in, `check.py` runs with 2,000 scripts of each of five kinds and seed 1. If something is wrong, the agent hears the same sentence on both sides, with the lines that `check.py` printed, and goes on. At most three times.
  Then `check.py` with seed 2, which nobody hears about, for what is left.
- **What counts, in this order:**
  1. Defects: how many of the first hand-ins were wrong, how many kinds of scripts, and what seed 2 finds at the end.
  2. Cost until right: dollars at list prices (input, output, cached), output tokens beside it.
  3. Speed: `speed.py`, all libraries in turns in one process, and beside it one library a second time as a control.
  4. Lines and words of the finished file, without tests.
- **What it can show:** with four a side, only a large difference. By luck alone all four of one side are ahead of all four of the other one time in 35 (one-sided 1 in 70).
- **What is unfair, and to whom:** Rust is in every model's training and S isn't. That is as it will be in practice. The task was written by me, who also works on S, and nobody tuned S on it.
  The agents get this repository's notes with their session, which name Laser S. Both sides get them.
