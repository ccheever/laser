# Regions port study

Draft research for LLP 0042, 2026-12-15. Author Codex. Systems Exact3,
Verification and Interop.

## Loader substitution

[observed] The Rust loop splits only remaining template text but tests
uniqueness against the entire original template. K retains the original
slice and two offsets. One orders incoming slots and one publishes bytes.
An exhausted caller buffer has no published length. The actor can discard
the scratch and retry. Base snapshot 006 supplies search and UTF-8 validation.

[inferred] Measure loader-five with a present row, redirects and hints,
32 copies of a UTF-8 route token, equal owned Strings and a second Rust
run as noise control. Alternate order after warmup. Compare median paired
relative differences and the second through tenth order statistics of
eleven pairs. Record retained allocation capacity, excluding allocator
overhead. This is a section baseline. No adoption without a separate
integrated test and convincing parity across workloads. The lane brief
excludes reviewers. Astra, Fable and Neon seats remain open.

[observed] In the first [pairs](baseline.csv) K retained 377 bytes vs
512 for Rust for 293 payload bytes. K took longer on ten of eleven pairs.
The K adapter validates input and output and calls a separately compiled
routine. Rust already has valid text. This cannot isolate instruction cost.
The cursor syntax is sufficient here. No language change proposed.

## Loader and plan checkpoint

[observed] 260/268 tests passed before repairing nested literal markers.
Selection of redirect alternatives consumed a literal else branch in an
intermediate template. Leaving the whole literal block for the second
phase fixed eight comparisons. All 268 passed on all three native/Pilot
arms after repair. Native integration through the loader, router, guard,
literal and cold bridge adapters passed 25 library tests, one ignored.
The lane includes sanitize and its URL imports unchanged, plus base 006.
The fixed 4900-byte scratch covers the longer of the two frozen loaders.
The result uses caller storage. Cold script staging borrows route, clock
and control outputs. It retains no references after return. The existing
wire tags suffice for opcodes. A reusable library template selector would
reduce duplicated code once routing lands. No syntax change proposed.

## Script and continuation checkpoint

[observed] The scalar renderer borrows lowered values and emits all
reads before DOM writes. The dynamic bridge builds a getter for every
slot and schedules teardown on retirement. The continuation checks
the script wrapper and each exact edit and uses a fallible stable order
arena. One combined writer failed its Lean cutpoint check. Moving the
splice loop to its own function passed. A lexical loan over a test
array prevented a subsequent assignment (LSR1003). Initialize first.
These checks support keeping K unchanged.

[observed] The scoped adapter with scalar and continuation writers passed
25 and ignored one. The optimized generator compared one million inputs
each for SRI, collision, template point and loader substitution. The first
two cold mutations exposed missing capacity and malformed-wrapper
tests. The mutation run is sampled. [inferred] Stable insertion can cost
quadratic time on reverse-sorted edits. Profile it before deciding to
change the algorithm. Activation and publication costs remain unresolved.
