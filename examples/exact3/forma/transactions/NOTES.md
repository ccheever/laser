# Transactions

Run `./transactions/check.sh` from Forma using the environment in the
root README. The group joins through transactions in manifest order.
Its scratch Rust build replaces history.rs, session.rs and file.rs,
in addition to the earlier integrated files. The edit provider now
includes all four edit files. The adapter invokes the provider at
K's request through the public Rust signatures. The history port itself has no edit-provider calls.

## Data and lifetimes

The input to a history read has three 48-byte design headers. Offsets
are absolute. Zero indicates no object. An absent version has empty
declarations. Strings and lists store byte and element counts as little
endian u32 values, followed by bytes or absolute offsets. The checker
layout also supplies the session design header. Its extension is

| Byte | Data |
| ---: | --- |
| 48 | Native parameter roots |
| 52 | Retained words |
| 56 | Keyframe references |
| 60 | Bindable, computed color, computed measure, absent retention bits |
| 64 | Checked tokens, including the typed value loans |
| 68 | Resolved icons |
| 72 | Synthetic expressions and strictness |
| 76 | Checker diagnostic line numbers |

K assigns the workspace rows and reports short loans. Callers grow
them and repeat the operation. Published streams contain lengths,
indices and bytes, with no reference into released workspace.
Typed output at the Rust boundary belongs to the caller.

### History

`forma_history_edits` validates declaration and condition uniqueness
before comparison. It follows the pinned implementation's traversal,
old names then new names that were absent, despite the opposite order
in its API comment. It treats the first component by name as
authoritative. The ordered three-way union stores one link to each
version and a token insertion anchor calculated by a reverse pass.
The branch index compares condition sets irrespective of spelling
order. Full and short parameter aliases are checked across versions.

Each event begins with a byte count and a tag. The all-ones string
length indicates absence. A read publishes edits or one refusal.
For an inverse, `forma_history_order` groups the stream into already
restored edits, conflicts, additions, changes and removals. It also
turns an ambiguous read into a conflict over declarations. Only K
decides whether a removed declaration can be restored. Axis simulation
checks the resulting default and every shared value's relative order.
The Rust adapter decodes typed operations and diagnostics.

### Session

`forma_session_file` selects operation indices in input order and
requests undo, ordinary editing or editing with application parameters.
After a successful change, K tracks synthetic candidates by index,
requests another check after a non-strict removal, and rejects a failed
design or strict expression. The adapter lends the parsed and laid-out
design and executes checker requests. K expands native parameter reads
once per folded spelling and retains each exact spelling. The shape
writer uses role accents, variation, motion dependencies, fonts, custom
properties, keyframes, icons, axes and dials to distinguish live edits
from rebuilds. The session compares typed fields and numeric fields
separately. Equality here follows Rust PartialEq. Numeric zero signs
compare equal and NaNs compare unequal. The original bits travel in
the packet. Output CSS and history text are compared byte for byte.

`forma_session_delta` selects changed names and returns indexes for
synthetic color values plus CSS patches for the application. The
unknown-file refusal follows processing of the known files.
`forma_session_unique` sorts path and name pairs and drops repeats.
Unified diffs preserve CR bytes and last-line newline status.

### File requests

`forma_file_step` drives read, declaration lookup, assignment, checking,
diff and callback. The simple callback asks the host to accept before
starting a write. `forma_write_step` requests symlink metadata, exclusive
creation, permissions, write, sync, a second read, rename and cleanup.
An unchanged candidate still requires the second read. A failed create
must leave an existing temporary file alone. A failed operation after
creation must remove the temporary file and preserve the first error.
The host performs path operations and returns OS error strings. It
does no preimage comparison. As in Rust there is no lock covering
the interval between the final read and rename.

## Evidence

The original private history tests run again inside the oracle example.
The file example replaces filesystem calls with a deterministic set of
completions and compares requests and errors. Unmodified integration
tests exercise real files. The public comparison also runs in fresh
scratch directories for each attempt, including failures.
The debug-escape ranges come from all Unicode scalar values under
the pinned Rust toolchain. The checker regenerates them before vector
harvest. The K replay checks both ends of the intervals.

Use `./transactions/check.sh audit` for the separate per-module
mutation sample. The replay calls every public transaction binding.
The three-arm check, Wasm build and ABI build include the entire
joined program. The separate mutation sample prunes unused lower
dependencies and keeps the transaction sources and replay helpers.

The seed-one audit tried 40 changes in each of the 15 transaction
modules. It rejected 581 and left 19 equivalent changes, documented
individually in [mutation-survivors.tsv](mutation-survivors.tsv).
The ordinary check validates the saved table against the source and
includes its digest. Run the audit command above to regenerate the
table itself. The 109 targeted changes are separate and rerun with
each full check.

The first full join passed 44 replay tests on each native arm and in
Node, from 773 records plus private probes. The joined ABI bypasses
33 source files. The public comparisons include 1,000 generated
history triples, 60 plans, 24 undo cases, two profile changes and
six file probes. All 22 omitted calls were detected. Check
[evidence.json](evidence.json) for the target counts and commands.
