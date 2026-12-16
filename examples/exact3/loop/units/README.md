# Unit catalog

The group owns four Rust implementation paths and six test paths.
The shared Unit and platform projections come from ../types.lsrk.
The planned public interface and the evidence boundary are separate.
The group's coverage.csv tracks the implemented subset.

| Rust interface | K counterpart | Owner and publication |
|---|---|---|
| Unit, Unit::gate, Platform, Awaited | LoUnit, lo_units_gate, LoPlatform, LoAwaited | Catalog owns the option, text and label tables. Borrow a validated row for a query. |
| BudgetDistribution, Units::budget_report_for | lo_units_report over ../shared/unit_catalog.lsrk | The report owns the loaded catalog, every price, path, owner, closure, event, case and message through publication. The host lends ten loans and reads the result words. |
| Units::load, load_blocking, load_measuring | lo_units_step operation 1 | Load job owns listings, input bytes, manifest graph and declarations until it publishes a catalog or unwinds. |
| Unit::price, hard_over, reads_unit_file, hourly_host | lo_units_price_value, lo_units_hard_over, lo_units_reads_file, lo_units_hourly_host | Catalog lends projections for immediate results. |
| control, file_unit, game_scope::game_path | lo_units_control, lo_units_file, lo_units_game_path | Pure path queries borrow UTF-8 bytes and return flags or a byte range. |
| blocking_policy::literal, read_only_prepare | lo_units_literal, lo_units_prepare | Policy scans the bytes and retains no storage. |
| Units::select, owner, closure | lo_units_step operation 3 | Selection owns the changed path projection and selected row IDs. The catalog retains dependency closures. |
| validate_product_resources, blocking_policy::check, game_scope::Scope | lo_units_step operation 2 | Validator owns refusal order, product cache names and platform ownership until transfer. |

Use the same environment as the parent check. The pricing workload will
compare batches of identical declared prices and observed CPU and wall
times. Record paired raw output and heap usage with a repeat of Rust as a
noise control. Keep the Rust implementation in place.

## Landed queries

The first slice implements gate, hourly platform, price selection, the
hard-over predicate, declaration filename extraction, control paths,
game paths, literal bytes and read-only preparation. The input gate
tags are absent, false, true in order. For platform, Linux is 0, macOS
is 1 and absence is 0xffffffff. Price queries assume at least one price
in a validated row. The option flag selects measured price first. A file
result is the UTF-8 length after `loop/tables/units/` before `.toml`,
or 0xffffffff for no match. The adapter borrows that range. The host
still owns table discovery, TOML and JSON decoding, dependency
selection and report publication.

The two timing data paths reachable under loop/tables/ are local string
constants until replay publishes the common predicate. No timing data
is generated from Rust. The other timing files are outside this prefix.

## Reproduction

Run `bash check.sh` from this directory. The control layer needs Python
3.9+, the same pinned environment as the parent, Node 24, Git and
offline Cargo. Builds and temporary indexed copies stay in scratch.
Only stable Rust observations are frozen. Live replay includes the two
test-generated temporary paths whose names change each run. Each
fixture has a separate Cargo target. Read [evidence.json](evidence.json)
for the commands. The adapter covers seven original table tests, four original
schedule resource tests, the contract and the registry integration test. See [the study](research.md) for two failures of
the wider unmodified suite. Reproduce that diagnostic separately with
`bash check.sh stock`. It returns nonzero on any failed suite.

Run `bash check.sh bench` to print the paired release timings and refresh
oracle/bench.csv. The mutation comparison is `bash check.sh fault`.
For the first three files run the following in order. Use price-fault for
budget.lsrk and rank-fault for rank.lsrk in place of fault.

```bash
kmutate "$FILE" --root . --run 'bash check.sh fault' --max 500 --jobs 2 --timeout 40
```

Scaffolding outside the K port totals 3,865 Rust lines of capture and
measurement, 1,300 lines of adapters and their local contracts, 39 lines
of query contract, 3,826 Python lines, 1,839 JavaScript lines and 208 Bash
lines. The capacity test adds five K lines. Shared projection code is
included once in measurement.
Generated ABI declarations and unmodified tests are excluded.

## Active budget sweep

