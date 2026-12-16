# Contract syntax scope

This group owns the five files in coverage.csv. The contract follows
[PLAN.md](../PLAN.md). Counterparts below describe the interface.
Coverage and evidence distinguish implemented and tested entries.

| Rust interface | K counterpart | State owner |
|---|---|---|
| STATUS_CALLS | CS_SCOPE_STATUS, cs_scope_status | K immutable spellings in declaration order |
| Kind (Component, Call, Style, Decoration, Atom, Keyframes, Timeline), Kind::what | CsKind tags 0 through 6, cs_scope_what | K writes the refusal noun into a loan |
| Elsewhere (file, unit, declared, declaring) | CsElsewhere | Loader supplies document IDs, including the list of declaring units |
| Missing (kind, name, span) | CsMissing | Scope pass appends references in encounter order |
| Scope (names, unit, elsewhere, missing, refused, roster, builtin_types, shapes, foreign_shapes, modules, data_bindings) | CsScope and indexed lookup loans | Loader lends immutable name tables and answers roster requests. K owns lookup, shadowing, ordered missing and refusal logs |
| Scope::elsewhere, Scope::foreign_shape | cs_scope_elsewhere, cs_scope_foreign_shape | K returns an index into loader storage |
| rescope | cs_rescope | Pass owns traversal, local frames, rewrites, rekeying and diagnostics |
| bindings, calls, sources, type_names | cs_scope_collect channels bound, called, sources and typed | K owns unique sets for a File |
| component_sources, component_sources_with_commands | cs_scope_collect on a Component | K also emits command visits in order. Caller executes the callback |
| summary, FileRefSummary (bound, members_bound, called, sources) | cs_summary, CsFileRefSummary | K reads one File and owns four distinct sets |
| motion::Part (Text, Computed), literal_roles, split_top | TemplatePart IDs, cs_scope_roles, cs_scope_split | K owns token offsets and forward and backward slot sets |
| resolve_clock_timelines, resolve_clock_timelines_in | cs_resolve_clock_timelines with local declarations or an explicit name table | K owns style and component traversal, shadowing, replacements and first diagnostic |
| implicit_notfound, implicit_notfound_view | cs_implicit_notfound, cs_implicit_notfound_view | K selects eligible route loops and builds replacement bodies in a private view |

All document handles are local to a single checked UTF-8 occurrence tree.
Rows, ranges, edges and backing bytes remain with its owner. A pass borrows
a private generation. A successful pass publishes the initialized prefixes.
The adapter can inspect the completed prefix on a language diagnostic to
preserve Rust's observable edits. Capacity failure cancels the tentative
generation. Retry starts with the original input. A trap discards all
unpublished work with unknown charge. No loan escapes.

Run ./check.sh with the environment in [PORTING.md](../../../PORTING.md)
and RUST_TREE pointing at the pinned Exact3 tree. Build output goes under
CARGO_TARGET_DIR. The harness and Rust adapter are excluded from coverage.

## Joining and running

Use sources.txt after walk in the lead's join. The standalone harness
takes the transitive subset of shared, base and walk declarations for
its ABI. The production graph uses the whole declared prerequisites.
The checked-in slots.lsrk is the required subset of the vendored
motion sources. The build checks that selection without Rust.

* `./check.sh build` verifies and builds the standalone library and
  the lead's graph on native64 and wasm32. It requires the pinned K
  environment, including K_PIN and EXACT3_PIN.
* `./check.sh` also needs Rust 1.100.1, the offline Cargo cache, Node,
  a C compiler and kmutate. It regenerates and checks the stock
  vectors, replays them, compares the full harvested corpus, runs the
  bypass controls and both Rust suites, and verifies the recorded sweep
  of 40 mutations per source. Only the printed scratch directory receives evidence.json.
  Copy that file here separately when publishing a verified result.
  The source checkout can stay read-only. The runner obtains its pins
  from the environment and checks the actual compiler and rustc versions.
* `./check.sh bench` runs the paired optimized timeline workload.
  It also checks all 15,000 renamed calls at four table sizes.
  Linux uses GNU time from PATH. macOS uses the child resource usage
  from wait4. The scratch directory holds bench.json.
* A changed sweep input or missing cache makes the full check rerun
  kmutate with two jobs. The fast stage runs relevant fixed K cases.
  On success the remaining replays run, then a linked Rust probe checks
  the mutated library against saved stock output. The check links the
  Rust side once. The raw results stay in oracle/mutations.tsv. A final
  regression stage repeats specific surviving edits in a fresh join.
  oracle/rechecks.json records the tests that fail after those edits.
  mutation-survivors.tsv explains changes with the same result.
  The cache pins source, vendored code, replay data, reference output,
  compiler and review files by content. New results stay in scratch.

## Calling the passes

