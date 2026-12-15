# Response to the android-tool audit

The audit (`AUDIT.md` in the lane root, verdict VERIFIED WITH GAPS) found
three gaps, F1 to F3, and two weaknesses in the check. Each one is listed
below with what changed and the check that now covers it. Counts come from
the run recorded in `evidence.json` on compiler `$K_PIN` (update 6,
`335a4d45`).

## F1: K traps where Rust returns an error on 4 GiB inputs (verify.rs)

**Finding.** `verify::measure` on 4,294,967,297 zero bytes: Rust returns
`Err("APK ZIP directory is malformed; rebuild the APK")`. The adapter
converted the length to `u32`, got `OverflowTrap` and panicked.

**Change.** Every offset in a ZIP32 directory is a `u32`, so the bytes K must
read fit in two loans even when the APK does not: the payload below the
central directory (`bytes[..start]`, `start < 2^32`) and the directory itself
(`bytes[start..end]`, `size < 2^32`). K takes them in two new entries:

- `at_footer(rec, end: u64, ...)` reads the end-of-central-directory record
  with the directory end as a `u64`. `at_directory` now calls it.
- `at_measure_parts(data, table, count, ...)` measures from the two loans.
  `at_measure` calls it, so APKs under 4 GiB go through the same code.

When the APK is 4 GiB or larger, the adapter (`oracle/adapter/verify.rs`)
lends the last 22 bytes to `at_footer` and the two ranges to
`at_measure_parts`. It chooses no outcome itself. `directory_in_range`,
`signature`, `entry` and `half` no longer unwrap a length conversion.

**Check.** `oracle/parts.rs` `main` (64-bit hosts) compares Rust and the
adapter on:

- 4 GiB + 1, 4 GiB and 4 GiB − 1 zero bytes: all three refuse with Rust's
  text.
- A valid signed APK whose central directory runs past 4 GiB: Rust answers
  `Ok(sizes)` and K gives the same sizes.

The allocation is zeroed and sparse, so only the touched pages become
resident. `test_wide_zip_footer` in `oracle/verify.lsrk` replays `at_footer`
with an end above 2^32 in the K suite on all four arms.

**Not fixed: a named remainder.** `attribute`, `launchable` (and so
`badging`), `native_extraction`, `no_driver` and `exports` each read one text
slice, and a K slice length is a `u32`. Text of 4 GiB or more (an `aapt2` or
`nm` dump) still panics in the adapter where Rust answers. Splitting the text
at newlines would not cover a single line of 4 GiB, which is what the
auditor's input was. For this reason `coverage.csv` now marks `src/verify.rs`
**partial** and names this remainder.

## F2: the check did not guard u32 overflow in ZIP entry bounds (verify.lsrk `at_entry`)

**Finding.** Mutant M11 (`size>local.len-start` → `start+size>local.len`)
survived. Single-byte flips cannot set both size fields of a stored entry.

**Change.** `oracle/zip.rs` `zip_extent_cases` writes the same stored size
into the local and central headers, both compressed and uncompressed. The
sizes are 0, exact fit, exact + 1, `u32::MAX − start`, `u32::MAX − start + 1`,
`u32::MAX − 39` and `u32::MAX`. For each size it compares Rust `entry` with
the adapter and emits an `apk` vector of `at_entry` into `oracle/parts.vec`,
which the K suite replays on native O3, ASan/UBSan, Pilot and wasm32. It also
runs `measure_case` on the same archive.

**Check.** M11 is now one of the deliberate seeds in `oracle/check.py`, and
the full check fails if the replay accepts it. Under M11, the
`u32::MAX − start + 1` vector traps on overflow where Rust refuses.

## F3: the check could not tell whether the adapter calls K

**Finding.** The adapter's `launchable` was rewritten in Rust and never
called `at_launch`. The 71 early-return controls still passed, because the
oracle calls `ffi::at_launch` directly elsewhere.

**Change, harness level** (`oracle/bypass.py`, `oracle/adapter-calls.tsv`):

- Each generated binding has `#[track_caller]`. The skip switch fires only
  when the caller's line falls inside the adapter's own function, between the
  `// BEGIN ADAPTER` and `// END ADAPTER` markers.
- `oracle/adapter-calls.tsv` is the committed list of (adapter function,
  K entry) edges.
- For each edge, the control binary is run with that edge alone switched off,
  and the run must fail an assertion. A missing edge also fails the check: if
  an adapter function stops calling its entry, the switch never fires.
- `compare` mode runs these edge controls too.
- The functions the oracle called only through `ffi::` (`jdk`, `std`,
  `scheme`, `badging`, `wgsl`) now go through adapter functions
  (`oracle/adapter/policy.rs`), which the staged crate and the oracle both
  call.

**Change, rung-3 level** (`oracle/overlay.py`, `oracle/check.py` `wiring`):
the K bindings installed in the staged Rust crate record each K entry the
first time it is called (`AT_TRACE`). They return a default value without
calling K when `AT_SKIP` names that entry. The check then requires two
things:

