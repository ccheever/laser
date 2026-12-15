# exact-governs in Laser K

Experimental port of the developer command at fa6a2bcc. The interface below
is the design contract. See coverage.csv for what is implemented and tested.
Source the lane environment and run ./check.sh here. Use ./check.sh bench
for the citation scan workload. Compare complete ordered spans for the same
UTF-8 corpus, time repeated scans in alternating order and record peak RSS.
Keep shipping Rust in place regardless of timing.

## Interface and ownership

The eight public modules of lib.rs correspond to the eight groups below.
K owns indices, byte spans, ordered node lists, scratch allocation, errors
and the decision to publish a result. The host lends contiguous storage,
performs requested filesystem and git operations, returns raw completions,
and frees the loans on drop. A short loan permits a retry from the previous
published state. Discard unpublished work on a trap. No async cancellation
or credit API exists in the source. Indices and lengths are u32, byte
totals u64. Text enters as UTF-8 bytes. No borrowed text survives a call.

| Module and Rust item | K counterpart | Owner and state |
|---|---|---|
| cite::Cite {number, section, start, end}, scan | gv_scan | K orders byte ranges into the input, caller retains the original text |
| record::is_number, Status {Holds, Fails, Unmeasured}, word | gv_number, gv_status | K validates and maps immutable spellings |
| Pattern {text, line}, is_dir, contains, within | gv_pattern | K compares components, record owns patterns |
| Property {id, statement, check, status, line}, Document {number, file, title, stated, stub, governs, supersedes, superseded_by, properties}, Problem {range, message} | gv_document, gv_properties, gv_problem | K record pool holds strings, optional checks, line ranges and ordered errors |
| Record {documents, problems}, default, read, parse, get | gv_record, gv_document, gv_lookup | K builds a first-wins index, validates converse links and requests sorted file reads |
| tree::find_root, relative | gv_root, gv_relative | K owns ancestor search and lexical stack |
| Ignore, read, Kind {File, Directory, Absent}, of, word, Source {Git, Walk}, word, Listing {files, source}, files | gv_ignore, gv_kind, gv_source, gv_files | K requests metadata, git and directory operations, owns filters, pending directories, fallback and sort |
| copied::Copy {path, from, oracle, check, gate, file}, touches, Malformed {file, message}, read_copies | gv_touches, gv_copies | K owns listing, parsing, required fields and error order |
| Owner {Absent, Entry, Malformed}, owner | gv_owner | K owns map traversal, longest match, nullable JSON and refusal |
| answer::Scope {Path, Within}, PropertyAnswer {id, statement, check, status}, Governing {number, title, file, status, stated, scope, patterns, supersedes, superseded_by, properties}, governing | gv_governing | K selects patterns and sorts stably by scope, proximity and stub |
| Decision {number, title, status, sites, sections}, Unknown {number, sites}, decisions | gv_decisions | K requests bytes, skips unreadable files, groups citations and ranges by number |
| Check {command, gate, judges}, checks | gv_checks | K merges commands and first known gate, preserves judge order |
| Answer {path, kind, files_read, files_from, documents, decisions, checks, owner, unknown, malformed}, answer | gv_answer | K assembles result with private diagnostic lists, projects public JSON |
| discover::Kind {Lib, Bin, Test}, Target {kind, name, harness, tests}, Test {name, ignored}, targets | gv_targets, gv_lex | K owns manifest interpretation, roots, module stack, lexer and test order |
| checks::Workspace, read, package, resolve, resolve_piece | gv_workspace, gv_package, gv_resolve | K owns package mapping, target cache, flags, filters, hints and failures |
| cli::render, run | gv_render, gv_run | K owns row ordering, clipping, screen allocation, refusal and findings. Request and Outcome are host ABI projections |

The Rust oracle and adapter are scaffolding. Generated bindings are scratch
output. No independent review is claimed.
