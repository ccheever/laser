# Contract vocabulary

The vocabulary group owns read-only grammar, guide and help data and
one invocation's lookup and rendering state. The command group owns
argv and the stdout and stderr handles, including broken-pipe policy.
The caller lends initialized disjoint buffers and releases them after
consuming a successful prefix. K validates UTF-8 before lookup, chooses
all offsets and order, and refuses short storage with -1, malformed
input with -2 and overflow with -3. Discard unpublished bytes on failure.
No global mutable cache survives a call.

## Interface

These names follow the lead's shared schema. The implementation uses
the plan's pure writer interfaces. It does not publish a graph of shared
records. Each row travels as its ordered fields, described below. Private
views into constant tables hold byte ranges and never retain a loan.

| Rust item | K | Ownership |
|---|---|---|
| functions::Row { call, rule, example } | CliRow | vocabulary grammar |
| functions::Function { name, signature, rows } | CliFunction | vocabulary roster |
| functions::signature | cli_signature | signature writer |
| functions::functions, function | cli_functions, cli_function | ordered roster and row associations |
| vocab::run | cli_vocab_run | flags, seen names, ordered output and exit code |
| card::function_lines | cli_function_lines | standard and intrinsic call views |
| card::TagLine { tags, attrs, events }, tag_lines | CliTagLine, cli_tag_lines | card sections |
| card::steps, operations, part_calls | cli_steps, cli_operations, cli_part_calls | card sections |
| card::How { title, rule, kind, code }, hows | CliHow, cli_hows | fenced examples |
| card::card | cli_card | assembled help |
| concepts::Concept { name, title, names, answer } | CliConcept | guide sections |
| concepts::concepts, concept | cli_concepts, cli_concept | ordered sections and alias lookup |
| concepts::Concept::{contract,text} | cli_concept_contract, cli_concept_text | code and rendered text |
| frames::{note,command} | cli_frame_note, cli_frame_command | static notes and command suffixes |
| recipes::{RECIPES,PATTERNS} | CLI_RECIPES, CLI_PATTERNS | immutable guide tables |
| recipes::{recipe,pattern} | cli_recipe, cli_pattern | basename, aliases, summary and source views |

Rust tests retain their fixture helpers. The independent docs replay
compiles the original documents, blocks and patterns functions. K owns
an arena of CliVDocBlock rows for the pinned LF corpus. A sibling borrows
those rows for nearest-contract and design lookups within a section.
The replay compares lines, info strings, bodies, check markers, both
preceding bodies, the full starter sources and the three-route app.
Rust invokes the compiler, Forma checks and runner in the live suite.
The entries replay scans every K recipe for all five retired terms.
Its comparator reads the terms from the original Rust test. These are
fixture checks, with no claim of a general Markdown parser.

## Calling the library

`cli_vocab_run(args, dst, err, info)` takes UTF-8 arguments following
`vocab`, each terminated by NUL. An empty slice requests the card.
One NUL is one empty argument. K sets three u32 words in `info` for the
application exit code, stdout length and stderr length. Return -1 asks
for the necessary capacity. The caller can reissue the same immutable
input and discard the short attempt. An error exit from the command is
a successful transport with status 1 or 2 in word zero.

Three words are sufficient to collect separate streams. For interleaved
writes pass 4 + 2 × argc words. Word 3 counts pairs of cumulative
stdout and stderr ends following it. For each pair the host emits the
next stdout bytes, then the next stderr bytes. Emit the remaining bytes
at the end. Rust performs the OS writes and handles broken pipes. Message
boundaries within a stream are free to coalesce.

Single-key writers return zero for an absent name. The frame lookups
and signature writer publish plain text. Recipe and pattern results
contain a canonical key, NUL and the body or summary. The concept row
contains four NUL-terminated fields in schema order, with aliases joined
by comma and space. Contract blocks each end in NUL. Function data is
the name, signature (empty for intrinsics), zero or more call, rule and
example triples, then an empty call sentinel. Every field ends in NUL.
`cli_vocab_names` projects distinct call-cell names. `cli_vocab_blocks`
accepts a borrowed test document, including CRLF and Unicode padding.
`cli_vocab_list` selects the full listing with its JSON flag.

`cli_vocab_section` exposes private card projections for the original
unit tests. K selects the sections and computes the content.

| Kind | Contents |
|---|---|
| 0 | Rules body |
| 1 | Override key and value pairs |
| 2 | Indented function lines, then the intrinsic line |
| 3 | Tag, attribute and event lists, three fields per row |
| 4 | Indented step lines |
| 5 | Operations text |
| 6 | Part name and call pairs |
| 7 | Title, rule, fence language and source for each example |

The unit tests also require static references and separate lists.
`cli_vocab_views` emits u32 words. Kind 0 returns the rules range, 1
returns three lists per tag row and 2 returns name, title, alias list
and answer per concept. Each range is a half-open byte pair into the
original static card.md or concepts.md. Lists start with their count.
K stores the origins, selects the ranges and tokenizes the lists.
The Rust test adapter borrows the original constants for the lifetime
of those references. Refresh origins when either source changes.

