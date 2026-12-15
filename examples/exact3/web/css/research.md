# Sheet and motion observations

## Number rendering

The first comparison extracts the unchanged private fmt_css_num source
and the arguments of its three assertions. K strips either signed zero
before testing whether a conversion through f32 is exact. It calls the
unchanged number module from base 006. All 41 outputs and short buffers
agreed on all three test arms. The two deliberate faults change the zero
digit and reverse the width decision. The comparison isolates a function
and gives no evidence about plan traversal or publication. The reference
build uses the pinned toolchain. No new language feature is needed here.

[Baseline](baseline.json) has nine alternating pairs, each arm emitting
127,300 bytes in 4,100 calls. The K wrapper allocates 350 bytes per call,
then checks UTF-8. Rust allocates its own String. The shared process
peaked at 2,244,608 bytes. There is no separate peak for either arm.
The observed range for Rust alone spans 1.39 to 362 ms. K took 6.16 to
262 ms. This does not establish parity.
