# Durable study

[observed] The name fixture and 1,042 comparisons passed in the first
slice. The generated native header uses pointer, length and result.
The system ar refused rcsD, so the harness compiles the emitted C with
Clang. The byte predicate also rejects non-ASCII UTF-8 and all leading dots.

[observed] The joined test module passed 10 tests and 1,218 debug /
1,071 release frames on both targets. Lean approved 141/215 sites,
leaving 74 checked. An initial Wasm replay returned status 1 because
I passed flat arguments. The ABI takes three indirect slice descriptors
and a result address. The corrected driver compares all bytes.

The baseline uses 100 replays of 256 seeded put, page, drop, stop and
reopen commands. Observe get, names and every row after each command.
Measure nine alternating pairs after warmup with the median K/Rust
elapsed ratio and min to max spread. Peak RSS includes process overhead.

Pair | Rust ms | K ms | Rust peak B | K peak B
---|---:|---:|---:|---:
1 | 5.1847 | 2.0235 | 2785280 | 2277376
2 | 5.0215 | 1.9955 | 2768896 | 2277376
3 | 5.0963 | 1.7975 | 2785280 | 2277376
4 | 4.7703 | 1.6982 | 2801664 | 2277376
5 | 5.2394 | 1.6373 | 2818048 | 2277376
6 | 5.1954 | 1.8007 | 2785280 | 2277376
7 | 5.0908 | 1.6401 | 2752512 | 2260992
8 | 4.9905 | 1.5895 | 2801664 | 2277376
9 | 5.0520 | 2.0235 | 2785280 | 2260992

257 frames per replay. K/Rust median 0.353, range 0.312 to 0.401.

[inferred] This includes one reset before the 256 operations. The Rust
observer clones each blob by name for its snapshot. K copies the already
packed rows. This difference and reused buffers rule out a speed claim
about the underlying storage methods. The store has an 8 KiB test loan.