1. Every K entry that the installed adapter code names is called by the
   unmodified Rust test suite, or is listed with a reason in
   `oracle/rung3-unreached.tsv`. The list must match exactly.
2. For each entry the tests reach, the unmodified Rust suite fails when that
   entry alone is skipped.

A skip counts only when it is recorded as having happened (`AT_SKIPPED`,
a file that CLI children inherit) and the suite then fails a test that passes
without the skip, or loses a test binary. An entry whose skip returns the
type's default is retried with all-ones returns (`AT_POISON`; `true` for
`bool`), because 0 or `false` can be the correct answer.

The first run on update 6 showed that the earlier form of this check was
wrong. It looked for the `skipped NAME` line in cargo's output. That line
is lost when K runs inside a CLI child whose stderr the test captures
(`at_preflight`). It is also lost when an earlier passing test caches the
skipped value and a later test fails on it (`at_part_name`). Both entries
are refused once the skip is recorded in a file. Four entries
(`at_export_names`, `at_product`, `at_product_text`, `at_read_half`) still
let every test pass when they return the default (product 0 is Hello, for
example). They are refused only with all-ones returns, and `evidence.json`
lists them under `refused_only_when_poisoned`.

**Check.** The full `check.sh`, and `check.sh wiring` on its own. In the
recorded run, 69 K entries are named and 58 are reached. All 58 are refused
when skipped, four of them only with all-ones returns. The unmodified suite
reaches every named K entry except eleven, listed in
`oracle/rung3-unreached.tsv` with what does reach each one:

- Activity compilation (`at_java_file`, `at_class_name`, `at_class_step`,
  `at_class_text`, `at_strings_xml`): ignored tests that need javac, d8 and
  aapt2.
- APK inspection (`at_verify_text`, `at_scheme`): ignored tests that need
  zipalign and apksigner.
- `at_asset`: the game APK build.
- `at_footer` and `at_measure_parts`: APKs of 4 GiB or more.
- `at_bound`: native view staging with a byte bound.

`check.sh sdk` (Android 36, build-tools 37.0.0, JDK 17) runs the ignored
tests that need only the SDK and a JDK: two `seeded_aapt2_` tests and
`hourly_links_module_manifest_fragments_into_the_apk`. It runs them on both
the reference and the staged crate, and all three pass on both. They reach six of the
eleven (`at_class_name`, `at_class_step`, `at_class_text`, `at_strings_xml`,
`at_verify_text`, `at_scheme`), and each of the six fails them when skipped
(`oracle/sdk.json`). The other five are reached by no Rust test that can run
here. `at_asset`, `at_footer` and `at_measure_parts` have harness edges in
`oracle/adapter-calls.tsv`. `at_java_file` and `at_bound` have no edge and
are compared with Rust only by direct calls (`oracle/activity.rs`,
`oracle/host.rs`). An earlier `check.sh sdk` failed the hourly test only
because it moved `HOME` without keeping `RUSTUP_HOME` and `CARGO_HOME`. It
now keeps both. A Rust
`launchable` as in the auditor's fault leaves `at_launch` uncalled. Edge
`launchable/at_launch` is then never switched and fails the harness control,
and `at_launch` drops out of the rung-3 trace.

## Weakness (a): `mutant` mode counted a compile error as a refusal

`oracle/check.py` `test()` now raises with the exit status when
`laser test` produces no report, instead of exiting 1 silently. A mutant that
does not compile still exits nonzero, as kmutate requires, but the reason is
printed.

## Mutation sweep (STEER item 2)

`kmutate` ran once per implementation file with no sample limit
(`--max 100000 --jobs 3 --timeout 120`), on a frozen copy of this directory
(`kmutate` copies the root for every fault, so a live tree under edit makes
the unchanged copy fail). The run command is
`python3 -B oracle/sample.py GROUP`. It joins the K in the copy with the
committed vectors and K tests that reach the file, builds Lean-checked wasm32
and runs every selected test with Node. A mutant that does not compile counts
as refused, as `kmutate` defines it.

The first pass showed that the focused driver (`oracle/focus.py`) picked only
tests that name a function of the target file. DEX decoding is reached
through the game vectors, so `dex.lsrk` had 149 survivors of 679. Selection is
now transitive: a test is chosen when any chain of calls from it reaches the
file.

Survivors were then sorted into three kinds:

