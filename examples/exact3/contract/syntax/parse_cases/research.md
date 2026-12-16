# Parser case replay

The first slice compares every CollectionForm row with the frozen K
vocabulary and form selector. Four stock examples agreed in all three
builds. The caller lends a 256-byte buffer. This measures neither file
parsing nor the collection grammar. The first standalone Rust link
failed with E0463 because only exact-motion was on the search path.
Reading every rlib directory from Cargo's artifact stream fixed it.

## Combining grammar groups

Each installer expects its own scratch tree. Installing them successively
would restore Rust bodies that a prior installer had replaced. Instead each
projects the same reference into its own staging directory. The join takes
one owner per changed module. It uses the cursor's parser and adds the
grammar groups' transport fields. The view bridge has its own module name.
The grammar owners replace the original constructors that the members
adapter would otherwise wrap. Their Rust tests stay unchanged.

The first integrated run passed 167 syntax cases and one validation
regression. The observer independently linked to the original release
rlib and the adapted crate. Its 2,909 answers agreed byte for byte.
The scratch recorder logged 141 distinct producing tests including the
56 fmt and migrate tests brought in by the suite entry. Two workers have
no Rust thread name. The check runs them individually a second time to
prove each reached K.

The lexical comparison reuses the lead's Rust serializer. The three-arm
replay compares sizes and a 64-bit fold over every public result word.
Native and Wasm also compare all serialized words and text bytes exactly.
A first replay passed 58 of 60 batches. Cases 375 and 548 of batches 1
and 2 refused on every arm. Both had one raw template token and needed
more than two stack words. Increasing the independent stack loan fixed
the comparison without changing the vectors.

The first direct expression replay failed test_cs_cases_extent_6 on all
arms. A raw expression parses `-((3))` as unary negation. The attribute
caller must fold its numeric operand and widen the occurrence. The replay
now runs cs_p_attr_fold and cs_ex_occurrence, checking the sign bit and
the full source range. All 45 expression and 15 collection inputs passed.

Lean initially rejected both functions containing parser calls followed
by walks of the resulting stores. The diagnostic was
`LEAN CERTIFY_FAILED (951.04 ms, 5677/9107 sites Lean-certified, fail-closed mask applied)`.
The first cutpoint was the collection path loop. Moving the path,
occurrence and range walks into slice helpers kept all checks and yielded
`LEAN CHECKED` with 5,801 of 9,109 sites approved. The stream replay
had 723 of 1,223 approved. The remaining checks stay at runtime.

The first skip audit picked the shortest caller of each K entry.
The assignment test still passed with cs_decl_parse missing. It did
not need that speculative lookup. The audit now tries actual callers
until it observes a failed assertion or a propagated failure. For
cs_decl_parse this was origin_write_parses_four_point_operations.
Each of the 117 observed entries had at least one rejecting caller.
This demonstrates sensitivity per entry. It cannot show every caller
depends on each answer.

## Workload and memory

Run `./check.sh bench` to reproduce. The release builds use one
fixture per CollectionForm, prepared with the Rust parser. Each timed
sample visits the four declarations 100,000 times. The Rust side
computes forms and collects their tags. The K side allocates its output
vector in the host, borrows its bytes for cs_collection_decl_forms and
returns the used prefix. The harness compares both before timing and
reverses the timing order on odd pairs.

| Pair | Rust ns | K ns |
| --- | ---: | ---: |
| 0 | 6714792 | 7852417 |
| 1 | 5581750 | 5691208 |
| 2 | 5503041 | 5606208 |
| 3 | 8401833 | 4443667 |
| 4 | 5584209 | 6994875 |
| 5 | 4686083 | 4302625 |
| 6 | 5109750 | 3961458 |

The paired process peaked at 2,473,984 bytes. Separate runs took
7,660,167 ns and 2,424,832 peak bytes for Rust, 6,105,417 ns and
2,359,296 peak bytes for K. Peak RSS includes startup, fixture creation
and the warmup of both paths. These small, noisy samples measure just
the selector and its caller. They support no parser speed claim.

## Scope

The approved join provides the syntax group's shared records and base
helpers. This group added no local replacement for an Exact3 or external
crate. The tests use the real Rust motion dependency for the reference.
The K tests use existing syntax interfaces. The empty manifest keeps
test scaffolding out of the production join. There is no implementation
file here for kmutate. Targeted mutations exercise the K operations the
replay compares, in disposable source copies only.

The harness counts 140,929 observed boundary calls from 141 selected
tests. It deduplicates by operation, bytes and origin for the reference
comparison. Inputs include 64 seeded expressions and six boundary probes
in addition to the observed calls. The Rust suite independently checks
ordering, rekeying across sources, retained edits and deep stack cases.
The differential uses single-source Debug answers, so it relies on the
pinned Rust representation. A full parse is compared through the native
adapter. Wasm and the three-arm stream check exercise the lexical portion.
The direct grammar checks in K cover the focused collection and occurrence
cases. Printing, migration, inlining and parts of file assembly still need
their owners for a complete standalone K parser.

The first fault run caught the changed starting column in batch 0, the
served flag inversion in all four census tests, the erased descending
direction in collection 11, and the truncated endpoint and lost sign
in expression 6. Each change was tested separately. No compilation
failure, invalidated test entry or exhausted fuel counts as a rejection.

## Clean check on compiler 3214567e

The 152-source join built with RUST_TREE unset. Lean approved 11,935
sites on native64 with 5,200 residual and 11,905 on wasm32 with 5,190
residual. The native build also includes the lead's adapter view.
The recorded base verification command uses the syntax directory as its
anchor. Rechecking it found four matching snapshot 007 files and no copies.

All 124 three-arm replays passed. There were 60 batches of lexical
inputs, four collection census entries, 15 declaration cases and 45
expression cases. The direct native and Wasm comparisons matched 9,611
vectors containing 577,547 raw tokens, 453,485 logical tokens and 33
errors. The adapted observer agreed with Rust on 556 normalized parses,
1,058 raw parses, 139 format calls, 1,029 Slate calls and 127 migrations.
Of 208 rejected parses, 161 retained a partial file.

The integrated run passed 167 syntax tests and the contract-validate
test. The latter called 40 distinct K entries. The Slate scans accepted
and reprinted 124 apps, 540 other files and 304 semantics fixtures.
They recognized three deliberately invalid apps and five other invalid
files. Zero unexpected failures. All five K faults and 117 skipped calls
were detected. The nine assigned rows claim integrated replay only.