lo_units_price_start borrows a table of five u64 words per unit. It
contains an optional prepare byte span, check byte span, a measured flag,
measured milliseconds and budget milliseconds. Missing prepare uses all
ones. Other spans pack byte start and count as in the schedule interface.
The UTF-8 loan need only last through initialization. Use the same price
rows for all events. The caller lends 1 + 8n initialized state words for n
units. A short loan reports the required size without changing any bytes.
Retry initialization on a larger loan. The active sweep owns the state
until the caller drops it.

lo_units_price_event receives the position, original row index, entering
flag and checked-arithmetic flag. It updates the chosen price of one
command group. Status 1 requests a valid index or sufficient state,
2 rejects an unmatched or backward close and 3 reports sum overflow.
Each refusal preserves the prior state. On success word 0 gives the
new total. At 1 + 6i the first three words per row i give the start
when active, nesting depth and completed coverage. The remaining words
and tree are private. The caller must pass the initialized state.
The Rust overlay projects the active rows into the iterator shape that
the existing report consumes. K computes the workspace sum, path ranges,
path and copy events, warnings and diagnostic order. Rust publishes
the final distribution.

Use `bash check.sh price-fault` for the sweep-specific mutation oracle.
The second timed workload runs complete 512-event batches over 128
rows and 32 distinct commands. Compare the same checksums after each
batch. Include initialization, updates and release. Measure projection
separately. Report requested allocation bytes and a Rust repeat.

## Distribution

lo_units_rank takes pairs of packed path spans and u64 prices. Lend
n+2 words for n paths. A short loan returns 1 without writing. Checked
overflow of the median numerator returns 2 with no result published.
On success the first two words give the number of leaders and the f64
median bits. The next words give up to five row indices in descending
price order, with paths ascending on ties. The remaining state is
scratch. The caller retains the original input and publishes the
corresponding paths. Empty input gives no leaders and positive zero.

## Package dependencies

lo_units_closure borrows a validated graph. The input directory orders
package names lexically, including dependency names absent from the
package map. The two slices are offsets with a final sentinel and the
concatenated dependency indices. An unresolved name has an empty
adjacency list. Use 0xffffffff for an absent root. A missing sentinel
returns zero. A short loan returns the required capacity unchanged.
For n names the caller lends 2+2n u64 words. Read the result count,
dependency edge visits, then that many ordered package slots. All
other words are private. Release the workspace after copying results.

Rust still interns names, builds adjacency lists from the existing
catalog and retains the lazy OnceLock used by callers of closure.
K owns the traversal, visited state, stack, count of examined edges
and ordered result indices. A cycle can reach the original package.
Use graph-fault in the mutation command for closure.lsrk.

## Declared trigger paths

The validator calls lo_units_trigger_step with operation 2, using the
protocol in the [lead plan](../PLAN.md). Input is a stream of UTF-8
paths prefixed by four-byte little-endian lengths. The caller retains
the parallel unit IDs and original paths. Lend 18 words of state and a
byte loan, initially empty. A shorter state returns 0xffffffff. State
words 16 and 17 hold the input cursor and next path ordinal. Keep any
grown storage alive and unchanged through the completion of the call.

Start with action 0. Request 1 grows the output to the size in word 6.
On request 6, run metadata following symlinks on the joined root and
input range in words 7 and 8. Supply the six-word completion with
sequence, result, errno, handle, generation and transferred bytes.
Only a nonzero errno marks a failed metadata call. Echo sequence,
handle and generation exactly. Action 1 delivers it. A stale completion
or incomplete reply leaves the current request outstanding. Deliver
its completion without reissuing the I/O. Use action 2 to cancel an
active job. No live handles need releasing after metadata.

Request zero ends the call. Status 1 and error 4 mean the published
bytes contain little-endian u32 indices in declaration order. Errors
1, 2 and 3 denote invalid operation, growth failure and malformed input.
The host borrows each indexed name and path to call
lo_units_trigger_message, which returns the byte count before writing
to a sufficiently large loan. Invalid UTF-8 gives all ones. It produces
the full Rust refusal line, without the newline between messages.

For automatic mutation tests use the following from the group.
The diagnostic sweep runs from the parent to include base 006.

