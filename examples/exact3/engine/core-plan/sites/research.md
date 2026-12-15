# Static sites experiment

[observed] The first slice parses canonical clock text without allocating.
Both parsers borrow the same string, use scalar temporaries and allocate
zero heap bytes per call. The Rust benchmark compiles the original
clock function verbatim with rustc -O. baseline.tsv records 452,000
calls per sample in ns with an alternating Rust control and a shared
checksum. The K measurements include the generated ABI. The first
113 answers compare with the extracted Rust function. This alone
cannot establish whole-file coverage or integrated performance.
