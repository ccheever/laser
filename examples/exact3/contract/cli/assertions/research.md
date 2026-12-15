# Contract CLI assertion study

## Route segments

The minimal public fixture uses the invalid list in
tests/it/static_data_pages.rs. The oracle links the contract rlib and
checks the diagnostic ID for each of those sources. The segment answer
comes from the original private validator, included verbatim at build
time in the oracle alone. The extra vectors cover byte-class boundaries,
UTF-8 refusal, precedence, URL dot forms and a deterministic LCG stream.
None exercise page publication yet.

The validator borrows bytes and returns a scalar status. Base snapshot
006 supplies base_validate. A preliminary separator scan with a deferred
control error preserves the diagnostic for a control followed by a slash.
Testing the decoded dot spelling directly avoids allocating a lowercase
string. A real failure still needs its index and provenance from the
outer pass. The native checker retains residual bounds checks, including
the index after an encoded dot. These remain checked at runtime.

[Raw pairs](baseline.json) cover 410,000 calls per sample including
validation. Checksums all equal 734000. The five RSS readings per side
were 9216 KiB including startup and fixture compilation. Rust took
6.63–11.88 ms and K took 4.71–9.76 ms. The order flipped twice. These
data do not support a replacement claim. The first link attempt using
release/deps produced E0463 "can't find crate". Reading Cargo's JSON
artifact list fixed it. kmutate refused 40 of 40 faults on segment.lsrk.