```bash
kmutate triggers.lsrk --root . --run 'bash check.sh step' --max 500 --jobs 2 --timeout 40
(cd .. && kmutate units/diagnostic.lsrk --root . --run 'bash units/check.sh message' --max 500 --jobs 2 --timeout 40)
```

escapes.lsrk is static table data. The check regenerates it from all
1,112,064 Unicode scalar values with pinned rustc and compares each byte.

## Product resource checks

lo_units_resources borrows the package catalog's interned resource names.
Pack each name as a byte span in text. Keep a single slot for equal names.
The members array holds those slots. Its ranges use the same start and
count packing in units of members. A unit occupies 12 u64 words.

| Words | Meaning |
|---|---|
| 0 | Three-state gate tag |
| 1–2 | Simulator slots present, slot count |
| 3–5 | Presence of prepare, build_prepare and tool_build |
| 6 | Presence of an artifacts check key |
| 7–8 | Optional host tag, daily flag |
| 9 | Published resource slot or 0xffffffff |
| 10–11 | Exclusive range, prebuilt range |

Lend three u32 words plus one per name. The last words form the map
from resources to publishers. Status 6 requests more space without
writing. Zero accepts. Other statuses indicate the first failure in
Rust order. Read the unit, resource and publisher from words 0 through
2. Absent slots are 0xffffffff. Pass that reason, the ID and the
applicable names to lo_units_resource_message. Empty absent names are
permitted. Retry a short byte loan with the returned length. All loans
can be released when the caller has copied the line.

| Status | Failure |
|---|---|
| 1 | Simulator slot count or ownership |
| 2 | Gated cache participant |
| 3 | Publisher declaration or duplicate publisher |
| 4 | Publisher absent, on a different host, or read exclusively |
| 5 | Daily publisher with an hourly reader |

Use resources in the mutation command for resources.lsrk and
resource_lines.lsrk. The artifacts group owns the check key. The Rust
fixture supplies the presence flag until that parser is available in K.

## Blocking test arguments

lo_units_flags scans the words of one flag list. Kind 0 is Cargo,
1 is the test harness and 2 is Bun. Borrow a packed text span per
word and lend 2+n u32 state slots for n words. K handles bare switches,
following and inline values and the allowed Cargo profiles. It stops
at the first bad word. Slots zero and one contain the rejecting word
index (or all ones on success) and positional count. The following
indices identify positional words encountered before the stop. In the
three Rust callers the positional callback always accepts. Bun uses it
to collect test paths. No arbitrary callback is part of this interface.

Return 0 accepts. Return 1 names an inadmissible flag or value and 2
rejects the Cargo profile. For either refusal, lo_units_flag_message
takes the kind, status and original bad word. A short byte loan returns
the required size. Unknown kinds return 3 from the scanner. A short
state loan returns 4. Both leave the loan unchanged. The command scanner below splits the command and harness sections.
The caller still validates filesystem coverage.
Use flags in the automatic mutation command with one worker.

## Package and file lookups

Lend n directory spans to lo_units_dirs with their text bytes. Use an
offset in the high 32 bits and byte count in the low half. K returns
the minimum slot count, 2n+1. A shorter loan stays unchanged. K builds
an open-addressed index and the last of any repeated keys wins. Keep
the slots opaque and pair them with the same spans and text for the
lifetime of the catalog. The current test adapter projects the pinned
catalog and rebuilds the index per call.

lo_units_owner takes a UTF-8 path of at most 4,294,967,293 bytes. It
tries the full name, then prefixes at slashes from right to left,
then the empty name. The high half of the result counts attempts.
The low half is the directory row plus one, or zero for no match.
The adapter supplies names in the same row order. lo_units_reads_file
borrows the whole-table flag, optional source, path spans and text.
Only the exact directory loop/tables/units has wildcard meaning.
Use lookup in the automatic mutation command with one worker.

## Module registry selection

The stock integration test checks the registry row for changes under
modules/packages and modules/schema. Run the same case through the
debug adapter and then bypass the K report. The test binary uses the
debug bypass because Cargo compiles the library without cfg(test)
for integration tests. Only the scratch overlay has that switch.
The replay covers the single case. Rust assembles the JSON selections.

## Workspace budget

