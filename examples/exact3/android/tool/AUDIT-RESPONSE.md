# Response to the android-tool audits

Two audits reviewed this port. The second (`AUDIT.md` in the lane root,
round after `93f2986f`, verdict VERIFIED WITH GAPS) found five gaps, G1 to
G5. They are answered first, followed by the coordinator's list of what 31
reviews found most often, and then the first audit (F1 to F3). Counts come
from the run recorded in `evidence.json` on compiler `$K_PIN` (update 7,
`3214567e`).

# Second audit

## G1: check.sh stopped at the integration revision (vendored TOML reader at 006)

**Finding.** `base/snapshot/007` was published after the lane's last commit.
The vendored `toml/reader.lsrk` still equalled 006, and `check.py` asserts that
every vendored base file equals the newest snapshot, so `check.sh` stopped
after 0.57 s.

**Change.** `vendor/base/toml/reader.lsrk` is now 007, byte for byte. The
other eight vendored base files already equalled 007. 007 emits 16 words per
TOML node instead of 13. Words 8 and 9 still hold an integer's low and high
halves, so `ledger.lsrk` needed only its stride and its event count:
`FixedArray[u32,832]` and `n!=832` (52 nodes × 16). The seeded fault on that
count is now `if n!=832` → `if n==832`. The check compares each vendored
file with the newest snapshot by content and prints the snapshot each one
matched (R13; review item 2). `$KPORT/STALE-BASE.tsv` lists nothing for this
directory.

**Check.** `check.sh` prints `vendor/base/... 007` for all nine files, and the
1,000,000-input `ledger` family and the private ledger vectors pass on the
007 reader (`evidence.json`, final full check). `check.sh` contains no lane path. It reads `LASER`,
`LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR` and `RUST_TREE` from
the environment and finds the snapshot at `../../base/snapshot` relative to
the crate.

## G2: signature and entry refused indices of 2^32 or more

**Finding.** `signature(buf, 2^32)`, `signature(buf, 2^32+1)` and `entry` at
the same payload ends: Rust `Some`, the adapter `None`. The adapter converted
the index to `u32` and gave up.

**Vector first.** The cases came first, in `oracle/parts.rs`
`wide_indices()` (64-bit hosts):

- `signature` at directory offsets 2^32−1, 2^32, 2^32+1 and 2^32+40, each
  with block lengths and heads that make it accept or refuse;
- `entry` with local headers whose position, size and payload end straddle
  2^32.