`cli_vocab_fields` returns override pairs in key order (0), standard
calls (1), one intrinsic line (2) or steps (3). Fields except the single
intrinsic line end in NUL. K performs the sort using a 29-element
index array sized for the pin. Rust converts fields to the test types.
No cache, map reconstruction or display-line parsing remains there.

Private indexes store little-endian u32 offsets followed by bytes. The
first offset gives the end of the index. A final sentinel bounds the last
field. The catalogue lists 669 attributes and carries nine additional
spellings for direct lookup. Its 256 style rows use one-byte references.
One u64 tracks 50 concepts and two track 71 recipes during a text command.
The bounds suite checks these limits. A larger schema needs wider indexes
before importing another snapshot.

## Compiler calls in the test adapter

The four public Rust calls used here are compile, compile_path_all,
compile_path_source_all and compile_path_all_warned. The scratch
adapter loans their arguments to `cli_v_compile_turn`. K selects
shared kinds 0, 3, 4 and 5 respectively. oracle/turns.py stages
shared.lsrk, shared/compile_call.lsrk and shared/diagnostics.lsrk
unchanged next to compile.lsrk and links it separately.

The path and source are u32 lease IDs. The absent ID is 0xffffffff.
Pass the warned and mapped flags, previous (stage, value, map)
triples, final error and warning loans, the syntax refusal flag and
a destination of at least nine words. Each error has six IDs in
shared order. A warning adds its rank. K resumes the call, builds
the ranked warning and diagnostic arenas and writes a prefix.
The first nine words give stage, mapped, surfaces, warned, source,
plan, map, error count and warning count. Six words per published
error then warning follow. Return values are the total word count,
-1 for insufficient storage or -2 for an invalid request. Discard
the whole destination on failure.

Stages 10–19 name one external producer to run before calling back.
Stage 0 publishes a plan. Stage 1 publishes a refusal. Keep payloads
and the file and span leases live until the last row has been read.
The adapter still needs Rust producers for parsing and lowering.
The isolated observer compares plan bytes, source maps, full errors
and warnings with the original public functions. It checks the stage
sequence and detects a skipped call, a stock substitution and a
changed diagnostic ID separately for each test file.

## Build and reproduce

Run `./check.sh` with the environment in PORTING.md. Python 3, Node,
the pinned Rust toolchain, Laser, Lean, Git and kmutate must be available.
The default run writes evidence and compares integration failures
by target and test name against stock Rust. A regression fails the
check. The evidence records each exit and whether rung 3 passed. `./check.sh differential` runs the independent stages alone.
`./check.sh mutate` and `./check.sh integrate` resume after that build.
`./check.sh bench` prints alternating raw optimized measurements.

The source order is in oracle/command_replay.py and oracle/stage.py.
The join copies base snapshot 007, checks vendor files against the
syntax and lower ports, converts their leading two-space indentation to
tabs and joins helpers sharing private state. A K-only build needs no
Exact3 Rust checkout. With the Cargo target directory already set, run

```sh
mkdir -p "$CARGO_TARGET_DIR/vocabulary"
python3 oracle/prepare.py
cd "$CARGO_TARGET_DIR/vocabulary"
"$LASER" build tryout.lsrk --release --lean --static-lib libtryout.a --emit-abi tryabi
```

The differential run rebuilds the immutable documentation tables from
the pinned helpers and checks their bytes, counts and range origins.
To regenerate those tables for a reviewed source update, run
`python3 -B oracle/snapshots.py --write` with RUST_TREE set after the
differential build. Review the diff and rerun the check. The separate
declaration digest and catalogue keys guard the dependency inventory.
A changed dependency still requires reviewing its projected fields.
Only the oracle reads the Rust tree. Its immutable reference inputs are
the pinned library, private modules, docs, operation help and tests.
The harness checks both the original stdout and stderr bytes and their
merged order. The stock and adapted integration runs use a disposable
workspace and local Git index. The capture executable logs arguments,
then replaces itself with the real CLI so descriptors and exit behavior
are preserved. Missing tests after an abort are run separately. No
retries erase the failed target. A second pass invokes each assigned
test by exact name. The evidence links each observed vocabulary argv
to a zero-based index in oracle/inputs.json. Commands after an earlier
assertion can also have independent vectors without being observed
in that case. Other subcommands are listed separately. Test-only ABI
probes mark the returned data after real calls and check that every
adapter consumes those marks. They reject a substituted Rust answer
even when the original output matches. See research.md for evidence limits.

## Scaffolding

The oracle has 3,359 physical source lines outside oracle/adapter,
which has 544. check.sh adds 10 and the three pending producer examples
add 25. These figures include fixture tests and timing analysis,
exclude vectors and generated bindings and contribute zero Rust
coverage. The 21 top-level K files have 2,633 physical lines.
Vendors are separate.