- **Missing vectors**, now added. Each table record holds Rust's full
  answer, including the numbers and names its error text shows, not only a
  status:
  - DEX (`oracle/dex.rs` `dex_tables`, `oracle/dex_table.lsrk`): every
    fixture byte flipped twelve ways, a descriptor grammar (ULEB lengths,
    MUTF-8 and surrogate edges, refused characters), 041 containers, header
    lengths around 112, empty tables, and multi-class files (duplicates, bad
    indices, hash probes that wrap with exactly 2n+1 slots).
  - Game archives (`oracle/game_cases.rs` `tables`,
    `oracle/game_table.lsrk`). Crafted archives cover every status, with the
    entry name, the DEX sub-status and arguments, the ELF status or the
    missing part. The central directory and footer are flipped twelve ways.
    Shader bundles are tested at every prefix, with every byte flipped and
    with each length field set around its limit.
  - Hybrid checks (`oracle/texts.rs` `hybrid_tables`,
    `oracle/hybrid_table.lsrk`): package, DEX entry and media names with
    snippets inserted at every offset. Vector-record files are sized as the
    adapter sizes them, with colliding sites, aliases, duplicates, counts
    past the data and every truncation; Rust's site and alias are compared.
    More argument lists, with the unknown flag's position.
  - Signer listings, export-list sort tables, needle first bytes, world keys
    at the six-byte key buffer, nested worlds values, ledger values whose
    words cross 2^31, renamed ledger tables, resource names and JDK release
    lines.
  - K API refusals that the adapter never triggers, because it always lends
    large enough buffers (`oracle/abi_edges.lsrk`, `test_dex_abi_edges`,
    `test_game_abi_edges`, `test_hybrid_abi_edges`, `test_world_abi_edges`,
    and the activity, Gradle and fixture edge tests).
- **Equivalent programs**, listed in `mutation-survivors.tsv`, each with the
  reason. Typical cases: a capacity larger than any write, a refusal that an
  earlier guard makes unreachable, a loop bound whose extra pass is a no-op,
  and hash constants (any hash gives the same answers).
- **Refused outside the replay**: one row, the 3 GiB sparse signature case
  in `oracle/parts.rs`, which runs natively on 64-bit hosts.

Per-file reports are in `oracle/mutations/sweep/`.

The table gives the last sweep of each file. Survivors at that sweep are
either refused by vectors added afterwards (each was checked by applying the
mutant by hand and running the same group) or listed in
`mutation-survivors.tsv`. The K implementation files did not change after
the first sweep, so later sweeps differ only in their vectors and tests.
`km3` began on update 5 (`91ed8193`); the compiler binary was replaced by
update 6 (`335a4d45`) at 11:44 while it ran, after `verify.lsrk` had
finished. `km6` to `km8` ran on update 6.

| File | Sweep | Seeded | Refused | Survived | Afterwards |
|---|---|---:|---:|---:|---|
| verify.lsrk | km3 | 738 | 718 | 20 | all listed (one refused only outside the replay) |
| manifest.lsrk | km7 | 259 | 242 | 17 | all listed |
| symbols.lsrk | km8 | 585 | 560 | 25 | all listed |
| activity.lsrk | km7 | 295 | 293 | 2 | all listed |
| native_views/gradle.lsrk | km7 | 303 | 301 | 2 | all listed |
| delivery_fixture.lsrk | km7 | 156 | 139 | 17 | all listed |
| tool.lsrk | km3 | 145 | 140 | 5 | all listed |
| main.lsrk | km3 | 64 | 64 | 0 | |
| build.lsrk | km3 | 70 | 70 | 0 | |
| delivery.lsrk | km3 | 32 | 32 | 0 | |
| dex.lsrk | km6 | 679 | 664 | 15 | all listed |
| game.lsrk | km8 | 401 | 379 | 22 | all listed |
| hybrid_verify.lsrk | km8 | 476 | 460 | 16 | all listed |
| world_table.lsrk | km8 | 267 | 254 | 13 | all listed |
| ledger.lsrk | km8 | 181 | 176 | 5 | four listed as equivalent; `n!=676 → false` listed as not proven |
| native_views.lsrk | km7 | 73 | 65 | 8 | all listed (two unreachable allocation failures) |
| native_views/libraries.lsrk | km6 | 13 | 13 | 0 | |
| native_views/protocol.lsrk | km7 | 37 | 34 | 3 | all listed |
| native_views/resources.lsrk | km7 | 85 | 79 | 6 | all listed |
| sdk.lsrk | km7 | 107 | 104 | 3 | all listed |

Totals: 4,966 seeded, 4,787 refused, 179 survived.

One survivor is not shown to be equivalent. In `ledger.lsrk`, `if n!=676`
→ `if false` survives. Every reader failure returns before siblings are
linked, and none of the tested documents with unlinked events lets all 49
lookups succeed: seven late-failure documents, event overflow and syntax
errors. The row states that this is not a proof.

## Other STEER items

- **Merge.** `origin/port/exact3` is merged, including update 6
  (`335a4d45`). The full check, the SDK check and the evidence were made
  again on it. The sweep results keep the pin they ran under (see the table
  above), as update 6 directs.
- **Vendored base.** The vendored `base` files are byte-identical to
  `base/snapshot/006`. `$KPORT/STALE-BASE.tsv` lists no file for this
  directory. All 460 other vendored files equal their sources.
- **Library choice.** The check links its Rust oracle against the Cargo
  artifacts and probe-compiles to choose the one consistent set of
  `serde`/`toml`/`serde_json` libraries. Cargo builds `serde` twice and
  reports both copies in completion order, which made the earlier choice
  depend on build order (R1).
- **Portability.** No script names a lane or an absolute path. `check.sh`
  takes `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR` and
  `RUST_TREE` from the environment. `check.sh build` and `check.sh local` run
  with no Rust tree.
