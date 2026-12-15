# Diagnostic records in Laser K

Experimental port of exact-diag at fa6a2bcc. Shipping Rust stays in place.
The table maps public items to their implementation. See coverage.csv for implementation status.

| Rust item | K counterpart | Ownership and result |
|---|---|---|
| revision | dg_revision | K hashes arbitrary borrowed bytes and publishes 71 ASCII bytes |
| Class (Finding, Usage, Environment, Internal), Severity (Error, Warning), Applicability (MachineApplicable, PossiblyWrong, None), describe | dg_class, dg_severity, dg_level, dg_describe | Ordered tags, canonical spellings and terminal wording in K |
| ids constants and ALL, Id (name, class, severity, title), doc | catalogue slots, dg_ids, dg_doc | K table in declaration order owns names and anchors |
| Range (file, start, end, line, column), in_text | DgRange, dg_range | K owns clamping and Unicode character count |
| Diagnostic (id, class, severity, message, range, lost, expected, actual, related, host_fact, fixes, doc, consequences), new | indexed node tree, dg_new | K owns field and child nodes and UTF-8 bytes, constructs defaults and validates JSON |
| range, lost, expected, actual, host_fact, Related (range, note), HostFact (host, fact), related, fix, consequence | dg_set, dg_append | K replaces named fields or appends ordered children |
| Fix (title, applicability, action), command, edit, Action (Edit.files, Command.argv) | dg_fix, tagged action nodes | K owns command arguments and file lists |
| FileEdit (file, revision, replacements), Replacement (start, end, text) | file and replacement nodes | K owns input order and stable sort indices |
| plan_file, plan_edits, PlannedFile (file, before, after, bytes), EditError (Unreadable, Stale, OutOfRange, Overlap) | dg_plan_file, dg_plan_edits | K groups by path, checks revisions and every range, then publishes all plans or ordered errors |
| render, render_argv | dg_render, dg_argv | K owns depth-first layout, escaping and quote decisions |
| RECORD_SCHEMA | DG_SCHEMA | Immutable schema bytes |
| catalog::FixtureFile (path, bytes), Entry (id, layer, rule, input, record, repaired), ID_BUDGET, ENTRIES | file frames, catalogue slots, dg_catalog | K checks the table and joins fixture trees to ids, host supplies file bytes |
| catalog::find, show_files, Entry::diagnostic, explain, reference | dg_find, dg_show, dg_parse, dg_explain, dg_reference | K owns lookup, decoding, formatting and publication |

## Boundary

K checks text, allocates 16-word nodes and byte spans within exclusive
caller-supplied slices, and owns the trees and their indices through return.
A separate output slice receives the published prefix. The caller supplies
and releases all three backing allocations. `dg_run` returns the length, bit
32 on invalid input, or all ones to retry with greater capacity. Discard all
work on a trap. Its charge is unknown. `dg_in_text` writes four coordinates
and `dg_revision` writes the 71-byte digest directly. See LLP 0041.

| dg_run operations | Payload |
|---|---|
| 1, 2, 3, 5 | Bytes for SHA-256 or JSON for argv, rendering and record normalization |
| 12, 4, 13 | File-edit JSON, then ordered completions or a single path and file |
| 7, 8, 9, 15 | Entry archive and optional caller metadata for fixture checks, reference, explanation and checked id emission |
| 10, 11, 16 | Constant names and indices, schema and catalogue metadata |
| 14, 23 | New record by catalogue name or by explicit name, class and severity |
| 17–22 | File display, doc anchor, applicability, lookup, tree ordering and inventory check |
| 30–39 | Record updates and Fix constructors with JSON arguments |

Binary frames have a little-endian u32 length. K issues each distinct path
once in sorted order. The host calls the reader and returns the path, a
one-byte failure flag and either file bytes or the displayed error. K checks
the sequence and publishes plans only when all checks pass. Rust has no
cancellation operation on this synchronous interface.

The adapter retains Rust data declarations and derived Serde traits for
transport and for test code that calls Serde directly. K separately owns
record parsing, validation, construction and emission. The build adapter
performs filesystem traversal, reads bytes and writes Rust declarations
using K's ordered results. The K build embeds the schema and table from the
pin. Build diagnostics and arbitrary TOML inputs have partial coverage.

## Reproduction

Run in this directory on the lane Mac.

```bash
source /Users/ccheever/k-port/lanes/small-a/lane-env.sh
bash check.sh
bash check.sh bench
```

The first command rebuilds the Rust oracle, harvests tests and fixture
archives, checks K and the exact-op integration, then writes evidence.json.
The second prints one paired revision workload. Disposable workspaces,
vectors, joined sources and generated bindings stay under scratch.
Scaffolding comprises 787 lines in check.sh and oracle's top-level files
plus 399 in oracle/adapter. These are excluded from coverage.
