# Migration study

The stock release library answered 132 calls from 29 tests. Capturing
the calls at the imported function retained computed inputs and repeat
migrations. The first slice only replayed the two diagnostic predicates,
with exact, truncated and extended IDs. The initial 39 three-arm checks
refused a changed legacy ID. This gives no evidence about replacement
order, ownership or performance yet.

The repair slice passed 314 checks on all three arms. The scratch
observation build records the private visitor and raw parser stream.
It confirmed five public queries with retired edits, 144 initial or
Slate parse replies and 126 applications, including the empty visitor.
The unmodified library independently supplies the public results. The
paint request and final stages still require comparison.

## Press and list edits

The first press replay passed 438 of 440. Cases 198 and 204 both
returned the right refusal at the right location, but dropped the
state prefix from the quoted attribute. The oracle expected
“cannot migrate `:active -exact-press-scale`” and K returned
“cannot migrate `-exact-press-scale`”. The renderer now quotes the
complete attribute from the parsed document. The unchanged inputs then
passed all 440 checks and three additional private checks. The observer
records calls to attribute_value_end, including their order. The replay
withholds each reply until K asks for it. The independent public run
compares both full migration results and retired edits, including
messages and byte spans, on 132 inputs.

The number parser, decimal renderer and Unicode whitespace property
come from the group's existing base join. Its four files match snapshot
007 as well as the plan's 006. The document projection needs no direct
exact-motion calls. The cursor supplies the diagnostic ID predicate,
repair range insertion and UTF-8 boundary helpers. The group provides
local whitespace coalescing, string trimming and product adjustment.
K uses a local arena for pending moves, one for sorted edits, one for
replacement bytes and arenas for line starts and ancestor context.
Old and replacement offsets stay disjoint. Full output conversion is
the last step. Replaying a document for every parser reply trades time
for a short lifetime and a simple cancellation rule.

## Measurement

The primary workload and timing rule are in README.md. Seven alternating
pairs in bench.json each run 1,320 full migration calls per implementation.
The median times per call were 104.20 µs for stock and 112.26 µs through
the native K adapter. The median paired ratio was 1.33. Median process
peak resident memory was 4,816,896 and 4,669,440 bytes respectively.
The processes include parser, formatter, executable and startup memory.
These measurements cannot isolate K heap use. Process scheduling varied
substantially and the order reversed across pairs. No parity claim.
Both use optimized code with release LTO disabled for linking, and the
Rust workspace still ships its original code.

## Evidence limits and failed attempts

A concurrent warm-up of the disposable workspace saw the just-installed
adapter without its binding. Cargo printed “error[E0432]: unresolved
import `migration_ffi`” at migrate.rs:3 and migrate/press.rs:85. The
reproducible check builds the binding before running either suite.
No pinned source or test was changed. The K front end also rejected an
out binding, reordered constructor fields, elif and a numeric match.
The final implementation uses declaration order and nested conditions.

The generated differential uses seed 0x42f592a9. Short comments and
empty inputs are common. More complex branches compose list arguments,
scales, parser failures, control characters, old declarations and nested
expressions. Only valid UTF-8 can cross the Rust string API. The K-only
checks include invalid byte sequences. The typed File, token positions
and parent references are trusted parser results. Recovery from arbitrary
corrupt ASTs and inputs larger than the portable u32 document are outside
this interface. The group adapter exercises Rust siblings for parsing,
lexing, formatting and origin projection. A complete K-only syntax
pipeline still depends on the sibling groups.

## Mutations and integration

The two-fault sample per file first missed repairs.lsrk line 13
(replacing clip with false) and list.lsrk line 64 (allowing an index
at the end). A column of u32::MAX on a valid line and a document with
the token loan removed now catch those faults. The repeat of both
files refused all four mutations. In total the eight files refused
16 sampled mutations without timeout. Six separate binding bypasses
also failed the public comparison. This sample leaves untested faults.

An isolated Cargo workspace ran the unchanged 167 syntax tests and
205 contract-lower tests with the migration files replaced. In
particular the latter's attr_cuts suite invokes migration directly.
The three source-row claims in coverage.csv apply only to this group.

The combined repository gate reached the machine time limit during
the caps regression tests. The initial output was

```text
caps tests: spawnSync /opt/homebrew/Cellar/node/26.15.0/bin/node ETIMEDOUT
issues: spawnSync /opt/homebrew/Cellar/node/26.15.0/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.18s.
```

The compiler instructions permit running the same four commands
individually on this host. The migration checks use separate budgets.

Individual runs succeeded. Budgets passed in seven categories, all 22
caps tests passed and the issue format passed. The reference checker
reported 337 documents, 2,305 references in 60,906 files, zero errors
and zero unchecked references. The imported graph's Wasm build approved
3,182 of 5,109 sites and passed the same 440 vector checks as the
focused module. These totals include the graph's prerequisites.
