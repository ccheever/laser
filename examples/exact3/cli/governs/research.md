# Port notes (`cli/governs`)

## Summary of results

On compiler `2f0700f0c59dbe568fb89bcc0548a577065dcede` and `rustc 1.100.1`
against Exact3 `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`:

- **Rung 1 (Lean4):** Standalone `gv.lsrk` (`cite.lsrk` + `vendor/diag/text.lsrk`)
  certifies with 48 approved / 25 residual sites. The full joined crate
  `all.lsrk` certifies with 2,713 approved / 1,245 residual sites.
- **Rung 2 (Differential, Wasm32, Mutations):**
  - 154 harvested vectors (581 host-protocol steps) pass identically on all
    three `laser test` arms (`native-o3`, `native-asan-ubsan`, `pilot`;
    107 joined tests + 1 cite test) and on Wasm32 (`286,232` bytes via
    `node oracle/wasm.mjs`).
  - All 1,112,064 Unicode scalars match `rustc 1.100.1`'s
    `char::is_alphabetic` and `char::is_alphanumeric` via `gv_unicode_class`.
  - All 44 seeded mutations (6 in `cite.lsrk`, 38 in `oracle/mutations.tsv`)
    are refused.
  - `kmutate` was run across all 11 implementation `.lsrk` files (140 faults
    total). Real gaps surfaced by `kmutate` were closed with new Rust-harvested
    vectors (`Copy::touches` as `op=3`, walk-mode `.gitignore` suffixes and
    wildcards, `Kind::of`, TOML comments/floats/non-sequence `copy`,
    `resolve_piece` shell metacharacters, nested block comments/`b'x'`/`pub(crate)`
    in `discover`, hyphenated property IDs, converse-link mismatches, and
    sequential `<100` reset). That audit also caught a real wording mismatch in
    `copied.lsrk` when `copy` is not a sequence, fixed via `gv_invalid_type`.
    Every remaining survivor (mostly unused dummy `bool` returns, O(1) sort
    fast path, defensive guards, or checks covered exhaustively by
    `unicode_check`) is documented in `mutation-survivors.tsv`.
- **Rung 3 (Integrated parity and blocker):**
  - Unmodified `exact-governs` tests: stock and adapter both produce
    `39 passed; 3 failed; 0 ignored` with byte-identical failure output
    (`oracle/failures/stock-exact-governs.txt` == `adapter-exact-governs.txt`).
  - Unmodified `exact-cli` dependent tests: stock and adapter both produce
    `163 passed; 1 failed; 0 ignored` with byte-identical failure output
    (`oracle/failures/stock-exact-cli.txt` == `adapter-exact-cli.txt`),
    including all governs render fixtures.
  - Full repository sweep across all 16,067 tracked paths (`749` documents,
    `832` properties, `32` problems, `1` copy record, `18` commands): stock and
    adapter produce byte-identical output (`sha256:
    ba13e417d75a367f91bf0231bc37e24d7d31aa450e25b1f9b6dfb4ea68d27440`).
  - Rung 3 remains blocked solely by the four genuine stock failures on Exact3
    `fa6a2bcc` (see `$LANE_ROOT/BLOCKERS.md`). All 11 rows stay at Rung 2.

## Dependencies and shared helpers

- **`vendor/diag/` (5 files, 800 lines):** Unchanged copy of the local `diag`
  port (`text`, `pool`, `parse`, `json`, `record`) supplying UTF-8 width
  checks, state/writer records, and JSON/TOML primitive scanners.
- **`unicode.lsrk` (54 lines):** Local Unicode 18 `is_alphabetic` and
  `is_alphanumeric` tables packed as 3,920 bytes of `(lo<<11)|(hi-lo)` binary
  search ranges with `gv_utf8_scalar`. We originally vendored
  `examples/exact3/base/snapshot/005/text.lsrk` (440 KiB, dominated by an
  unused `BASE_PAIRS` case-mapping table), but Pilot's interpreter took over
  4 minutes across the ~100 joined `laser test` cases evaluating a file with
  a 440 KiB `const` array. Replacing it with the compact packed byte-slice
  table brought 3-arm `laser test` back to ~197 s while maintaining 100%
  parity across all 1,112,064 scalars.