lo_units_wide takes the same five words per row as the price sweep,
the corresponding text and one flag byte per row. The low two bits
hold the gate option. Bit 2 marks a present budget. Unused numeric
payloads are zero. Every blocking row has a measurement or budget.
Lend 3+8n u64 words for n rows. A short loan returns 1 with no write.
A checked sum overflow returns 2 with no published output. In release
mode addition wraps. Return 0 publishes the total, the number of
blocking steps, the count of conflicting rows and their indices in
declaration order. lo_units_wide_message uses the conflicting row
identifier to report the required byte length or write the refusal.
Use wide in the automatic mutation command with one worker.

## Blocking commands

lo_units_command_step owns step splitting, Unicode trimming, literal
validation, the three allowed scripts, numeric Cargo assignments, the
harness separator and the order of Bun file checks. It calls the K
flag parser and checks test filename suffixes before asking for a
covered file in the checkout. The adapter calls the K path
validator below and uses the host is_file operation for that request. The separate
Bun checks for game scope still use the Rust steps parser.

Lend a valid UTF-8 command shorter than 0xffffffff bytes, n u64
words and n+7 u32 state slots, where n is the command byte length
divided by two and rounded down, plus one. Start with action 0.
A short loan returns 12 without writing. Return 11 requests one
covered file. State words 0 and 1 locate its start and byte length.
Preserve command, words and state. Resume with 1 on success or 2
if refused. A final return 0 accepts and 1 through 10 name the first
refusal. Pass that code and the span from state to
lo_units_command_message. It returns the required byte length even
for a short loan. Code 0 and unknown codes emit nothing.

Run the automatic mutation command from the parent for each of
files.lsrk, command.lsrk and command_lines.lsrk.

```bash
(cd .. && kmutate units/command.lsrk --root . --run 'bash units/check.sh command' --max 500 --jobs 1 --timeout 40)
```

## Selection margin warnings

lo_units_every returns a message when a measured row covers every
path in a nonempty selection and exceeds 3,000 ms. Supply the total
number of priced paths, this row's coverage, the measurement option,
its ID and its command. lo_units_margin checks the sum against the
configured margin. Supply the copy flag, sum, margin, path, command
spans in active row order and command text. A copied declaration needs
no list of commands.

Both calls return zero for no warning. Otherwise they return the
required length and write only when the loan is large enough. A
non-UTF-8 command returns all ones. The path caller probes with an
empty list before collecting active indices. K orders
path diagnostics and supplies path and copy events.

```bash
(cd .. && kmutate units/margin.lsrk --root . --run 'bash units/check.sh margin' --max 500 --jobs 1 --timeout 40)
```

## Game and GPU steps

lo_units_game_step borrows one parsed step. Both span lists refer to
the same UTF-8 pool. Each word has its byte offset in the high 32 bits
and length in the low 32 bits. The first list contains assignments
and the second contains arguments starting with the executable.
The result is 0 for refusal or 1 for acceptance. A low word of 2
asks for Cargo manifest and membership resolution. Its high word
counts the arguments after the subcommand and before the first
double dash. The adapter gives that prefix to the membership query below.
The shell parser remains in Rust. K checks the join spans below.

```bash
kmutate scope.lsrk --root . --run 'bash check.sh scope' --max 500 --jobs 1 --timeout 40
```

## Row refusals

lo_units_violations takes a blocking command refusal or the empty
string for success. Supply the row ID, optional preparation command
and optional measurement. The function checks the read-only rule
and 3,500 ms limit. It emits zero to three messages in command,
preparation and measurement order. Each has a little-endian u32
byte length followed by exactly that many UTF-8 bytes. The function
returns the total length and leaves a short destination untouched.

```bash
(cd .. && kmutate units/review.lsrk --root . --run 'bash units/check.sh review' --max 500 --jobs 1 --timeout 40)
```

## Blocking row selection

lo_units_route receives the gate value, presence of the source and
preparation command, which scope to select, and path spans in one byte
pool. If package is true the last span is the package directory or an
empty string for a missing package. Only ordinary path spans can be
workspace controls. The input list must contain at least one path
after dropping those controls for the row to qualify for game scope.

Start with action zero. A return of zero skips this row. One asks for
its violations. Two and three ask the scope to validate the check and
preparation command respectively. Four and five ask for their Bun
paths to be checked. On success resume with that number. On failure
resume with one. K orders these calls and short-circuits on failure.

