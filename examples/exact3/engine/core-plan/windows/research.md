# Evidence by slice

The first replay compiles the original private generations module in a
Rust fixture with a borrowed collection provider. The initial stack comes
from the inline unit test. A further empty pop, explicit zero and seeded
words exercise generation reuse. The 36 comparisons passed in all three
native test arms and wasm32. Changing the wrap guard failed the test.
This isolates arithmetic and says nothing about live map publication.

[Seven paired runs](baseline.json) alternate order, one million calls
per process, passing the same words from u32::MAX through 999998 through
black_box. Rust compiles the original match expression against one supplied
pop and K uses the release ABI. Both returned 499999500001. On this Mac,
both peak RSS readings were 1671168 bytes in every pair. The range of
times on the shared machine precludes a speed conclusion. Neither arm
allocates for the expression. This excludes tree traversal and storage.

## Mount store

CpWindowsMounts holds three arenas. A candidate is a separate owner
populated by read and restore loans. The walk yields one slot and asks
for that slot's children in document order. K reverses their push order,
handles already mounted wrappers, replaces stale descendants and retires
missing slots with number 1. The map is linear in the live window.
It can cost quadratic time for dense windows. Persistent clone and
traversal performance remain unmeasured. The oracle adds 11 live queries
and six walk positions from the original private exchange. The portable
test also exercises malformed rows and bounded arena refusal. A failed
exchange discards the candidate. The original test's literal map and
stack are copied through the owner for the wrap fixture only.