- **Local TOML subset (`copied.lsrk`):** Replaces external `toml`/`serde` for
  `copied/*.toml`, `owners.toml`, and `Cargo.toml` manifests (tables, arrays
  of tables, dotted/quoted keys, `#` comments, strings, integers, floats,
  booleans, and `serde`-compatible type-error messages).
- **`exact-op` (`cli.lsrk` + `oracle/adapter/cli.rs`):** `exact-op` is an
  interface-only crate (`Request` / `Outcome`); K owns result JSON, terminal
  text, and diagnostic findings, and the adapter projects those fields into
  `Outcome`.

## Architecture, ownership, and key fixes

- **Host state machine (`lib.lsrk`):** K suspends in a node frame `(op, stage)`
  and returns `(tag << 32) | len` into `dst`. The host executes the requested
  operation (file read, directory list, metadata kind, terminal width,
  `git ls-files`) and resumes `gv_step` with `command = 0` and `(rc, bytes)`.
  Commands `< 100` reset the workspace state; commands `>= 100` query the
  published root stored at `t[14]`.
- **Target cache and borrowed-slice lexing (`checks.lsrk`, `discover.lsrk`):**
  Two earlier memory regressions showed up under the full repository sweep.
  First, `checks.lsrk` was resetting its target cache checkpoint on nested
  `--manifest-path` resolutions instead of keeping the cache across calls.
  Second, `discover.lsrk` copied entire Rust source files into the caller byte
  loan `b` before lexing them. Switching `gv_module` and `gv_lex` to scan
  directly over the borrowed host slice `s: Slice[u8]` and copying only short
  matched identifiers/paths into `b` eliminated the blowup while preserving
  cache hits across nested workspaces (verified by a dedicated 4-op trace
  vector and full repository parity).
- **Lexer edge cases (`discover.lsrk`, `unicode.lsrk`):** Fixed multi-byte
  Unicode punctuation to advance by UTF-8 scalar width and emit `Token::Other`
  (matching Rust's `#[test] § fn blocked()` rejection), and fixed `r#ident`
  to return immediately without falling through to `b"..."` string parsing.
- **Wasm stack safety (`cli.lsrk`):** A 64 KiB local `FixedArray` in
  `gv_owner_line` overflowed the default Wasm stack and silently corrupted
  linear memory on earlier builds; borrowing the caller's `dst` buffer before
  publication eliminated large stack locals completely, and all 154 vectors
  now execute cleanly on Wasm32 with the default stack.

## Timing baseline

`./check.sh bench` runs 1,000 iterations of citation scanning over the
repeated 48-string corpus in alternating Rust/K order (`oracle/bench.json`).
On `2f0700f0` / `rustc 1.100.1`, K ranged from 19.6–40.2 ms vs Rust's
45.8–55.1 ms, both at 1,536 KiB peak RSS. Rust materializes owned `String`
fields into `Vec<Cite>` while K writes `u32` byte-offset triples into a
caller buffer, so this microbenchmark is a recorded baseline rather than an
end-to-end tool comparison.

## Weak evidence and open items

- Rung 3 cannot be claimed until the coordinator supplies an Exact3 pin whose
  stock `exact-governs` and `exact-cli` suites pass without fixture/test edits.
- Host I/O errors that require OS-level permission failures (e.g., unreadable
  `llp/` directory in `cli.lsrk:441`) are covered in the Rust host/adapter
  integration tests rather than the in-memory Wasm host mock.
- Nominal record imports across K files (`DgState`, `DgWriter`) are still
  unavailable, so `all.lsrk` joins the 16 `.lsrk` files in fixed order.