```bash
kmutate route.lsrk --root . --run 'bash check.sh route' --max 500 --jobs 1 --timeout 40
```

## Written and resolved paths

lo_units_covered_step uses the main action and completion layout,
operation 2 and 18 u64 state words. Bind the checkout root and unit to
the job. Input is a borrowed UTF-8 word. Keep the initialized byte
loan and state between calls. Op 37 with flag 1 canonicalizes the
bound root. With flag 3 it canonicalizes the byte path at the input
span in the loan. Retain the successful answer and return its byte
count. Op 1 requests at least size bytes of initialized storage. Keep
the old prefix, copy the retained result into the output span and
complete with its byte count. Each canonicalization runs once.

Op 20 asks whether the unit reads the UTF-8 input span. Flag 5 checks
the normalized spelling, flag 6 the suffix of the resolved path. The
result word carries a Boolean. Report errors in the error word.
A zero op and status zero publish the canonical target in the output
span. Any refusal maps to an absent path. Capacity is limited to u32
byte offsets. The wrapper still calls the receipt group's Rust reads
query and the operating system. The blocking command caller checks the
file type. The game scope caller needs only a covered path.

```bash
(cd .. && kmutate units/covered.lsrk --root . --run 'bash units/check.sh covered' --max 500 --jobs 1 --timeout 40)
```

## Command chains

lo_units_chain walks the parsed steps of one game command. Use bun
false for step validation and true for the file checks that follow.
Start at action zero with the original UTF-8 command and empty tables.
A reply of two requests shell parsing from the artifacts group. Resume
with three if parsing failed. Otherwise resume with two and lend the
same tables for the remaining calls. Each pair of row words holds
the join span or all ones for None and a span of argument indices.
Words contains byte spans of arguments. All byte spans reference text.
Each span has its start in the high word and count in the low word.

Zero rejects and one accepts. Otherwise the high word gives the
one-based step to validate. A nonzero low word requests the Bun file
at that zero-based argument index. Resume with the token on success
or one on refusal. The step callback includes the original assignments.

```bash
kmutate chain.lsrk --root . --run 'bash check.sh chain' --max 500 --jobs 1 --timeout 40
```

## Cargo workspace selection

lo_units_membership receives the number of manifest arguments, the
first spelling if any and the canonical checkout root. Action zero
returns zero for refusal or two to ask the artifacts group for a
relative manifest. Resume with one and its normalized path. An empty
path denotes failure. The high word of a reply gives the required byte
count. Low word four requests a larger destination. Retry with action
one. Low word three asks the host to canonicalize the bytes written.

Resume with action two and the canonical answer or an empty slice.
Lend a table of workspace pairs, a table of member pairs and the
package spans. A workspace contains its manifest span and a span of
words in the member table. Each member contains its manifest and
package name. All string spans refer to the same pool. K compares
the resolved bytes with the normalized path under the root. It takes
the first matching workspace and checks every requested package there.
Zero rejects, one accepts. The caller retains all loans and performs
the artifacts option projection.

```bash
kmutate membership.lsrk --root . --run 'bash check.sh membership' --max 500 --jobs 1 --timeout 40
```

## Budget path ranges

lo_units_ranges receives pairs of u64 words. The first is a byte span
in the path pool. The second uses bit zero for a declaration, bit one
for a package directory and bit two for a package with inputs. Lend
one package row per package in insertion order, followed by declared
paths. Names can repeat. The same package has one directory.

K needs 3 + 8n words and returns that size without writing on shortage.
On success it writes the count of distinct paths, selected paths and
visited nodes including implicit prefixes. Next are six words per
distinct path in component order. These give the first input ordinal,
the half-open start and end in the selected names, one plus the owner
ordinal or zero, flags and the exclusive end of a new owner span or
zero. The flags retain bits zero and two after inheritance and add bit
three for an included path. The remaining words are private scratch.

The group check compares both frozen and freshly harvested inputs.
Run the sweep separately on index_order.lsrk and index_ranges.lsrk.

```sh
kmutate "$FILE" --root . --run 'bash check.sh index' --max 500 --jobs 1 --timeout 40
```

## Path pricing events

