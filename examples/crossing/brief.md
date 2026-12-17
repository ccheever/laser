# Two values across a loop

Use only the public language to implement a new standalone function
`braid(data)`. The C ABI is `uint64_t braid(uint64_t *data, uint32_t n)`.
The host supplies a live, aligned, non-null editable array of n words.
Use no other storage beyond locals.

If there are fewer than two words, return 1 unchanged. Keep the first
two words unchanged as seeds a and b. For each following word w in
order, if w is zero, return 0 immediately with the prior writes intact.
Otherwise execute these statements in order, with u64 wraparound.

```
a = a XOR w
b = b + a
data[i] = b
```

Return 1 at the end. Zero seeds and zero results are legal. For example
[3, 7, 1, 4, 0, 9] becomes [3, 7, 9, 15, 0, 9] with result 0.

Write `plain.src` first. Compile it. Then demand both a in x9 and b in
x12 across loop iterations in `placed.src`. Try to exchange those two
registers with only a placement change in `swapped.src`. Try putting both
in x9 in `conflict.src`. Each file stands alone and exports the same
entry. Keep all rejected requests with their diagnostics. Distinguish
residency through the loop from preferences or constraints on just one
instruction. Avoid a new algorithm, new host logic or compiler changes.
Report any missing language support.
