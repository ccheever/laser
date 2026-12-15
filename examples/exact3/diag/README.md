# Diagnostic records in Laser K

Experimental port of exact-diag at fa6a2bcc. Shipping Rust stays in place.
The table defines the intended interface. See coverage.csv for implementation status.

| Rust item | K counterpart | Ownership and result |
|---|---|---|
| revision | dg_revision | K hashes arbitrary borrowed bytes and publishes 71 ASCII bytes |
| Class (Finding, Usage, Environment, Internal), Severity (Error, Warning), Applicability (MachineApplicable, PossiblyWrong, None), describe | dg_class, dg_severity, dg_level, dg_describe | Ordered tags, canonical spellings and terminal wording in K |
| ids constants and ALL, Id (name, class, severity, title), doc | DgEntry, dg_ids, dg_doc | K table in declaration order owns names and anchors |
| Range (file, start, end, line, column), in_text | DgRange, dg_range | K owns clamping and Unicode character count |
| Diagnostic (id, class, severity, message, range, lost, expected, actual, related, host_fact, fixes, doc, consequences), new | DgNode tree, dg_new | K owns field and child nodes and UTF-8 bytes, constructs defaults and validates JSON |
| range, lost, expected, actual, host_fact, Related (range, note), HostFact (host, fact), related, fix, consequence | dg_set, dg_append | K replaces named fields or appends ordered children |
| Fix (title, applicability, action), command, edit, Action (Edit.files, Command.argv) | dg_fix, tagged action nodes | K owns command arguments and file lists |
| FileEdit (file, revision, replacements), Replacement (start, end, text) | file and replacement nodes | K owns input order and stable sort indices |
| plan_file, plan_edits, PlannedFile (file, before, after, bytes), EditError (Unreadable, Stale, OutOfRange, Overlap) | dg_plan_file, dg_plan_edits | K groups by path, checks revisions and every range, then publishes all plans or ordered errors |
| render, render_argv | dg_render, dg_argv | K owns depth-first layout, escaping and quote decisions |
| RECORD_SCHEMA | DG_SCHEMA | Immutable schema bytes |
| catalog::FixtureFile (path, bytes), Entry (id, layer, rule, input, record, repaired), ID_BUDGET, ENTRIES | DgFile, DgEntry, dg_catalog | K checks the table and joins fixture trees to ids, host supplies file bytes |
| catalog::find, show_files, Entry::diagnostic, explain, reference | dg_find, dg_show, dg_parse, dg_explain, dg_reference | K owns lookup, decoding, formatting and publication |

The host owns file I/O and lends bytes synchronously. K owns temporary allocations until return. Only successful results or explicit errors publish. The caller may retry a short output buffer and discards all work on a trap. See LLP 0041#parallel-handoff.

Run from this crate directory in Bash. The oracle scripts isolate unchanged copies of the pinned crate under scratch to avoid resolving unrelated workspace Git packages. Cargo metadata prunes the lock, then the scripts check the pins and use locked offline release builds. oracle/check.rs only compares outputs through generated bindings.

```bash
source /Users/ccheever/k-port/lanes/small-a/lane-env.sh
(cd oracle && bash rust.sh)
bash oracle/run.sh
```