lo_units_event_kind takes the gate and this unit's path pairs. It
returns zero to skip, one for the workspace rule, or two to request
package selection. Only two requests the dependency closure. K
retains timing files that a workspace unit also declares explicitly.

lo_units_endpoints takes the ordinary path count, total count, unit
rows, path pairs, owner spans and path text. Each unit row contains
the raw gate and two spans of words, first in the path table and
then in the owner table. The owner span must be empty unless the
kind is two. A path pair contains a text span and a half-open range.
Owner spans contain ranges in selection order. Each range packs its
start in the high word and its exclusive end in the low word.

Reserve 6 + 2 times the sum of total count, path pairs and owner
ranges. A shorter loan returns the required word count unchanged.
The first three words hold steps, path checks and the event count.
The next total count plus two words give offsets for each position
including the final close. Event words begin at 6 + 2 times total
count. Each word is twice the original unit index plus one for an
entry or zero for an exit. Preserve order within one position.

```bash
kmutate endpoints.lsrk --root . --run 'bash check.sh endpoints' --max 500 --jobs 1 --timeout 40
```

## Timing input declarations

lo_units_timing_inputs borrows a unit id, path and command spans and
a byte pool. Commands include check, prepare, build_prepare, tool_build
and requires in that order. Lend writable scratch as long as the longest
command. All ones reports insufficient scratch. Zero accepts. Otherwise
the return value is the required length of the UTF-8 diagnostic, written
only when the destination has room. No scratch data persists across calls.

A literal path declares exactly that input. K also searches the path
components and command words for references. Repeated slashes, dot
components and a leading ./ may therefore create a reference without
making a declaration. K lists missing declarations once in byte order.

Run the mutation sweep once per scanner source.

```bash
for FILE in timing_paths.lsrk timing_words.lsrk; do
    kmutate "$FILE" --root . --run 'bash check.sh timing' --max 500 --jobs 1 --timeout 40
done
```

## Game and GPU workspace probes

lo_units_workspace_step accepts operation one, a canonical Unix root
and 21 state words. Keep the same root throughout. Word 16 is the
accepted workspace bit set, game then GPU. Word 17 selects the current
workspace. Word 18 retains root length. The other two words retain
request and response lengths. Use the first 16 words according to PLAN.

Operation 37 requests the canonical spelling of the supplied path.
Report error two only for NotFound. A success retains the returned
path bytes. Other errors retain a UTF-8 reason and report error one.
Operation 20 requests the metadata callback using the supplied list
of arguments separated by zero bytes. Keep the parsed workspace at
the handle on success. On failure retain the UTF-8 reason and report
error one. Report the retained length on either operation. A subsequent
grant resizes the slab to the requested byte count, keeps its prefix
and copies exactly the retained response to the output span. Never
repeat the operation when granting. Commit only handles in the final
successful mask. A refusal with error two or three supplies a diagnostic
in the result span. Error three preserves the original process stop.

K supplies both manifest names and all arguments. The process module
supplies lo_process_reason. The standalone harness stages its policy
source without the import used only by the rest of that group. The
joined build consumes the production module itself.

Run this sweep from the parent directory so the copy has the
process policy module.

```bash
(cd .. && kmutate units/workspaces.lsrk --root . --run 'bash units/check.sh workspaces' --max 500 --jobs 1 --timeout 40)
```

## Path diagnostic order

lo_units_warning_order takes packed UTF-8 path spans and a text pool.
Reserve twice the number of spans. A short loan returns that required
size without writing. On success it returns the same size and publishes
the permutation in the first half. Ties preserve input order, including
duplicate names with distinct diagnostics. The second half is scratch.

```bash
kmutate warning_order.lsrk --root . --run 'bash check.sh warning_order' --max 500 --jobs 1 --timeout 40
```

## Copied declarations

lo_units_copies borrows the same n price rows as lo_units_price_start
and one shared byte pool. Each unit also has four words holding its id,
optional source, optional package and gate. The gate uses the catalog's
low two bits with bit two set for a whole-table reader. Each of the m
declarations has file, suffix, check, package and preparation spans.
Use all ones for an absent string. An empty string has a real offset.
Lend 1 + 8n initialized state words and 2 + 4n + 2m result words.

