# Port notes (`cli/governs`)

Exact3 `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`, compiler
`335a4d4504eec71fe52b2eec6c4cfcbad0c7b039` (Update 6), `rustc 1.100.1`. The
session began on Update 4 (`9d7587d8`). A full run on Update 5 (`91ed8193`)
gave the same results but straddled the compiler switch, so it was discarded
and the whole check was run again on `335a4d45`.
The run behind every number here is `evidence.json`; `check.sh` rewrites it.

## Results

- R13: all 15 vendored files equal a published copy byte for byte.
- Lean (`--lean`): the citation slice certifies with 109 approved / 62
  residual sites; the joined crate with 4,049 approved / 2,223 residual.
- 510 vectors, equal to what the pinned Rust records today. The citation
  test (1/1) and the joined replay (39/39 test cases, 1,497 host steps) pass
  on native `-O3`, native ASan/UBSan and Pilot (46.8 s). All 510 pass on
  wasm32 (587,189 bytes).
- All 1,112,064 Unicode scalars agree with `char::is_alphabetic` and
  `char::is_alphanumeric`.
- 44/44 seeded mutations refused (6 in `cite.lsrk`, 38 in
  `oracle/mutations.tsv`).
- kmutate on all 11 files, 40 faults each (440). The first run refused 321,
  8 never ended, 111 survived. 77 of those are now refused by new vectors.
  The other 34 and the 8 timeouts each have a line in
  `mutation-survivors.tsv`: 30 the same program, 5 caught by an unmodified
  test or the scalar check, and one unreached guard (`lib.lsrk:130`), which
  is not called equivalent.
- R11: 1,000,000 generated inputs per entry point, 11 entry points
  (citations, `is_number`, patterns, `relative`, records, check commands,
  copies, owners, the lexer, ignore lists, targets), K against the
  unmodified crate, results and refusals alike: no difference.
- R9: the two suites reach 24 K entries; skipping any one of them fails a
  test.
- Rung 3: stock and adapter both give `exact-governs` 39 passed / 3 failed
  and `exact-cli` 163 passed / 1 failed, with identical failure output. The
  whole-repository sweep (16,067 paths, 749 documents, 832 properties,
  32 problems, 1 copy record, 18 commands) is identical: sha256
  `ba13e417d75a367f91bf0231bc37e24d7d31aa450e25b1f9b6dfb4ea68d27440`.
  The four failures are stock, so every row stays at rung 2
  (`BLOCKERS.md`).

## What the real oracles found

The earlier sessions compared K with Rust on hand-written copies of private
Rust items and on a TOML subset of their own. Replacing both with the
unmodified crate (R1, R11) and the shared base TOML reader found these
differences. Each was fixed in K, and each now has a vector:

- `copied/*.toml` type errors: serde's text for the value (`string "x"`,
  ``floating point `1.0` ``, `sequence`, `map`, ``boolean `true` ``) and its
  order. The derive visits keys in sorted order and reports missing fields
  after the visit, in declaration order.
- Integers outside i64: `toml` keeps them raw and converts only when a field
  asks. K defers the conversion failure (base TOML kind 15) and reports it
  where Rust does: an ignored key accepts any class but is fully visited, a
  `bool` field reports ``invalid type: integer `N`, expected a boolean``,
  and a u64 outside i64 is printed as its value, not its source text.
- TOML syntax errors: the message is toml's own diagnostic
  (`base_toml_diagnostic`), not one of two fixed strings.
- `Cargo.toml` with a non-string `package.name`, bin `name` or lib `path`,
  and a manifest that is not UTF-8: the refusal text Rust gives.
