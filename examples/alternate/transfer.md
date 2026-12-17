# Sealed transfer task

Set before seeing the challenger language. Keep both compilers frozen.
Use only the user-facing guide and examples for the first attempt.
Keep failed attempts and distinguish any subsequent compiler assistance.

Write a forward, in-place delta decoder 'unfold(data)'. One exclusive
mutable u64 buffer, length u32, returns u64. The first word is a seed
and stays unchanged. For each i from 1 to length minus 1, stop **before**
a zero input word and return 0. Otherwise replace data[i] with the XOR
of its current contents and the already decoded data[i-1]. A zero result
is legal and must not stop the loop. On failure retain all earlier edits
and leave the offending word and suffix unchanged. Return 1 on success,
including lengths 0 and 1. Borrow, ABI and allocation rules as in the brief.

Try two versions without changing the caller. First read the previous
element in memory. Then carry its new value in a register. Try to demand
one particular physical register for the carried value and inspect the
linked loop. Record a refusal separately from a wrong answer. Check the
same input with both zero seed and nonzero seed, repeated words, a late
failure, an immediate failure, a post-decode zero and a dirty suffix.