The first two results give the number of steps and the visit count.
Starting at word 2 + 2n + 2m, each visit has the original copied unit
ordinal and the total price. Only a zero status publishes the visits.
One indicates a missing row or storage, two and three are active sweep
errors, and four means an invalid copied source prefix length. Whole
table readers stay active across all visits.

Run the automatic sweep on each of copy_keys.lsrk and copies.lsrk.

```bash
kmutate "$FILE" --root . --run 'bash check.sh copies' --max 500 --jobs 1 --timeout 40
```

## Repeated catalog lookups

A lookup record starting with 0 supplies the directory table, query,
visit count and one-based result. A 2 carries a path, visit count and
result using the most recent table in this file. A 1 is a separate
unit-file query. The writer compares both packed ranges and directory
bytes before reusing a table. The first owner lookup in each trace must
supply the table.

The K generator groups identical tables and packs at most 16 distinct
queries per test. Every path exercises the short and full index loans.
Each Wasm lookup also checks an oversized index and canaries. The timer
allows five seconds per 256 records, and the harness checks the number
of observations against both input files.

## Declarations, validation and selection

These slices replace the Rust bodies of parse_unit, validate,
apply_settings, pooled_limits, undeclared and select through
LOOP_UNIT_BYPASS adapters. Rust still lists and reads the tables,
interns the catalog and computes artifact keys.

| Rust body | K entry | Owner and publication |
|---|---|---|
| parse_unit | lo_units_decode | The caller lends events, text, rows, dst and unit words. K tokenizes with the vendored TOML reader, projects schema 4 and writes 26 header words plus lists. A negative result is the refusal length in dst. Zero publishes nothing and asks for larger loans. |
| Unit::validate | lo_units_definition, lo_units_definition_message | The first failing check wins. Only success publishes the trimmed path ends. The message is Rust's text, with debug quoting for paths. |
| Units::apply_settings | lo_units_settings, lo_units_settings_message | The command index lives in the caller's cells and is reused for the assignment plan. A refusal discards every row. |
| pooled limits | lo_units_limits, lo_units_limit_message | Presence bits choose simulator, browser and margin over the schedule defaults. Zero publishes the limits and the reserved pool count. |
| budget path projection | lo_units_projection | Directories and roots feed the prefix index. Named timing files follow in byte order. |
| Units::undeclared | lo_units_declared | A resumable query. It requests the owner and then the prose classification only when needed. |
| Units::select | lo_units_select, lo_units_select_message | A resumable scan whose state words are zeroed by reply 0. It asks for owners, undeclared paths, read hits and closures in Rust's order and writes one tag per row. |

