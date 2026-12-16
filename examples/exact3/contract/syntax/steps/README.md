# Contract syntax steps

The parser borrows the cursor group's published tokens and UTF-8 text. K
owns token progress, validation, staging, spans, block frames, diagnostics
and allocation within caller loans. The document owns committed rows,
cells, ranges, ordered edges, text, expression and name logs and CST events.
Only the enclosing cursor can publish a file. Short loans discard the
attempt. Retry with larger disjoint storage. A syntax error retains its
location and progress. Drop unpublished prefixes on cancellation or trap.

| Rust module | Public or parent-visible item | K counterpart | State |
| --- | --- | --- | --- |
| steps | is_launch | cs_is_launch | Borrow a Step tag |
| steps | same_launch | cs_same_launch | Borrow tags and selector bytes |
| steps | launch_word | cs_launch_word | Static spelling table |
| steps | LAUNCH | CS_D_LAUNCH_WORDS | Cursor dispatch table |
| steps | font_decl | cs_p_font_decl | Family name, weight ranges and ordered faces |
| steps | test_decl | cs_p_test_decl | Hosts, launch and perf validation, step order |
| steps | step | cs_p_step | Step and payload rows, expression occurrences |
| steps | str_lit | cs_p_str_lit | String and failure location |
| steps | launch_str | cs_p_launch_str | Nonempty argument |
| steps | step_number | cs_p_step_number | Sign and binary64 value |
| steps | request_method | cs_p_request_method | HTTP method |
| json | json_string | cs_json_string | Escaped byte output |
| json | json_value | cs_p_json_value | Bracket stack and number spelling |
| json | answer_fetch | cs_p_answer_fetch | Response and ordered headers |
| layout_step | expect_layout | cs_p_expect_layout | Measurements, offset, tolerance |
| layout_step | await_step | cs_p_await_step | Keyboard overlap |
| media_session | tap_media_session | cs_p_tap_media_session | Action and seconds |
| media_session | expect_media_session | cs_p_expect_media_session | Action presence or field |
| midi | tap_midi | cs_p_tap_midi | Input bytes or clock |
| midi | expect_midi | cs_p_expect_midi | Output bytes and time |
| midi | prefer_midi | cs_p_prefer_midi | State and port lists |
| sounds | sound_decl | cs_p_sound_decl | Source path |
| sounds | expect_sound | cs_p_expect_sound | Voice clauses |

Run `./check.sh` with the environment in PORTING.md and RUST_TREE
set to the pinned checkout. The coverage table tracks implementation
separately from this interface.

## Joining and calling

Use the lead's `oracle/join.py` with `lex tree members cursor steps`.
The group manifest lists 15 production files, 2,673 K lines.
The shared tree schema supplies type 163 for the 47 Step variants.
The reader uses type 179 for optional doubles, 198 through 200 for
optional failure and integer values, and 178 for a weight range.
Only an absent handle uses CS_NONE. A float cell contains its bits.

`cs_p_step`, `cs_p_test_decl`, `cs_p_font_decl` and `cs_p_sound_decl`
take PLAN.md's document arguments followed by the UTF-8 source, an
editable line index, stack and message length. The first call uses
`cs_p_init` and `cs_tree_new`, zero logs, and disjoint loans.
Reuse the line index with its parser. Tokens must be initialized lexer
rows ending in EOF, with valid UTF-8 text ranges and finite nonnegative
numeric magnitudes. Only a leading minus token supplies a sign.
The line index holds two words per source line. A pending perf frame
uses two stack words plus two per child. A child can use the unused
suffix for its own lists. These plain blocks emit no CST events.

A successful CsResult carries an AST row ID. A syntax error carries
the offending token ID with status 501 through 510. The adapter maps
these codes to the stable diagnostic names. Consume the message prefix
and the committed side effects, then let cursor decide recovery.
Status CS_STACK_FULL restores the parser and leaves the document and
log counts unchanged. Retry the whole production with larger slices.
The caller discards the whole generation after a trap.

