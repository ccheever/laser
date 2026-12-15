# exact-governs in Laser K

Experimental port of the Exact3 `cli/governs` (`exact-governs`) crate at
`fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`. All nine Rust source files are
ported to Laser K; see `coverage.csv` for per-file status and evidence rungs.
Keep shipping Rust in place regardless of timing.

## Running checks

`check.sh` runs from any checkout and takes its tools and trees from the
environment (`LASER`, `LASER_LEAN_CHECK`, `RUST_TREE` or `EXACT3_BASE`,
`RUSTUP_TOOLCHAIN`, `WORK_DIR`, `CARGO_TARGET_DIR`, `LASER_CACHE_DIR`):

```bash
source "$LANE_ROOT/lane-env.sh" # or ~/k-port/env.sh with RUST_TREE set
./check.sh
```

Use `./check.sh bench` for the paired citation-scan workload (`oracle/bench.json`).
It compares complete ordered spans on the same UTF-8 corpus, alternates Rust
and K across six pairs, and records nanoseconds and peak RSS in KiB.

`check.sh` verifies Lean4 certification, runs 3-arm `laser test` (`native-o3`,
`native-asan-ubsan`, `pilot`), checks all 1,112,064 Unicode scalars against
`rustc`'s `char::is_alphabetic` and `char::is_alphanumeric`, replays all 154
vectors on Wasm32 via `node oracle/wasm.mjs`, compares unfiltered stock and
adapter runs of `exact-governs`, `exact-cli`, and the full repository sweep,
and confirms all 44 seeded mutations are refused. It writes `evidence.json`
and exits non-zero only when the unmodified integration suites fail (on
`fa6a2bcc`, stock and adapter produce bit-for-bit identical failure logs in
`oracle/failures/`).

## Layout and line counts

- **Ported K (`*.lsrk`, 2,974 lines across 11 files):** `cite.lsrk`,
  `pool.lsrk`, `record.lsrk`, `tree.lsrk`, `copied.lsrk`, `answer.lsrk`,
  `discover.lsrk`, `unicode.lsrk`, `checks.lsrk`, `cli.lsrk`, `lib.lsrk`.
- **Vendored K (`vendor/diag/*.lsrk`, 800 lines across 5 files):**
  `text.lsrk`, `pool.lsrk`, `parse.lsrk`, `json.lsrk`, `record.lsrk` copied
  unchanged from the local `diag` port.
- **Scaffolding (not counted as ported):**
  - `oracle/` (1,091 lines across 10 files): `check.py` (177),
    `integrate.py` (99), `mutate.py` (29), `record_inputs.py` (17),
    `replay.py` (65), `fixtures.rs` (364), `harvest.rs` (166),
    `repository.rs` (42), `wasm.mjs` (94), `mutations.tsv` (38).
  - `oracle/adapter/` (520 lines across 10 files): `build.py` (39),
    `host.rs` (152), `checks.rs` (90), `record.rs` (57), `answer.rs` (49),
    `tree.rs` (45), `discover.rs` (33), `cli.rs` (20), `copied.rs` (19),
    `cite.rs` (16).
- **Mutation audit:** `mutation-survivors.tsv` records every remaining
  `kmutate` survivor with its equivalence or defensive-guard rationale.
- Generated ABI bindings in `$WORK_DIR/abi/` are build output. No
  independent review (Rung 4) is claimed.

## Interface and ownership

The eight public modules of `lib.rs` correspond to the eight groups below.
K owns indices, byte spans, ordered node lists, scratch allocation, errors,
the target cache, and the decision to publish a result. The host lends
contiguous storage (`t: Slice[u64]`, `b: Slice[u8]`, `dst: Slice[u8]`),
performs requested filesystem and `git ls-files` operations, returns raw
completions, and frees the loans on drop. A short loan permits a retry from
the previous published state. Discard unpublished work on a trap. No async
cancellation or credit API exists in the source. Indices and lengths are
`u32`, byte totals `u64`. Text enters as UTF-8 bytes; no borrowed text
survives a call.

| Module and Rust item | K counterpart | Owner and state |
|---|---|---|
| `cite::Cite {number, section, start, end}`, `scan` | `gv_scan` | K orders byte ranges into the input, caller retains the original text |
| `record::is_number`, `Status {Holds, Fails, Unmeasured}`, `word` | `gv_number`, `gv_status` | K validates and maps immutable spellings |
| `Pattern {text, line}`, `is_dir`, `contains`, `within` | `gv_matches` (`op` 0..2) | K compares components, record owns patterns |
| `Property`, `Document`, `Problem` | `gv_document`, `gv_properties`, `gv_problem` | K record pool (`pool.lsrk`) holds strings, optional checks, line ranges and ordered errors |
| `Record {documents, problems}`, `default`, `read`, `parse`, `get` | `gv_read_record`, `gv_record`, `gv_lookup` | K builds a first-wins index, validates converse links and requests sorted file reads |
| `tree::find_root`, `relative` | `gv_root`, `gv_relative` | K owns ancestor search and lexical stack |
| `Ignore`, `read`, `Kind {File, Directory, Absent}`, `of`, `word`, `Source {Git, Walk}`, `word`, `Listing {files, source}`, `files` | `gv_ignore`, `gv_skips`, `gv_kind`, `gv_source`, `gv_files` | K requests metadata, git and directory operations, owns filters, pending directories, fallback and sort |
| `copied::Copy`, `touches`, `Malformed`, `read_copies` | `gv_matches` (`op` 3), `gv_copies` | K owns listing, local TOML subset parsing, required fields, serde-compatible type errors and error order |
| `Owner {Absent, Entry, Malformed}`, `owner` | `gv_owner` | K owns map traversal, longest match, nullable JSON and refusal |
| `answer::Scope`, `PropertyAnswer`, `Governing`, `governing` | `gv_governing` | K selects patterns and sorts stably by scope, proximity and stub |
| `Decision`, `Unknown`, `decisions` | `gv_decisions` | K requests bytes, skips unreadable files, groups citations and ranges by number |
| `Check`, `checks` | `gv_checks` | K merges commands and first known gate, preserves judge order |
| `Answer`, `answer` | `gv_answer` | K assembles result with private diagnostic lists, projects public JSON |
| `discover::Kind`, `Target`, `Test`, `targets` | `gv_targets`, `gv_lex`, `gv_unicode_class` | K owns manifest interpretation, roots, module stack, borrowed-slice lexer with Unicode 18 tables (`unicode.lsrk`), and test order |
| `checks::Workspace`, `read`, `package`, `resolve`, `resolve_piece` | `gv_workspace`, `gv_package`, `gv_resolve` | K owns package mapping, target cache across nested manifests, flags, filters, hints and failures |
| `cli::render`, `run` | `gv_render`, `gv_run` | K owns row ordering, clipping, screen allocation, refusal and findings. `Request` and `Outcome` are thin host ABI projections |
