# Collection host study

## Pricing

Use one 128-entry input, alternating which optimized implementation goes
first over eight pairs of 200,000 calls. Compare both lengths and status
via a checksum. The input is already flat. Neither kernel allocates.
The adapter cost of flattening an arbitrary iterator is outside the trial.
Both use release arithmetic at 64 bits, including wrap for synthetic
lengths. The portable interface limits slice lengths to u32. The two
invalid slice shapes have K-only refusal checks.

Initial run from `./check.sh bench` on the shared machine follows.
VmHWM covers the combined benchmark process. No replacement claim follows
from this one input or the shared-process memory reading.

```
price128 rust_ns k_ns checksum
0 6104422 4769447 26046800000
1 6133796 4659111 26046800000
2 5973886 4597639 26046800000
3 6135539 4620723 26046800000
4 6122630 4756707 26046800000
5 6100896 4789486 26046800000
6 6018412 4572089 26046800000
7 6089340 4571829 26046800000
VmHWM:	    2232 kB
```
