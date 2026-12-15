# Static sites experiment

[observed] The first slice parses canonical clock text without allocating.
Both parsers borrow the same string, use scalar temporaries and allocate
zero heap bytes per call. The Rust benchmark compiles the original
clock function verbatim with rustc -O. baseline.tsv records 452,000
calls per sample in ns with an alternating Rust control and a shared
checksum. The K measurements include the generated ABI. The first
113 answers compare with the extracted Rust function. This alone
cannot establish whole-file coverage or integrated performance.

[observed] Validation checks ranges before following them. Component
fan-out uses a LIFO stack to preserve Rust discovery order. The caller
lends capacity and can retry a short stack. Splitting expansion from
the traversal loop let Lean accept the cutpoints. Each horizontal port
uses one temporary u32, first for its exact height in layout units and
then for the final flag. The clip rule and scroll defaults use vendored
schema functions. The opcode widths come from core-eval/wire.lsrk
and UTF-8 validation from base 004. The projection receives decoded
plan links instead of the plan port's Arena tables. It does not need
a new shared type. No original K examples were changed.
