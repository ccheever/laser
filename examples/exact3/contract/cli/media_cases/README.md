# Media, typography and icon inputs

Run `./check.sh` here in the lane environment. The
[corpus observer](../corpus_cases/README.md) records each
original test body's calls before the assertions run. The two
failing names match the unmodified integration suite. A separate
probe submits 28 paragraph cases after the layout assertion fails.

| Original file | Cases | Source calls | Stock failures |
|---|---:|---:|---:|
| it/fonts.rs | 5 | 22 | 0 |
| it/icon_forms.rs | 1 | 0 | 0 |
| it/icon_path_readers.rs | 4 | 0 | 0 |
| it/link_runs.rs | 5 | 5 | 1 |
| it/media.rs | 2 | 8 | 0 |
| it/media_session.rs | 4 | 63 | 0 |
| it/sound.rs | 7 | 38 | 0 |
| it/svg.rs | 34 | 1476 | 0 |
| it/svg_use_foreign_object.rs | 5 | 40 | 0 |
| it/symbol_ink.rs | 5 | 6 | 0 |
| it/symbol_tint.rs | 10 | 33 | 0 |
| it/text_item.rs | 2 | 4 | 0 |
| it/typography.rs | 7 | 31 | 1 |
| Total | 91 | 1726 | 2 |

K compares the raw and logical token streams, spans and payloads
of 1,754 inputs. The raw stream has 77,920 tokens. The plan reader
and writer check 674 images including bake calls and terminal
output. The result suite checks 1,802 responses and warnings,
including the authored test JSON from the sound and media suites.

The kernel schema owner's icon parser reads 13 forms. Accepted
inputs must return all four original fields and the winding rule.
Four source-reader tests supply a further 4,951 file, path and
text inputs. The K reader counts definitions, calls and other
occurrences, handles declaration scope, recognizes source file
extensions and detects JavaScript readers. The harness preserves
every invocation, including duplicate inputs. Sorting the framed
records stabilizes their digest across directory traversal orders.

Rust performs the original Git and directory reads and supplies
the file names and bytes. Those operations, the underlying CLI
compiler and the media runtime remain outside this group's K
coverage. The comparisons exercise the actual test inputs.
