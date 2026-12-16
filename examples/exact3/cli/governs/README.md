# exact-governs in Laser K

Experimental port of the Exact3 `cli/governs` crate (`exact-governs`) at
`fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`. All nine Rust source files have
K counterparts that own their logic and data; the two Rust test files stay
Rust and are replayed. `coverage.csv` gives each file's status and rung, and
`evidence.json` the run behind it. Shipping Rust stays in place.

## Running the check

`check.sh` takes its tools and trees from the environment and names no lane
or absolute path. It needs `LASER`, `LASER_LEAN_CHECK`, `RUST_TREE` (or
`EXACT3_BASE`), `CARGO_TARGET_DIR`, `LASER_CACHE_DIR` and
`RUSTUP_TOOLCHAIN`. `WORK_DIR` is optional; without it the check works in a
new `mktemp -d`.

```bash
RUST_TREE=/path/to/exact3 ./check.sh
./check.sh bench                # paired citation-scan timing, oracle/bench.json
```

In order, it:

1. Checks every file under `vendor/` against the published copies under
   `examples/exact3/` and fails if one equals none (R13). `evidence.json`
   `vendored` lists the copies each one equals.
2. Certifies the citation slice with Lean (`--lean`), builds the pinned Rust,
   harvests the vectors and fails if they differ from `oracle/vectors.jsonl`
   (`GV_BLESS=1` rewrites the file for review). Most vectors come from the
   public API. The lexer, `#[path]` reader, ignore lists and the workspace's
   package map are private, so their answers come from the pinned file
   compiled with one appended accessor (`oracle/fuzz.py` checks the prefix
   byte for byte). Four vectors (`disk`) are Rust's answers on the pinned
   tree itself: every command the stock suites resolve.
3. Runs the citation vectors under `laser test` (native `-O3`, native
   ASan/UBSan with forced checks, Pilot) and requires six seeded faults in
   `cite.lsrk` to fail.
4. Compares `gv_unicode_class` with `char::is_alphabetic` and
   `char::is_alphanumeric` on every Unicode scalar under the pinned rustc.
5. Builds the joined crate for wasm32 and runs every vector there against
   Rust's answer, for every command of a trace (`oracle/wasm.mjs`). Its
   host serves the vector's files, or `$RUST_TREE` for `disk` vectors, and
   answers `git` with the outputs the real `git` gave when the vector was
   recorded. It grows K's loans when K asks, as the adapter does.
6. Certifies the joined crate with Lean and replays the request transcripts
   step 5 recorded under `laser test` on the three arms, after checking each
   command's final reply against Rust's answer (`oracle/replay.py`). Vectors
   that needed more than the base loans, and the `disk` vectors, are not
   replayed (`evidence.json` `replay_skipped`).
7. Runs the unmodified `exact-governs` and `exact-cli` test suites on stock
   Rust and through the adapter, unfiltered, and the whole-repository sweep
   with its public-interface probes (`oracle/repository.rs`) on both
   (rung 3).
8. R9: builds an adapter variant in which any one K entry returns early,
   requires each suite to reach exactly its listed entries, and requires
   each skipped entry to make a test fail.
9. R11: compares K with the unmodified crate on at least 1,000,000 seeded
   generated inputs for each of 15 entry points (`oracle/fuzz.rs`, with one module per family in `oracle/fuzz/`).
10. Seeds the mutations in `oracle/mutations.tsv` and requires each to be
    refused by a vector.

It writes `evidence.json` and exits non-zero while the unmodified suites fail
on stock Rust: four tests fail on this Exact3 pin with or without K (see
`BLOCKERS.md` in the lane root). Stock and adapter failure logs are compared
byte for byte and kept in `oracle/failures/`.

`kmutate FILE.lsrk --root . --run 'bash oracle/kcheck.sh'` runs one file's
faults against the committed vectors on wasm32 (with `RUST_TREE` set, for
the `disk` vectors). Every survivor got a vector, or a line in
`mutation-survivors.tsv`: a timeout, a stock test that catches it, or why
the changed program is the same program.

NaN results: owner entries carry TOML floats as JSON, where a NaN is `null`
on both sides; no NaN bits are compared (R4). Every other float is compared
bit for bit.

## Layout and line counts

- Ported K, 12 files: `cite`, `pool`, `path`, `record`, `tree`, `copied`,
  `answer`, `discover`, `unicode`, `checks`, `cli`, `lib` (`.lsrk`).
  `path.lsrk` is Rust's `std::path` on Unix (components, `parent`,
  `file_name`, `file_stem`, `strip_prefix`, equality and order).
