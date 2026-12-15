# exact-governs in Laser K

Experimental port of the Exact3 `cli/governs` crate (`exact-governs`) at
`fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`. All nine Rust source files have
K counterparts that own their logic and data; the two Rust test files stay
Rust and are replayed. `coverage.csv` gives each file's status and rung, and
`evidence.json` the run behind it. Shipping Rust stays in place.

## Running the check

`check.sh` takes its tools and trees from the environment and names no lane
or absolute path: `LASER`, `RUST_TREE` (or `EXACT3_BASE`), `RUSTUP_TOOLCHAIN`,
and optionally `WORK_DIR`, `CARGO_TARGET_DIR`, `LASER_CACHE_DIR`.

```bash
source ~/k-port/env.sh          # or a lane's lane-env.sh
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
   public API; the lexer, `#[path]` reader and ignore lists are private, so
   their answers come from the pinned file compiled with one appended
   accessor (`oracle/fuzz.py` checks the prefix byte for byte).
3. Runs the citation vectors under `laser test` (native `-O3`, native
   ASan/UBSan with forced checks, Pilot) and requires six seeded faults in
   `cite.lsrk` to fail.
4. Compares `gv_unicode_class` with `char::is_alphabetic` and
   `char::is_alphanumeric` on every Unicode scalar under the pinned rustc.
5. Builds the joined crate for wasm32 and runs every vector there against
   Rust's answer (`oracle/wasm.mjs`). Its host serves the vector's files, and
   answers `git` with the outputs the real `git` gave when the vector was
   recorded.
6. Certifies the joined crate with Lean and replays the request transcripts
   step 5 recorded under `laser test` on the three arms.
7. Runs the unmodified `exact-governs` and `exact-cli` test suites on stock
   Rust and through the adapter, unfiltered, and the whole-repository sweep
   (`oracle/repository.rs`) on both (rung 3).
8. R9: builds an adapter variant in which any one K entry returns early,
   logs the entries the two suites reach, and requires each skipped entry to
   make a test fail.
9. R11: compares K with the unmodified crate on 1,000,000 seeded generated
   inputs for each of 11 entry points (`oracle/fuzz.rs`).
10. Seeds the mutations in `oracle/mutations.tsv` and requires each to be
    refused by a vector.

It writes `evidence.json` and exits non-zero while the unmodified suites fail
on stock Rust: four tests fail on this Exact3 pin with or without K (see
`BLOCKERS.md` in the lane root). Stock and adapter failure logs are compared
byte for byte and kept in `oracle/failures/`.

`kmutate FILE.lsrk --root . --run 'bash oracle/kcheck.sh'` runs one file's
faults against the committed vectors on wasm32. It was run on all 11 files,
40 faults each. Every survivor got a vector, except those listed in
`mutation-survivors.tsv`: a timeout, a stock test that catches it, or why
the changed program is the same program. One line (`lib.lsrk:130`) is an
unreached guard, and says so.

NaN results: owner entries carry TOML floats as JSON, where a NaN is `null`
on both sides; no NaN bits are compared (R4). Every other float is compared
bit for bit.

## Layout and line counts

- Ported K, 11 files: `cite`, `pool`, `record`, `tree`, `copied`, `answer`,
  `discover`, `unicode`, `checks`, `cli`, `lib` (`.lsrk`).
