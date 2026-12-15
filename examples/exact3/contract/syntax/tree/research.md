# Contract syntax tree study

## State and part attributes

Captured the state and part inputs from a scratch copy of the Rust tests,
deduplicated them, then linked the untouched reference for answers. K
validates UTF-8 before construction. A short buffer leaves all bytes
unchanged. The state separator is a byte offset into the input. The first
slice passed 77 vectors, one private refusal test, two mutations and four
Wasm calls. Results in the first baseline below include call overhead.
No per-call heap storage in either splitter. Both borrow the same literals.
Rust accepts str, K also pays for validation. No integrated speed claim.

~~~csv
state_of 200000 calls per sample, borrowed UTF-8, no heap allocations in either body
round,rust_ns,k_ns,checksum
0,8327272,42446447,429496730380000
1,13186172,48856217,429496730380000
2,8348323,50740788,429496730380000
3,8242214,48237458,429496730380000
4,2074006,52258510,429496730380000
5,7969063,37605082,429496730380000
6,2148639,47676485,429496730380000
7,5001715,47669264,429496730380000
8,8090316,56959282,429496730380000
9,11062852,40876148,429496730380000
~~~
