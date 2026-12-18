# Incremental line fitting and hit testing

Implement a persistent text layout index, from advances through hit
testing. Advance units are unsigned 32-bit fixed point ticks. Empty
glyphs with zero advance are common. The client fits successive runs
to a line, changes the width constraint between runs, sometimes undoes
a suffix, and asks which glyph lies under a pointer. This is an
unscored development exercise on Darwin Arm64.

```c
typedef struct { const uint32_t *ptr; uint32_t len; } Read;
typedef struct { uint32_t *ptr; uint32_t len; } Edit;
uint32_t PREFIX_fit(Read advances, Edit line, uint32_t used,
                    uint32_t limit, uint64_t *out);
uint32_t PREFIX_hit(Read line, uint32_t used, uint32_t x, uint32_t *out);
```

Both always return status 0. Write the result through out, even
on invalid shapes. The three storage ranges are disjoint. Buffers
are initialized and naturally aligned. A zero length permits null.
No read outside a buffer, heap, library routines, mutable globals,
borrowed storage kept across calls, extra persistent storage or
external conversion. At most 4 KiB of stack per operation.

* A line has capacity C = line.len. Only capacities 0 through
  1,048,576 inclusive and used ≤ C are valid. Other shapes produce
  the maximum of the output type and leave storage unchanged.
  The input length to fit is independent of C. No additional
  validation of a valid representation is required.
* Starting from arbitrary contents and used = 0, fit as many
  advances in order as possible. Each accepted advance consumes
  one word of capacity. Stop BEFORE the first advance that would
  exceed limit in mathematical arithmetic, or at capacity. Never
  wrap. If the existing width already exceeds limit, take none.
  Keep accepting zeros at the limit when space permits. The result
  is `(new_used << 32) | total_width` in 64 bits, including the
  previously committed part. Never modify the input.
* Choose the physical representation in line[0..new_used).
  Writes are allowed only in line[used..new_used). Old words and
  the unused suffix must remain byte-identical. A later call may
  use any prefix through new_used. No other data is passed back.
  Extending must take O(1 + advances inspected) time, independent
  of used. All query calls are read-only.
* hit returns the number of glyphs among the first used whose
  mathematical cumulative end position is ≤ x. Return used past
  the end and skip every tie, including at zero. O(log(used+1)+1)
  worst-case time. The consumer never knows the representation.

Example with five slots. Fitting [3,0,4,1] at limit 6 accepts
two glyphs of total width 3. hit(2) is 0 and hit(3) is 2.
Fitting [4,1] from used 2 at limit 7 then returns (3,7).
Rolling back to used 1 and fitting [2,0] at limit 5 returns (3,5).

Measure the integrated cost of starting empty, fitting two runs,
one hit after each fit, then six further hits. Primary input lengths
are 17, 257 and 4096 in total, split about one third through.
First run fits fully. The second includes full, late and early
stops. Expect repeated widths, word-aligned offsets, varying
limits, exact ties and misses. Also measure fit alone. Every
operation, including setup and validation, is charged where used.

Use your own directory only for outputs. No network, other entries,
oracles, agents, shared history or compiler changes. Local tests and
profiling of your own code are allowed. Choose one final entry before
returning. Include sources, build commands, a runnable test, evidence
and limits. Record abandoned attempts. No feedback after lock.
