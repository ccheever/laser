# Decisions where the specification leaves something open

- An answer of more than 4294967295 bytes can't be told by the result. `run` gives 4294967295 then.
- Ids and other numbers are written without zeros in front, whatever the command had: `cancel 007` gives `cancelled 7 ...`.
- An id "came" when its command was accepted. A refused command leaves no trace, so its id can still be used. The id of a `now` order counts as used, though it never rests.
- COUNT in `left OWNER COUNT` is the number of orders that were cancelled just then.
- Commands and sides are only known in small letters: `BUY` is `error command`.
- `text` and `out` may be null if their length is 0. They must not overlap.
- "No command may take time that grows with all orders that rest" holds on average, not for each single command: a cancelled order stays in the queue of its price until those before it are gone, and a table is sometimes copied to a bigger one. Each order is paid for once.

# What cost more than one attempt

- `&mut self.nodes[self.nodes[parent].links[at] as usize]` is refused (E0502), since the inner index borrows `self.nodes` too. The inner value needs a name of its own on the line before.
- Whether a loop becomes vector instructions depends on where it is inlined. The search for spaces and newlines did well on its own and badly within the function that uses it, so it has `#[inline(never)]`. Only reading the assembly showed that.
- `#[inline(always)]` on a function doesn't cover the closure that it is given. Each answer line called `memcpy` for a word of two letters, until the closure had a mark of its own.
- The first version of the tree edits moved memory with `copy_within`, and the random sizes cost more than the moving. A loop with `min` and `max` over a whole node is shorter and much faster.
- A mistake of mine in the tree (a node took over lower ranks, but its own first entry kept the old bound) got through 18,000 small texts and all large workloads. Random texts of up to 100,000 lines found it, and so does a build where a node has only 4 entries, which I should have tried first.
- `sample` hung on this machine, and a profiler with `SIGPROF` blamed the wrong functions. A thread that stops the other one and reads its registers worked.

# Messages that were hard to understand

- "attributes on expressions are experimental" (E0658) came for `let write = #[inline(always)] |row| ...`. I took it for a no to all closures and worked around it for a long time. The same mark is fine if the closure stands directly in the call, but the message doesn't say so.
- "the neon target feature being enabled in the build configuration does not remove the requirement to list it in `#[target_feature]`" (E0133): so each vector instruction needs `unsafe`, though this processor always has them. I went back to plain loops, which are about 3% slower.
- For the E0502 above, the help says "use `.split_at_mut(position)`", which leads away from the simple answer.

# What I looked for and didn't find

- A stable way to fetch memory ahead: `std::hint::prefetch_read` is still unstable (E0658). Ordinary reads in short loops, kept alive with `black_box`, do the same.
- Vectors without `unsafe` in stable Rust: `std::simd` is unstable too.
- A way to count wrongly foretold branches without being root.