`cs_steps_parse` accepts raw bytes. The Rust adapter uses
`cs_steps_parse_utf8` with immutable UTF-8 source and context strings
and text packed from lexer strings. The caller guarantees the encoding
for the lifetime of those loans. This avoids scanning all source and
token bytes on every top-level declaration. Both entries share the
same parser. Operations 0 through 5 are step,
test, font, sound, labelled string and labelled number. State words are
next token, side record count, message bytes, row count, cell count,
range count, edge count and text bytes. The raw entry checks encoding, stream
shape and occurrence capacity. It trusts the individual lexer rows.
The launch predicates accept shared tag ordinals, UTF-8 selector and
method bytes, and explicit method presence bits.

The raw entry checks state capacity before stream shape, then UTF-8 before
dispatch. An invalid operation gives CS_OVERFLOW. Expression IDs occupy
1 through 4,294,967,295. Only an allocation beyond the last ID gives
CS_OVERFLOW on a valid operation. The adapter reproduces Rust's
`source expression limit` panic for that case. Checked token word
counts and slice lengths reject an input too large for the ABI.
No source in the corpus needs that much memory. The limit tests use
synthetic counts and the real token stream of a short state expression.

## Reproduction

`./check.sh build` needs only the K tools and caches. It builds the
joined module and the version that imports 15 records, for native64
and wasm32. The full command also needs RUST_TREE, EXACT3_PIN and K_PIN
or LASER_PIN. It prints a fresh directory under CARGO_TARGET_DIR and
writes evidence.json there. Existing checkout evidence stays untouched.
The lead collects from that fresh directory. To publish a new run,
copy evidence.json from the printed directory after success.
`./check.sh bench` measures the five-step workload and the scaling
of 2,500 to 20,000 top-level tests.

The full check verifies each of the two Lean reports. It compares
the standalone native build with its Wasm equivalent and with the
standalone verification. It sums the graph's individual ABI reports
and checks both graph targets against that total. The graph verification
must also match the entry module's own report.

The default check matches the pinned mutation results to the compiler,
K sources, vendored bytes, replay scripts and vectors. See
oracle/sweep.json for the seed and per-file trials. `./check.sh mutate`
also runs kmutate on every file. Each trial builds a fresh copy,
compares both frozen Wasm corpora and checks refusal precedence and
capacity boundaries. The full check directly injects the three audit
faults and the quoted-failure fault on every run.

After a full run, `./oracle/reach.sh OUTPUT_DIRECTORY` instruments a
disposable copy of the compiler's C output, relinks the native adapter
and checks function entry during comparisons with the stock answers.
The normal build, integration tests and benchmark use unmodified output.

The scratch adapter replaces all six Rust files. It packs lexer rows,
loans backing storage, retries capacity refusals, materializes Rust AST
values and applies K's side records. The remaining parser and downstream
passes stay Rust in this integration. The launch vocabulary is a constant
at the adapter boundary. The parser logic and AST construction in K
build independently of Rust. The other groups own their coverage.

The differential build counts completed calls inside a scratch copy of
the generated bindings. Its nine skip controls and nine altered-reply
controls test calls and use of their results. Nine separate negative
builds substitute the corresponding Rust implementation one entry at
a time and require the specific missing-call diagnostic. The Cargo
integration and timing paths use untouched generated bindings.

The oracle directory contains 1,589 lines of test and build code outside
the adapter and 901 lines under adapter, including test-only tracing,
skip controls and installation scripts. Neither total counts as K port
coverage. The harness links stock Rust for public comparisons. A second
scratch copy exposes private methods for cursor observations. The byte
snapshots in oracle are zlib streams. Their hashes, the uncompressed
corpus hash and the Rust answer digest are in oracle/answers.sha256.
The extra corpus has separate compressed snapshots and hashes in the
rung 2 evidence.
