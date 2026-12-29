# Control: Laser S against C with intrinsics

Written down before the first measurement (2026-12-23).

**Question.** Can somebody who wants all of the machine say it in S? So each kernel is written twice by hand, by the same author in the same way: once in S
with lanes and single instructions, once in C with Arm intrinsics. The C has no checks. S keeps every check that Clang cannot drop.

**Kernels:** `sha` (SHA-256 blocks), `crc` (CRC-32, 8 bytes at a time), `scan` (the first `"`, `\` or control character, in strings of 0 to 64 bytes),
`dot` (floats, four sums), `mix` (two 16-bit sounds with gains, saturated), `hex` (bytes to hexadecimal), `lines` (count newlines), `mul4` (4x4 matrices).

**Rule.** 41 rounds. Each round calls S, C and a second copy of the C in random order on the same input, and takes thread CPU time. Reported is the median of
S / C with the middle 95% interval of the median, and the same for the copy as a noise control. S keeps up if the median is at most 1.02, or at most the noise
of the copy. All answers have to be equal first, on random input of random lengths.