- Vendored K, byte copies: `vendor/diag/` (`types`, `text`, `pool`, `parse`,
  `json`, `record` from `examples/exact3/diag/`); `vendor/base/` (`fields`,
  `text`, `number`, `radix` from base snapshot 006); `vendor/base/toml/`
  (`reader`, `position`, `diagnostic`, `render`, `projection` from the live
  `examples/exact3/base/toml/`, which is newer than snapshot 006 and is the
  only published source of toml's refusal text).
- Scaffolding, not counted as ported: `oracle/` (harvest, fixtures, fuzzer,
  replay, wasm runner, R9 and integration drivers) and `oracle/adapter/`.
  Line counts are in `research.md`. Generated ABI bindings are build output.

The build joins the files in the fixed order of `oracle/join.py`. Until
Update 6, records (`DgState`) could not cross K files. Update 6 allows it,
but the vendored diag is a byte copy that would have to become a module, so
the join stays (`research.md`).

## What K owns and what the host owns

K owns every decision of the crate: parsing the design record, citations,
manifests, copy records and the ownership map; the TOML and serde refusal
text; the module walk and lexer; target resolution and its cache; the answer
and its rendering. It owns its storage: the host lends three slices (`t`
words, `b` bytes, `ev` TOML events) and an output window, and K allocates in
them, publishes a result, or reports short storage (`~0`) before publishing
anything. Indices and lengths are `u32`.

K reaches the file system through a state machine (`gv_step` in `lib.lsrk`).
It returns a request and resumes with the completion. The host shim
(`oracle/adapter/host.rs`) only performs these requests (R10), and every
coverage row that reads files names them:

- read a file (`NotFound` answered as 1, any other error as 2, and the
  `std::io::Error` kept so the public API returns it unchanged);
- list a directory, each entry with its own `file_type` (file, directory,
  other) and its name (a string, or its bytes when not UTF-8);
- `metadata`, following links (directory, file, other, absent);
- `git rev-parse --show-prefix`, `git check-ignore -q .`, and `git
  --literal-pathspecs ls-files -z --cached --others --exclude-standard --`
  with the pathspec K names (a spawn failure is 255);
- request 7, which sets the base that later request paths are joined to.

Rust still owns, at rung 3:

- Those requests, through the shim.
- Copying K's JSON reply into the crate's public types, and the caller's
  values into K's input. This is hand-written, field by field, with no serde
  derive (R10): `oracle/adapter/kv.rs`, plus impls `build.py` writes from the
  stock declarations. Numbers are read with Rust's correctly rounded parser
  (`kjson.rs`). A path goes as a string or, when not UTF-8, as its bytes.
  The public types keep exactly the stock derives (`Copy` derives
  `Deserialize`, the answer types `Serialize`, as in the stock crate), and
  nothing in the adapter calls them. K reads every `.toml`, `.md` and `.rs`
  input, and K writes the `exact-cli` result JSON, text and findings.
- Holding what K published where the public API returns a reference:
  `Record` keeps `documents`, `problems` and `by_number` (K's index), and
  `Record::get` returns the entry at the position K selects (op 100).
  `Workspace::package` returns the map's entry with the path K names
  (op 106). K keeps no copy of a record: `governing`, `decisions` and
  `answer` send the caller's current documents each time.
- Growing the loans when K reports short storage. Offsets are `u32`, so a
  run whose working storage exceeds 4 GiB is refused where Rust would
  answer. The adapter stops growing at 2 GiB with a panic that says so
  (R12). The largest checked input, the whole repository, stays far below.

## Rust items and their K counterparts

| Module and Rust item | K counterpart | State and owner |
|---|---|---|
| `cite::Cite`, `scan` | `gv_scan` | K writes ordered byte-range triples into the caller's slice |
| `record::is_number`, `Status`, `word` | `gv_number`, `gv_status` | K, immutable spellings |
| `Pattern`, `is_dir`, `contains`, `within` | `gv_matches` (op 0..2) | K compares components |
| `Property`, `Document`, `Problem`, `Record`, `read`, `parse`, `get` | `gv_read_record`, `gv_record`, `gv_document`, `gv_finish_record`, op 100 | K parses documents, properties, problems and the first-wins index; `get` is K's lookup in that index |
| `tree::find_root`, `relative`, `Ignore`, `Kind`, `Source`, `Listing`, `files` | `gv_root`, `gv_relative`, `gv_ignore`, `gv_skips`, `gv_kind`, `gv_files` | K requests metadata, directory and `git` work, owns filters, fallback and sort |
| `copied::Copy`, `touches`, `Malformed`, `read_copies` | `gv_matches` (op 3), `gv_copies`, `gv_copy_error` | K parses with the base TOML reader and owns toml's and serde's refusal text and order |
| `Owner`, `owner` | `gv_owner` | K owns map traversal, longest match and the JSON entry |
| `answer::Scope`, `PropertyAnswer`, `Governing`, `governing` | `gv_governing`, `gv_adopt` | K selects and orders the caller's current documents |
| `Decision`, `Unknown`, `decisions`, `Check`, `checks`, `Answer`, `answer` | `gv_decisions`, `gv_checks`, `gv_answer`, `gv_doc_at` | K reads, groups and assembles; an index past the caller's documents is Rust's panic |
| `discover::Kind`, `Target`, `Test`, `targets` | `gv_targets`, `gv_manifest`, `gv_auto`, `gv_lex`, `gv_module`, `gv_path_attribute` | K owns manifest reading, automatic targets, module walk and lexer (Unicode 18 from base); paths compare as `PathBuf` (`path.lsrk`) |
| `checks::Workspace`, `read`, `package`, `resolve`, `resolve_piece` | `gv_workspace`, `gv_resolve`, `gv_resolve_test`, `gv_hints` | K owns package map, target cache (keyed as `PathBuf`), `--manifest-path`, flags and refusals |
| `cli::render`, `run` | `gv_render`, `gv_run` | K owns ordering, clipping, findings; `exact-op`'s `Request` and `Outcome` are projected by the adapter |
