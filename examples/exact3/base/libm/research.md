# Scalar math observations

## First slice

The 330 hypot vectors include split-square corrections. Dropping both
tails fails the replay. libm has no unit tests in hypot.rs. Laser approved
two of two sites. The kernel takes no heap storage. The workload for
the baseline is 262,144 fixed-seed hypot calls, paired elapsed nanoseconds
for Rust, K through the ABI and Rust noise control in rotating order.
The harness checks equal word sums after each round. The 6 MiB input
is allocated before the timer. Raw first run follows.

```
562958 812459 561291
559041 758875 562625
561875 757250 561583
558667 767792 558833
557084 766209 561375
561500 1013958 557917
713042 1024459 698834
770375 939958 637500
734375 974709 698250
```

K was slower in every pair. Keep Rust in production. Toolchain, ABI
and shared-machine noise remain part of this comparison.