- Vendored K, byte copies: `vendor/diag/` (`types`, `text`, `pool`, `parse`,
  `json`, `record` from `examples/exact3/diag/`); `vendor/base/` (`fields`,
  `text`, `number`, `radix` from base snapshot 006); `vendor/base/toml/`
  (`reader`, `position`, `diagnostic`, `render`, `projection` from the live
  `examples/exact3/base/toml/`, which is newer than snapshot 006 and is the
  only published source of toml's refusal text).
- Scaffolding, not counted as ported: `oracle/` (harvest, fixtures, fuzzer,
  replay, wasm runner, R9 and integration drivers) and `oracle/adapter/`.
  Line counts are in `research.md`. Generated ABI bindings are build output.

The build joins the files in the fixed order of `oracle/join.py`, because
records (`DgState`) cannot yet cross K files.

## What K owns and what the host owns

K owns every decision of the crate: parsing the design record, citations,
manifests, copy records and the ownership map; the TOML and serde refusal
text; the module walk and lexer; target resolution and its cache; the answer
and its rendering. It owns its storage: the host lends three slices (`t`
words, `b` bytes, `ev` TOML events) and an output window, and K allocates in
them, publishes a result, or reports short storage (`~0`) before publishing
anything. Indices and lengths are `u32`.

K reaches the file system through a state machine (`gv_step` in `lib.lsrk`):
it returns a request (read a file, list a directory, stat a path, run
`git ls-files` or `git check-ignore`) and resumes with the completion. The
host shim (`oracle/adapter/host.rs`) only performs the operation.

Rust still owns, at rung 3:

- The file and `git` operations themselves, through that shim.
- Copying K's JSON reply into the crate's public types, and test-built
  values into K's input. This is hand-written, field by field, with no serde
  derive (R10): `oracle/adapter/kv.rs`, plus impls `build.py` writes from the
  stock declarations. Numbers are read with Rust's correctly rounded parser
  (`kjson.rs`). The public types keep exactly the stock derives (`Copy`
  derives `Deserialize`, the answer types `Serialize`, as in the stock crate);
  nothing in the adapter calls them. K reads every `.toml`, `.md` and `.rs`
  input, and K writes the `exact-cli` result JSON, text and findings.
- Growing the loans when K reports short storage. Offsets are `u32`, so a
  run whose working text exceeds 4 GiB is refused where Rust would answer;
  the adapter stops growing at 2 GiB. No input in the checks comes near it.

## Rust items and their K counterparts

| Module and Rust item | K counterpart | State and owner |
|---|---|---|
| `cite::Cite`, `scan` | `gv_scan` | K writes ordered byte-range triples into the caller's slice |
| `record::is_number`, `Status`, `word` | `gv_number`, `gv_status` | K, immutable spellings |
| `Pattern`, `is_dir`, `contains`, `within` | `gv_matches` (op 0..2) | K compares components |
| `Property`, `Document`, `Problem`, `Record`, `read`, `parse`, `get` | `gv_read_record`, `gv_record`, `gv_document`, `gv_lookup` | K's node pool holds documents, properties, problems and the first-wins index |
| `tree::find_root`, `relative`, `Ignore`, `Kind`, `Source`, `Listing`, `files` | `gv_root`, `gv_relative`, `gv_ignore`, `gv_skips`, `gv_kind`, `gv_files` | K requests metadata, directory and `git` work, owns filters, fallback and sort |
| `copied::Copy`, `touches`, `Malformed`, `read_copies` | `gv_matches` (op 3), `gv_copies`, `gv_copy_error` | K parses with the base TOML reader and owns toml's and serde's refusal text and order |
| `Owner`, `owner` | `gv_owner` | K owns map traversal, longest match and the JSON entry |
| `answer::Scope`, `PropertyAnswer`, `Governing`, `governing` | `gv_governing` | K selects and orders |
| `Decision`, `Unknown`, `decisions`, `Check`, `checks`, `Answer`, `answer` | `gv_decisions`, `gv_checks`, `gv_answer` | K reads, groups and assembles |
| `discover::Kind`, `Target`, `Test`, `targets` | `gv_targets`, `gv_manifest`, `gv_lex`, `gv_module` | K owns manifest reading, module walk and lexer (Unicode 18 from base) |
| `checks::Workspace`, `read`, `package`, `resolve`, `resolve_piece` | `gv_workspace`, `gv_resolve`, `gv_resolve_test` | K owns package map, target cache, flags and refusals |
| `cli::render`, `run` | `gv_render`, `gv_run` | K owns ordering, clipping, findings; `exact-op`'s `Request` and `Outcome` are projected by the adapter |