Each result is compared with Rust's as `(name, method, uncompressed size,
data pointer, data length, next)`. With the adapter as it was at `45e3b4643`,
`check.sh vectors` fails at the first new case:
`assertion left == right failed: 4294967296 24 24 / left: None / right: Some(32)`.

**Change.** K now answers past 4 GiB from bounded loans, as `measure` already
did. The adapter does no checks of its own:

- `at_signature_footer(footer, directory: u64)` reads the 24-byte block
  footer, checks the length (`24 ≤ n ≤ directory − 8`) and the magic, and
  returns the block start offset as a `u64`.
- `at_signature_head(head, len: u64)` checks that the 8-byte head repeats the
  length.
- `at_entry_offset(central)` returns a central record's local-header offset,
  or 2^32 when the record is short.
- `at_entry_local(local, available: u64, central, row)` reads the local
  header from a window of at most `u32::MAX` bytes. It bounds the data
  against `available` in `u64`: `as_u64(start) > available or as_u64(size) >
  available − as_u64(start)`.

`at_signature` and `at_entry` call these, so inputs under 4 GiB go through
the same code. The four entries are in `oracle/adapter-calls.tsv`, so the
per-edge skip controls cover them. They are also in
`oracle/rung3-unreached.tsv`, because no Rust test builds an APK of 4 GiB.

**Check.** `wide_indices()` passes with the new adapter. The K tests
`test_wide_signature` and `test_wide_entry` (`oracle/verify.lsrk`) give the
four entries literal footers, heads and headers at the boundaries: offset
`0xfffffff0`, size `0xffffffff`, and available byte counts of `0x100000030`,
`0x10000001d` and `0x10000001e`. They run on all three arms and on wasm32.

## G3: the verify.rs remainder note was incomplete

**Finding.** `attribute` panicked at 2^32−1 bytes, not 2^32, because the
adapter allocated `tree.len()+1` spans. `signed_scheme` and `elf` were
missing from the list.

**Change.**

- `attribute`'s span buffer starts at 16 entries and doubles when K reports a
  full buffer (−2), up to `u32::MAX` entries. A tree of 2^32−1 bytes now gets
  Rust's answer.
- The same cap applies to every adapter buffer that grows by doubling
  (`activity`, `gradle`, `module`, `fixture`). None of them can reach 2^32,
  where the binding traps, and none stops below the binding's own limit
  (review item 3).
- The `verify.rs` row now names the full remainder. `attribute`,
  `launchable`, `badging`, `native_extraction`, `no_driver`, `exports` and
  `signed_scheme` panic on text of 2^32 bytes or more. `elf` panics on a
  byte slice of 2^32 or more, which no crate caller passes (its inputs are
  ZIP32 entry data).

**Vector first.** `wide_cases()` runs `attribute` on `u32::MAX` NUL bytes
followed by a manifest tail, and compares it with Rust. With only
`attribute`'s buffer reverted to `tree.len()+1`, `check.sh vectors` fails:
`called Result::unwrap() on an Err value: OverflowTrap`. It passes with the
change. The case is left out of the control binaries, which rebuild the
oracle once per edge.

## G4: the exit status carried no verdict

**Finding.** `check.sh` exited 1 whenever the stock Cargo suite failed, and
at the Exact3 pin it always fails (`probe_schedule`).

**Change.** The full check exits 0 only when every K stage passed and the
mixed Cargo suite matches the stock suite. Matching means the same failing
tests by name, the same test binaries and the same pass, fail and ignore
counts. Otherwise it exits 1. `evidence.json` records `verdict` and
`mixed_matches_reference` (review item 7). The `laser test` stage follows
update 7's report v2. It requires exit 0, `ok`, no `entry_errors`, and
exactly one entry with status `complete`. It runs with
`--native-timeout-ms 3600000`, because the default five-minute native
timeout would stop the full replay on a loaded machine. `evidence.json` is
written by the check itself, and its rung-3 `unreached` reasons are read from
`oracle/rung3-unreached.tsv`. The text drift the auditor saw came from an
`evidence.json` generated before the TSV's last edit. The final full check regenerated it, and its 15 `unreached` reasons are the TSV's.

**Check.** The final full check on `3214567e` exited 0 with
`verdict: pass`. Both the stock and the mixed Cargo suites report 94 passed,
1 failed and 10 ignored over 6 test binaries. The one failure in both is
`probe_schedule::ignored_probes_are_scheduled`. An earlier full run on this
round's code exited 1 in the seed stage when a seed's text went stale (see
BLOCKERS.md, "Friction on update 7"). The exit status is now the result.

## G5: the 4 GiB boundaries of at_footer were not guarded

**Finding.** Mutants M7 (refuse `start == 0xffffffff`), M8 (APK size
narrowed to `u32`) and M10 (refuse `end == 2^32`) passed the replay and the
live comparison.

**Change.**

- `test_wide_zip_footer` now has three more records:
  - `last`: start `0xffffffff`, end `2^32+31`;
  - `at32`: footer exactly at 2^32;
  - `both`: offset = size = `u32::MAX`, end `2^33−2`.
  
  Each comes with its end ±1, which must be refused.
- `oracle/parts.rs` `wide_boundaries()` builds the signed fixture with its
  central directory at `u32::MAX`, `u32::MAX−1`, `u32::MAX−300`, `2^32 −
  directory size`, and one byte either side of each. It compares `measure`
  and `directory_in_range` with Rust, and also a directory-size field off by
  ±1.
- An 8 GiB buffer with offset = size = `u32::MAX` must give
  `Some((2^33−2, u32::MAX, 3))`, and the same buffer one byte shorter at the
  front must be refused, as Rust does.

**Check.** Each auditor mutant was applied to a copy of the crate:

| Mutant | Refused by |
|---|---|
| M7 | `oracle/sample.py verify`: `test_wide_zip_footer` fails |
| M10 | `oracle/sample.py verify`: `test_wide_zip_footer` fails |
| M6 | `oracle/sample.py verify`: `test_wide_zip_footer` fails |
| M8 (whole sum truncated) | `check.sh compare`: `wide_boundaries` fails with `left apk 345, right 4294967641` |
| M8 (auditor's form, `as_u64(as_u32(data.len+table.len))+22`) | `check.sh compare`: `wide_boundaries` fails with `left apk 345, right 4294967641` |

M8 cannot be caught by a K test: it needs `data.len + table.len` to exceed
2^32, so K must be lent more than 4 GiB. It is caught by the live comparison
on 64-bit hosts. M9 is the equivalent program the auditor identified.

# What 31 reviews found most often

1. **R9 per adapter entry.** `oracle/bypass.py` now generates one control for
   each adapted function from the adapter's own text. In each control, the
   function calls K as before and then returns what the unmodified Rust
   original returns (`AT_RUST=name`). Rust's answer is then right on every
   input, so the control cannot be told apart by answers. It can be told
   apart by what the per-edge controls already require: an adapter that
   returns Rust's answer no longer depends on K, so skipping its K call
   changes nothing. Each generated control must leave at least one of its
   edges undetected, and every per-edge skip of the unmodified adapter must
   be detected. Thirty adapted functions are listed. Twenty-five have a Rust
   original reachable from the oracle, and all 25 are generated and refused
   (`evidence.json` `rung2.adapter_bypass.rust_answer`: functions 30,
   generated 25, refused 25). The other five (`jdk_release`, `product_badge`,
   `shader_marker`, `signed_scheme`, `std_name`) are bodies inlined in a
   larger Rust function with no callable original. They are covered by their
   per-edge skip controls (39 edges, all detected).
2. **R13 vendored files by content.** Done in G1. The check prints the
   snapshot each file equals.
3. **R12 buffer growth.** Done in G3. Every doubling adapter buffer is capped
   at `u32::MAX`, and the adapter asserts that it never asks for more.
4. **Overflow follows `overflow-checks`.** The workspace's release profile
   wraps on overflow and its dev and test profiles panic. The oracle builds
   the verbatim bodies at `-O` (wrapping) and links the crate from Cargo's
   dev profile (checked). The new `check.sh overflow` builds the oracle twice
   more: once with `-C overflow-checks=on`, and once with the bodies and the
   whole crate (`CARGO_PROFILE_DEV_OVERFLOW_CHECKS=false`) wrapping. It
   requires the committed answers from both. Both give all 1,677 committed
   answers and the same 35 million-input family counts
   (`oracle/overflow.json`), so no answer compared with K depends on the
   setting. K's arithmetic traps on overflow, so an input that made the Rust bodies
   wrap would show as a difference. The first run found one overflow, in the
   harness rather than the reference: `oracle/zip.rs` computed `n + 8` with
   `n = u64::MAX` while building a signature-block case. It is now
   `wrapping_add`, which keeps the committed vector.
5. **f32 zero sign.** Not applicable. The port's K and the ported Rust
   contain no `f32` (`source audit: float32_types 0`). The only floating point
   is `f64` in vendored `base/number.lsrk` and `base/pull.lsrk`. It is not
   used for `min` or `max`.
6. **A cached sweep names its inputs.** `oracle/sweephash.py FILE GROUP`
   hashes the focused program that `oracle/sample.py` builds, the K file, the
   `sample.py` text and every vendored file, by path and content. The
   compiler pin is recorded beside it. The sweeps from before this round were
   all invalidated by the 007 reader, the new K tests or `verify.lsrk`, and
   ran on `335a4d45`. They are replaced by a full sweep on `3214567e`.
   `oracle/mutations/sweep/MANIFEST.tsv` gives each file's group, compiler
   pin and digest, computed in the frozen copy the sweep ran on.
7. **The check must be able to pass.** Done in G4: failure sets are compared
   by test name with the stock control.

# Update 7

`3214567e` was merged with `origin/port/exact3` (fast-forward to
`03cc742837`). Every result below was regenerated on it:

| Check | Result on `3214567e` |
|---|---|
| `laser test` replay, native-o3 / asan-ubsan / pilot | 1,812 passed, 0 failed, fuel exhausted 0, one `complete` entry (report v2) |
| wasm32 under Node | 1,812 |
| Lean (native and wasm32) | 2,258 of 3,697 approved, 1,439 residual (`335a4d45`: 2,138 of 3,503) |
| source audit | 421 declarations, 0 duplicates, 9 non-literal needles, largest local array 3,664 B, 0 `Slice[i64]`, 0 `f32` |
| vendored base | 9 files equal snapshot 007 byte for byte |
| world vectors / private vectors | 76 / 1,677 equal to the committed files |
| generated families | 36 (35 × 1,000,000 and `vectors` 1,000,008) |
| controls | world early return; 77 early-return controls; 39 adapter edges; 25 of 25 Rust-answer controls refused |
| seeded faults | 33 of 33 refused |
| rung-3 wiring | 73 entries named, 58 called, 58 refused when skipped (4 only with all-ones returns), 15 unreached and listed |
| `check.sh overflow` | same 1,677 answers and 35 counts with overflow checks on and with a wrapping crate |
| `check.sh sdk` | 3 of 3 on both crates; 6 default-unreached entries reached and refused when skipped |
| lane `repro/run.py` | 13 of 13 probes, one `complete` entry |
| `npm run check` in laser | passed |

K needed no change for the update. The check needed two. It now reads the
v2 report and requires one `complete` entry. It also allows a one-hour native
timeout, because a run stopped by the five-minute default reports
`invalidated`, not failed.

# Mutation sweep (second round)

Every implementation file was swept again on `3214567e`, on the final
inputs, with no sample limit. The command was `kmutate FILE --root . --max 100000 --timeout 120
--run 'python3 -B oracle/sample.py GROUP'`, run in a frozen copy of the crate.
The reports and `MANIFEST.tsv` are in `oracle/mutations/sweep/`. Each file's
`inputs_sha256` equals `oracle/sweephash.py FILE GROUP` run on the committed
crate.

| File | Seeded | Refused | Survived |
|---|---:|---:|---:|
| `verify.lsrk` | 804 | 782 | 22 |
| `ledger.lsrk` | 181 | 177 | 4 |
| `manifest.lsrk` | 259 | 242 | 17 |
| `symbols.lsrk` | 585 | 560 | 25 |
| `tool.lsrk` | 145 | 140 | 5 |
| `main.lsrk` | 64 | 64 | 0 |
| `build.lsrk` | 70 | 70 | 0 |
| `delivery.lsrk` | 32 | 32 | 0 |
| `activity.lsrk` | 295 | 293 | 2 |
| `native_views/gradle.lsrk` | 303 | 301 | 2 |
| `delivery_fixture.lsrk` | 156 | 139 | 17 |
| `dex.lsrk` | 679 | 664 | 15 |
| `game.lsrk` | 401 | 379 | 22 |
| `hybrid_verify.lsrk` | 476 | 460 | 16 |
| `world_table.lsrk` | 267 | 254 | 13 |
| `native_views.lsrk` | 73 | 65 | 8 |
| `native_views/libraries.lsrk` | 13 | 13 | 0 |
| `native_views/protocol.lsrk` | 37 | 34 | 3 |
| `native_views/resources.lsrk` | 85 | 79 | 6 |
| `sdk.lsrk` | 107 | 104 | 3 |
| **Total** | **5,032** | **4,852** | **180** |

No mutant timed out. Each of the 180 survivors has exactly one row in
`mutation-survivors.tsv`, keyed by kmutate's own line, `was` and `became`.
Each row says why the changed program gives the same answers. No row lacks a
survivor, and no survivor lacks a row. The first sweep of this round
(`verify.lsrk` and `ledger.lsrk` before the last tests were added) left 31
survivors in `verify.lsrk`. Nine of them were not equivalent programs, and
the final sweep refuses all nine:

- `verify.lsrk:98` `available: as_u64(limit-pos)` → `limit+pos`. This was a
  real gap: every replayed `at_entry` call had its local header at offset 0,
  so the two bounds were equal. `test_entry_limit` puts the header at offset
  4 and requires the entry to be refused one byte short of its data.
- `verify.lsrk:39` (`n<24` → `n<23`) and `:45` (`len>=32` → `len>=31`). These
  are unreachable through `at_signature`, but each is an ABI answer.
  `test_signature_bounds` calls both entries directly.
- `verify.lsrk:60` (`central.len<46` → `<=46`, `<47`) and four mutants of
  `:68` (`row.len<6` guard of `at_entry_local`). `test_entry_limit` passes a
  46-byte central record and a five-word row.

Each of these was applied by hand to a copy with the new tests and run
through the same driver, which refused it. Then the sweep was rerun on all
20 files.

`ledger.lsrk` `n!=832` → `false`, the only unproven survivor of the first
round, was already refused in that first sweep under base 007. The new
vector (a complete ledger followed by one more key) pins the case directly.


# First audit

This section was written against compiler `335a4d45` and is kept as it was,
except for this note and the note under F2. Its counts come from that run.
Where the second round changed the code or the check, the sections above
give the current state.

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
(Second round: G2 moved this bound into `at_entry_local`, which compares in
`u64`, so the seed is now `as_u64(size)>available-as_u64(start)` →
`as_u64(start+size)>available`, a `u32` sum that traps. The final full check
refuses it with the other 32 seeds.)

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

This round's per-file table is superseded by the second round's full sweep
on update 7 (above); its reports are in git history at commit `45e3b4643`.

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
