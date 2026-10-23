# Rung 0 ergonomics grades

**Grader:** grok-4.7, high, `--permission-mode dontAsk`, no tools; a family that authored no arm. Started 2026-10-23T10:08:43Z, finished 2026-10-23T10:15:43Z. Input: SPEC.md, both arms' code and diaries, inline. Grades are [inferred] opinions, advisory under LLP 0008 §6.3.

---

Both programs are green, both print `329973`, and the withheld set adds nothing to find. The scores below are about the language each diary and source actually show.

**1. Fit of the language to the problem**

Laser **3**. The data model is expressed directly: a derived `Eq`/`Ord`/`Clone` enum, `Option` for a total failure, `inout` append to `List<u8>`, list comparison for order and prefixes, `test` blocks, and `fn main(caps: Caps)`. The work that the contract is about — tag bytes, a biased big-endian `i64`, and a zero-escaping UTF-8 payload — comes out as a hand-written shift loop full of `as i64` / `as u8`, a sign-extending multiply-by-256 fold, and `s.bytes().to_list()` on every string. The diary records the rest of the mismatch: `laser check` accepted a shift that Pilot then rejected, and the required native build rejected `bytes.view`, `view.to_list`, `list.slice`, `bytes.len`, and `string.byte_len`.

Rust **5**. The program is the contract in ordinary library vocabulary. `Value` is a derived orderable enum, `encode` appends to `&mut Vec<u8>`, and `decode` consumes a slice and returns `Option`, with `?` leaving no partial tuple. The integer rule is the high-bit flip plus `to_be_bytes` / `from_be_bytes`. String escaping is `split_inclusive` on the zero byte, and bad UTF-8 is `String::from_utf8(...).ok()?`. The benchmark is a straight-line `main`. The diary records no point where the language had to be worked around.

**2. Confidence that the code is correct from reading it**

Laser **4**. Every worked vector, the empty tuple, append behavior, the required malformed inputs, short integer payloads, illegal Boolean and escape bytes, overlong and truncated UTF-8, cross-type order, and the prefix property is an assertion, and the diary says all eight Pilot tests passed, including the signed extrema. String decode follows the `0 0` / `0 255` rules and then `string.from_utf8`. The integer decoder sign-extends the bias-cleared first byte and folds with `n * 256 + byte`; the partials stay inside `i64` (the last positive product is `2^63 - 256`), which agrees with those extrema and with the diary's note that the prefixes are in range. The encode expression `(n >> 56 as i64 & 255 as i64 ^ 128 as i64) as u8` still depends on the grouping of `as`, `>>`, `&`, and `^`, which this source does not state; the byte-for-byte tests are what settle it. `laser fmt` also removed the sign-extension comment, so the finished codec carries that explanation only in the diary.

Rust **5**. Integer encode and decode are inverses: `as u64`, XOR `1 << 63`, `to_be_bytes`, and the reverse via `from_be_bytes`, including both signed extremes, with no intermediate outside the type. The string decoder copies each run up to a `0`, demands one following byte, and then stops, emits a zero, or returns `None`; `String::from_utf8(...).ok()?` rejects ill-formed UTF-8, and every `?` drops the vector under construction. Stepping the eight required bad inputs through that loop yields `None` each time. The tests add a Cartesian order check, strict prefixes, a valid prefix in front of each bad input, every tag and escape byte, and a long round trip. The diary's first run passed all nine.

**3. Clarity and actionability of the diagnostics quoted in the diary**

Laser **4**. The quoted messages usually name a code, a site, and a cause. The cast error says `as` may fail converting `i53` to `u8` and names `u8.try_from`. Each `E_UNSUPPORTED` names the library function native compilation does not lower, and the later ones point at `codec.lsr:35`. `E_UNEXPECTED_TOKEN` says it expected `=>` and found a newline. The weak one is the shift: `laser check` accepted `n >> 56`, and Pilot then trapped with `E_TYPE_MISMATCH: "expected matching numeric operands"` at a byte offset, without the two types. The broken match also dragged in six `E_UNRESOLVED_NAME` reports for `encode` and an `E_CANNOT_INFER`; the diary treats those as consequences of the missing loop header. The specific diagnostics were actionable in about a minute; the numeric one leaves the types to be guessed.

Rust **—**. The diary quotes no compiler diagnostic. The first `cargo test` passed nine tests, and the polish pass recorded format, test, release build, and release run with no error text. Specificity, source location, suggested edits, and cascade behavior never appear. A 1-to-5 score would be a guess about `rustc` from outside this diary.

**4. Sufficiency of the standard library**

Laser **3**. The prelude covered the structural contract. The diary's lookup names collection, string, and numeric signatures, and the finished code uses growable lists, indexing, derived equality and ordering, `Option`, ranges, `string.from_utf8`, and `bytes.from_list`. Those are enough for the tests and for rejecting bad UTF-8. No call is an endian conversion, so the eight-byte integer is shifts plus the multiply fold, and every string payload is built through `s.bytes().to_list()`. The idiomatic pass tried to drop that copy; native compilation then rejected `bytes.len` and `string.byte_len`, after an earlier build had rejected `bytes.view`, `view.to_list`, `int.try_from`, and `list.slice`. The diagnostics call those library functions, and they were unavailable on the target the benchmark must use.

Rust **5**. `std` supplied every operation in the codec, the tests, and the benchmark, and the diary records no external crate. `Vec` supplies `push`, `extend_from_slice`, `reserve`, and `with_capacity`. Integers use `to_be_bytes` and `from_be_bytes`. Decoding uses `split_first`, `get`, `split_inclusive`, and `position`. UTF-8 is `String::from_utf8`. Ordering, cloning, and debug formatting are derives. The tests use `windows`, `starts_with`, and iterators. None of the implementation is a substitute for a missing primitive.

**5. Speed of the edit-check-run loop**

Laser **4**. The diary runs from 09:58:01 to a green checkpoint at 10:01:00 and a done checkpoint at 10:02:09. Inside that window are `laser check`, Pilot `laser test`, `laser fmt`, a native C build, and the benchmark, then the same native build again through the polish pass. Nothing in the diary describes time spent waiting on the compiler; the author's own costs are "roughly one minute," "roughly two minutes," and one twenty-second syntax repair. Reaching a green that satisfied every required command took several cycles: check accepted a program Pilot trapped on, the native build rejected intrinsics the tests were already using, and the polish pass hit two more unsupported intrinsics and one broken-match rebuild before eight tests passed and `main-c` printed `329973`.

Rust **5**. The lookup is 09:58:57. At 09:59:40, `cargo test` reports nine passes and `cargo run --release` prints `329973`, with no failed command before that. The next entry, 09:59:53, is `cargo fmt`, `cargo test` (nine passed), `cargo build --release`, and `cargo run --release` printing `329973` again. The recorded loop is one successful cycle to green and one successful cycle to done, the second of them a release rebuild in about fifteen seconds.

| Dimension | Laser | Rust |
|---|---|---|
| Fit of the language to the problem | 3 | 5 |
| Confidence the code is correct from reading it | 4 | 5 |
| Clarity and actionability of the diagnostics | 4 | — |
| Sufficiency of the standard library | 3 | 5 |
| Speed of the edit-check-run loop | 4 | 5 |
