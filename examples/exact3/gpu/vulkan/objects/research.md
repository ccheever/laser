# Objects experiment

## Resource keys

Measure 500,000 streaming updates of 32 u64 words, starting with the
same seeded words and carrying forward the previous digest. Compare the
median elapsed nanoseconds of seven alternating pairs after a warmup.
Require the same digest. Include the generated K boundary and process peak
RSS. Both paths reuse 264 bytes of word storage without heap growth.
This is a baseline only. It cannot establish integrated map performance.

The stock Linux library ran 104 tests with 11 ignored. The differential
fixture also extracts the unmodified private FxHasher, Feedback, mip_size,
evict and heap selection bodies into a disposable workspace. It compares
the entire word loan, including input fields, and checks bypasses.

[Raw pairs](oracle/keys.csv) gave 22.99 ms Rust and 22.87 ms K, 12 MiB
process high water on both. The paired differences change sign. RSS includes
launch overhead. There is no speed or allocation advantage established.

## Render passes

The Rust fixture gives the unmodified Context::render_pass two recording
dispatchers and inspects the borrowed ash records while live. The 30 loans
include differing profile and extension availability. A first mutation
survived subtraction of the resolve count from the required capacity.
A two-reference loan with room for one now rejects it. All 40 seeds failed.
The injected call and ownership of the returned native handle are separate.
