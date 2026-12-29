# `at once` against Rayon

Written down before the first measurement (LLP 0068.004, 2026-12-23).

**Question.** Are several cores in S as fast as in Rust with Rayon, and free where they aren't worth it? `once.lsrr` and `rust/src/lib.rs` do the same: same algorithm,
same sizes at which one core goes on alone.

**Work:** `sort` (10 million random words, a quicksort of our own), `sum` and `blur` (100 million bytes or words), and two loops over 1,000 words, `few` and `few_calls`, each against
the same loop without the two words.

**Rule.** 101 rounds in random order, wall clock. Reported is the median of S / Rust with its 95% interval, and a second copy of the Rust as a control. S passes if the upper end is at most 1.10
with 8 threads, and at most 1.05 of the plain loop for the small ones.

**Run it:** `./race.sh COMPILER THREADS ROUNDS`, then `python3 -B race.py FILE`. What came out, on a machine with 36 cores and a load of 32 to 42 from other work:

| | 8 threads | control | 1 thread | 36 threads, an earlier version |
|---|---|---|---|---|
| sort | 1.003 [0.994, 1.009] | 1.006 | 0.999 | 1.041 [1.003, 1.078] |
| sum | 0.972 [0.940, 1.016] | 1.025 | 0.885 | 0.645, control 0.986 |
| blur | 0.963 [0.926, 0.976] | 1.005 | 1.027 | 0.167, control 0.766: too noisy to mean much |
| few | 1.026 [1.023, 1.030] | 1.000 | 1.023 | 1.025 |
| few_calls | 0.995 [0.994, 1.014] | 1.000 | 1.016 | 0.995 |

All five pass, **after about six rounds of tuning on these same five programs.** The first version lost: sort 1.16, sum 2.71 and `few_calls` 11.8 times the plain loop, all with 8 threads. The table is the last version, measured anew. What it took:

- **The pool.** All threads shared one lock and one list, and slept as soon as there was nothing to do. Now each has its own list, looks for work of others, and sleeps late. A loop times its first turns before it wakes anybody.
- **The sort in S** adds with `+%` where Rust's release build doesn't check either, and loops over the piece `xs[0..<last]`, because the check of `xs[i]` stayed.
- **The blur in Rust** was eight times slower at first, because of its checks. I rewrote it with `zip` and `windows`, until no check was left in its loop.
- `par_sort_unstable` and `par_iter`, which most people would use, were not raced. They are other algorithms.

Threads in a table of numbers don't show what they do to energy or to other programs. Neither was measured.