Each slice has a frozen Rust harvest in oracle/, a live harvest in
the full check, a Wasm replay that also checks short loans and
canaries, K tests in the three modes, one million native comparisons
and named faults. The kmutate ledgers and their reasons are in
oracle/*-kmutate.tsv and mutation-survivors.tsv. A mutant that
never finishes is rerun by oracle/retry.py with a bound of ten times
the unchanged check.

## Budget report on the shared catalog

report.lsrk replaces the whole body of Units::budget_report_for. It
imports the published records and lo_catalog_load from
../shared/unit_catalog.lsrk and LoSpan from ../types.lsrk.

| Rust | K |
|---|---|
| commands map, wide_ms and the identical-command errors | lo_units_report_prices, lo_units_report_wide |
| Prefix, Paths and path_cases | lo_units_report_keys, lo_units_report_index, lo_units_report_named, lo_units_report_owner_table, lo_units_report_edges, lo_units_report_closure, lo_units_report_events |
| Active and the sweep with record | lo_units_report_sweep |
| the every-path warnings | lo_units_report_every |
| path_errors order | lo_units_report_order |
| copy_costs | lo_units_report_copy_keys, lo_units_report_copy_cases, lo_units_report_copies |
| median, ranking and truncation | lo_units_report_cases, lo_units_report_result |
| the five SelectionWork counters | words 6 to 10 of the result |

`lo_units_report(w, text, inputs, margin, rows_wanted, checked, a, g,
b, c, d, e, f, result, priced, dst)` loads the catalog projection, then
reads per-package input flags from `inputs`. Loans a to dst are
numbered 1 to 10. A short loan returns `1<<63 | loan<<48 | need` and
publishes nothing, so the host grows that loan and retries. A refused
catalog returns `1<<62 | word`; a failed step returns
`0x4000010000000000 | step`. On success the result holds wide_ms, the
median bits, the case count, leaders, errors, priced words and the five
counters, then (name span, ms) per leader and one dst span per error.
The priced rows are (path span, sum, count, unit indices).

The adapter (oracle/report_adapter.rs) converts Units to catalog words
with oracle/report_data.rs, retries short loans, and builds
BudgetDistribution, the errors and the priced rows from K's words.
`LOOP_UNIT_BYPASS=report` returns an empty report, and the contract
and the registry test both fail with it.

The counters match on a fresh Units. Rust caches each package closure
in a OnceLock and counts closures and dependency edges only when it
fills one. K computes the closures the report needs within each call.
After an earlier report or selection on the same Units, Rust counts
only the closures not yet cached and K still counts all of them. The
harvest and the comparison use a fresh Units for every report.

Evidence:

- 600 frozen harvested reports (oracle/report.jsonl), plus a live
  harvest in the full check. Both are replayed on wasm32 from empty
  loans, checking every result word and counter.
- K tests in the three modes for a subset of the vectors.
- 1,000,000 native comparisons of the stock report with the K port,
  with and without priced rows.
- 16 named faults in the Wasm replay.
- The kmutate ledger in oracle/report-kmutate.tsv.

`bash check.sh report` stages the joined module (oracle/stage.py) and
replays the frozen vectors. It is the mutation oracle.


## Table load on the shared steps

load.lsrk exports the four steps of ../shared/unit_load.lsrk to the
adapter: lo_units_load_entries, lo_units_load_keep, lo_units_load_unit
and lo_units_load_message. oracle/load_adapter.rs replaces three Rust
pieces of the unit table load:

| Rust | K |
|---|---|
| the body of toml_files (entries, kind checks, TOML filter and the two refusals) | lo_units_load_entries, then the host's symlink_metadata per entry, then lo_units_load_keep and lo_units_load_message |
| the unit name filter and its refusal in read_declarations | lo_units_load_unit and message 3 |
| `{file}: disappeared` | message 4 |

The host stats in K's entry order and stops at its first error other
than NotFound, as toml_files does. K then checks the entries before
it, so a kind refusal ahead of that error still comes first. The stock
toml_files stays as lo_stock_toml_files for lo_load_contract. That
contract compares the port with it on the real listing, on a scratch
tree with a file root, directories, a link and missing entries, and on
the name rule. `LOOP_UNIT_BYPASS=load` returns no files, and the
contract and both reader tests must then fail.

## Owner map on the shared steps

owner.lsrk exports the two steps of ../shared/unit_owner.lsrk to the
adapter: lo_units_owner_map and lo_units_owner_of. oracle/owner.py
replaces the `owner_by_directory` HashMap of Units with LoOwnerMap
(oracle/owner_adapter.rs). LoOwnerMap holds the package projection and
the table K builds in load_with. Units::owner asks lo_units_owner_of for
every lookup and counts the directories K reports as path_checks. The
stock lookup is removed under the adapter. The generated comparison
keeps the stock map and asks the same K steps through a sorted
projection of it, so 1,000,000 lookups compare the published map with
the stock one. `LOOP_UNIT_BYPASS=owner` skips the query and
`LOOP_UNIT_BYPASS=dirs` empties the table; the contract must fail under
each.

lookup.lsrk still exports the earlier lo_units_dirs and lo_units_owner,
which the harvested lookup vectors replay on wasm32. The adapter no
longer calls them.
## Requirements on the output table

output.lsrk exports lo_units_missing, the `lo_output_missing` of
../shared/process_output.lsrk. oracle/output.py replaces the body of
Unit::missing_requirements: Rust still runs each requirement through
the caller's closure and returns its first error, and
oracle/output_adapter.rs projects each command and Output as a row of
the shared table. K decides which runs failed, trims and cuts each log
to its last 2,000 scalars and writes the message. The stock body stays
as lo_stock_missing_requirements for the contract, which compares both
over 604 fixed and seeded runs. `LOOP_UNIT_BYPASS=requirements` returns
None instead of K's message; the contract and the unmodified
tests::followup::requirements_resolve_the_configured_executable_in_the_working_tree
must fail under it.

