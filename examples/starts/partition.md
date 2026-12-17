# Transfer after revision

In partition.src, implement 'partition(data,k)' where data is an edit
u64 buffer (pointer, u32 count) and k is u32. Return 2 if k exceeds the
count. Otherwise call a reusable two-edit function on the disjoint prefix
of k words and the remaining tail. It swaps the elements pairwise through
the shorter length, preserves both remainders and returns the number of
swaps plus 3. All counts including zero are in scope. Use a real function,
prefer a non-inlined call. No other scratch. In overlap.src, change only
the split so that for 0 < k < count the left slice extends one extra
word. Test for static refusal or an explicit runtime rejection without
writes. Do not run an unchecked alias violation. Document the evidence
and gaps. No manual inlining. Preserve the failed attempt if blocked.