Use checked tree rows and ranges as in PLAN.md. A text range and a list
range share the same index space. Each editable occurrence has a private
slot. The pass reads validated text and never retains or frees a caller's
storage. Supply a four-word meta loan containing the range count, byte
cursor, current unit and zero. Byte cursors are local u32 offsets into
one loan. Retain the document owner's u64 total across loans. On return
the fourth word counts four-word log records. Mark each newly allocated
range as text (kind 0) in the owner's side table. Resize text storage
and the kind table together. Arena work stacks are local to K.

The table contains four words per entry, namespace, key text ID, target
text ID and unit. Use namespaces 0 through 6 in Kind order for visible
names and 7 through 13 for unseen names with declared spelling as target.
Foreign shapes use 14 with file as target, in owner order. Builtins,
shapes, modules and data bindings use 15 through 18 with key as target.
The adapter passes full-width Rust unit IDs to cs_scope_page. Each
foreign owner list is borrowed in pages of up to 1,024 entries from
the end. K returns the last different owner or asks for the next page.
The filtered rows need only two unit values for same and different.
For large loaders K can omit a key absent even as a substring from
the input. The implicit action name is retained. Membership sets also
see the selected targets. The two lookup exports return table indices
or CS_NONE for absence.

Each lookup table is indexed once per pass in a K arena. A bucket links
original row positions in reverse loader order. Equality checks the
actual spelling. Local names use a separate index with a stack of saved
heads for restoring shadowed entries when a frame ends.
Clock resolution with own=true reads the File's timelines instead.

The clock and rescope statuses are 0 for success, 1 for a quoted clock,
2 for an unknown style identifier and 3 for ambiguous animation. Log 6
carries kind, missing name and span. Logs 10 through 13 carry message,
span and zero, including the nonfatal foreign shape refusal at 12.
With ask enabled, rescope status 4 puts a roster query text ID in
meta[3]. Read it before discarding the attempt. Append the boolean
reply byte and start again from the original generation. Reusing the
reply prefix avoids invoking a callback twice.

Collectors return the log count. Each record carries a channel, text
ID and two zeros. Summary channels 0 through 3 are bindings, member
bindings, calls and sources. The legacy collector puts member bindings
in 0, adds 4 for named types and uses 5 for ordered command visits on
a Component. Only the command stream retains duplicates.

The notfound predicate returns 0 or 1. The view pass returns a count
of parser requests, each holding an Each row, source text, home text and
route span. Append a fresh parse to the same private store. Pass that
request, File ID (CS_NONE if parsing failed) and first new row ID to
cs_notfound_reply. It returns the inserted node ID, CS_NONE for no
screen or CS_SC_NOMEM on search exhaustion. The home value is written
after parsing. The Rust adapter delegates parsing to the existing
sibling parser. This group does not replace that parser.

For the editing, collection and query passes, CS_NONE means insufficient
storage unless specified otherwise. The standalone literal role entry
accepts UTF-8 bytes and returns the count of triples of start, exclusive
end and role bits (1 for name, 2 for other). CS_NONE also covers malformed
UTF-8 here.

## Accounting

The ten production sources total 2,206 K lines, including 521 selected
motion lines. The test harness has 2,070 source lines under oracle/ plus
8 in check.sh. The separate adapter has 414 lines under oracle/adapter/,
including its schema-driven generator. This excludes vectors, generated
bindings and generated projections. Only the five Rust paths in the
ledger count for this group.

Rust still supplies public containers, the caller's roster predicate,
command callback and sibling APIs. The adapter projects fields used by
these passes, leaves inert fields with the original Rust values, and
converts K's completed rows, ordered events and diagnostics back to the
public types. The integration copy retains the original test modules
and removes the five production implementations. STATUS_CALLS is a
constant checked against the Rust spelling list. Kind::what calls K
each time and interns its result for the static Rust return lifetime.

## Audit cases

The role generator compares the private Rust animation module directly
with K. A second seeded pass compares untrimmed byte offsets and malformed
UTF-8, intrinsic membership, and clock decisions derived from a stock
timeline rewrite. The clock oracle obtains a fresh Rust decision on each
input. The generated File comparison drives rescope and clock resolution
on identical sequences of text and template attributes. Its output lines
carry the seed, input, result, rewritten value and missing-name stream.
The comparison fails at the first differing line. The pass reads typed
trees. Its only text decoding entry point is the literal role helper.
No assigned API returns floating-point numbers. Motion's internal
numeric classification is observed through token roles.

Input rows must be valid occurrence trees from the syntax builder.
A refused attempt publishes no newly allocated suffix. Growth saturates
at the binding limit before retry. The full occurrence tree and selected
table still have to fit in one set of u32-indexed loans. The adapter
cannot pass a single field larger than a slice or a larger projected
tree in segments. The harness checks endpoints at u32::MAX and one
past it without allocating those buffers. Tests also cover a full
work queue, empty and exact output space, and the quoted-clock error
that takes precedence over an earlier unknown name in the same style.