- `#[a = "x\` at the end of a file: Rust's `skip_string` steps past the end
  and the attribute keeps the backslash.
- The fuzzer's one remaining owners difference, at `1.797691348623159e308`,
  was not K. The adapter read K's JSON with serde_json, which is built
  without `float_roundtrip` and can be one unit in the last place off.
  `oracle/adapter/kjson.rs` now reads numbers with Rust's `str::parse`.

kmutate found 77 more gaps across ten files, none a wrong result on any
earlier input. Each now has a vector:

- Unicode white space at a token start.
- `from_utf8_lossy` of truncated sequences.
- The targets cache across a file change, which needed a trace op to carry
  its own files.
- Roots inside a work tree below its top, with `git` answered from the
  outputs real `git` gave.
- `cli::render` budgets and quoting.
- Stable ordering with equal keys.

Writing them also found three bugs in my own scaffolding:

- `str.splitlines` breaks JSON lines at U+2028.
- A fixture compared a path after `strip_prefix` had normalised it.
- The wasm runner cannot grow K's loans, so a 60-document render is refused
  there with `~0`. The vector uses 12 documents.

## Dependencies

All vendored K is a byte copy of a published file, and `check.sh` fails
otherwise (R13; `evidence.json` `vendored`):

- `vendor/diag/` (6 files, 713 lines): `examples/exact3/diag/` unchanged.
  The earlier fork carried its own table and fix helpers.
- `vendor/base/` `fields`, `text`, `number`, `radix` (854 lines): base
  snapshot 006.
- `vendor/base/toml/` (5 files, 1,994 lines): the live
  `examples/exact3/base/toml/`. Snapshot 006's TOML reader has no
  diagnostic renderer, and toml's refusal text is public output here.
- `unicode.lsrk` (39 lines) calls `base_alphabetic` and
  `base_alphanumeric`. It no longer carries its own ranges (R7); all
  1,112,064 scalars are compared with the pinned rustc in every check.

`exact-op` is an interface crate (`Request`, `Outcome`). K writes the
result, text and findings; the adapter copies them into `Outcome`.

## Line counts

| Part | Files | Lines |
|---|---:|---:|
| Ported K | 11 | 3,193 |
| Vendored K (byte copies) | 15 | 3,561 |
| Adapter (`oracle/adapter/`) | 13 | 959 |
| Oracle, fuzzer, drivers (`oracle/`, without vectors, bench and mutation table) | 14 | 3,132 |

## What the host owns

See README, "What K owns and what the host owns". In short: file and `git`
calls, growing the loans when K asks, and copying K's JSON reply into the
public Rust types. Since this session that copy is hand-written
(`oracle/adapter/kv.rs` and impls `build.py` writes from the stock
declarations), with no serde derive (R10). The public types keep exactly the
stock derives, so `Copy` still derives `Deserialize` and the answer types
`Serialize`, as in the stock crate. No adapter path calls them on the crate's
input: K reads every `.toml`, `.md` and `.rs` file.

R12. Rust has no size limit on what it reads. K's offsets are `u32`, so a
run whose working storage passes 4 GiB is refused where Rust answers; the
adapter stops doubling the loans at 2 GiB and panics with
`storage refused at 2 GiB`. The largest input in the checks is the whole
repository (16,067 paths), which the adapter's doubling handles. The wasm
runner's loans are fixed, so it cannot show growth; that path is exercised
only through the adapter. Module nesting stops at 32, as in Rust
(`MAX_DEPTH`).

## R9: skipping K

`oracle/r9.py` builds the adapter so that any one K entry can return early
without calling K, logs the entries the two unmodified suites reach, and
reruns them with each one skipped. A skipped entry must fail a test. Stock
tests that fail on this pin are left out of both runs (named in
`r9.py`), since they cannot tell a skip from a failure. All 24 reached entries
are refused: ops 1, 2, 3, 5, 7, 9, 10, 12, 13, 14, 15, 17, 18, 19, 20, 21,
100, 102, 103 and 105, the citation scan, and the three pattern predicates.

## Timing baseline

`./check.sh bench` runs 1,000 citation scans over the repeated 48-string
corpus, alternating Rust and K, six pairs (`oracle/bench.json`). On 335a4d45 K took 45.5 to 94.7 ms and
Rust 48.9 to 88.6 ms, both at 1,536 KiB peak RSS. K/Rust per pair ranged
from 0.60 to 1.94, median 0.98, with the machine's load average near 128.
That is inconclusive, not parity. (A run on the same compiler half an hour
earlier, under a load near 196, had K faster in 6 of 6 pairs, median 0.67.
The spread shows how much the shared machine moves these numbers.) Rust builds owned `String` fields into a `Vec<Cite>` while K writes `u32`
offset triples into a caller buffer, so this is a recorded baseline, not an
end-to-end comparison; Rust stays in place.

## Weak evidence and open items

- Rung 3 needs an Exact3 pin whose stock `exact-governs` and `exact-cli`
  suites pass. Four stock tests fail on `fa6a2bcc` with or without K
  (`BLOCKERS.md`). Stock and adapter failure output is identical.
- The fuzzer's owners and copies entries compare complete JSON (messages
  included) with the real `read_copies` and `owner` on disk. The lexer and
  `Ignore::skips` are private, so their oracle is the pinned file compiled
  with one appended accessor, checked to start with the pinned bytes.
- The build joins the files in the fixed order of `oracle/join.py`, because
  records (`DgState`) could not cross K files. Update 6 (`335a4d45`) allows
  public records of numbers and bools across files. `DgState` could now be
  imported from the vendored diag and each file built as a module. That
  restructures every file and the vendored diag is a byte copy, so it is
  left as follow-up work. The join is correct as it stands.
- The repository's CLAUDE.md asks for an external panel review of each port
  (Astra, Fable, Neon). This lane's BRIEF forbids other agents and
  reviewers, so no panel was run and no review is claimed.
