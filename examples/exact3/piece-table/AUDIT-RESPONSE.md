# Response to the independent piece-table audit

The reviewed baseline was refuted. The current claims are in
`coverage.csv`. The revision fixes cover PT-1 and the two depth cases
raised separately by the reviewer. General TOML error parity remains open.

## PT-1. A path containing byte 1

The Rust adapter used to unescape the no-owner field and then look up
that string as a path. When the table contained a real U+0001 path the
unowned query returned that path. The native reproduction failed with
`Some("\u{1}")` where Rust returned `None`. The adapter now tests for a
single raw 01 byte before unescaping. A real 01 byte is encoded as 02 31.

`oracle/owner.rs` links the adapter and the unmodified crate side by side.
It compares `unowned/file.rs`, the control-character path and a child
under that path. The committed operation 4 vector also checks the K wire
representation. The adapter replays a revision for each later owner query.

## PT-2. Fold boundary

For a ceiling of 10 and a credited growth of 2, new bases 11, 12 and
13 with empty growth cover both sides of equality. The K test receives
the Rust result for each. The named fault `fold_base_gt` changes the
comparison in `rows.lsrk` just as M6 did. It must fail compiled replay.
M1 is equivalent because CR and form feed are both whitespace at the
end of a source line. Its reason is in `mutation-survivors.tsv`.

## PT-3. Generated inputs and refusals

`bash check.sh` calls `oracle/run.sh`, which runs `oracle/generate.rs`
as part of the optimized native comparison. Each of nine operations gets
one million cases from seed `81bfe387129f45a1`. Paths, source tokens,
raw strings, nesting, growth folds, malformed rows, retirement and
message syntax vary. The comparison checks the status and exact bytes,
including failure order, maps and owners. Each iteration also runs a
valid revision for a lookup, even when another generated edit is refused.
The assertion reports the first discrepant input.

Case 320 exposed a multiline string containing consecutive carriage
returns before LF. The original K error truncated the source line and
reported the wrong reason. The new vectors failed first. The formatter now
keeps embedded CR and distinguishes an invalid CR from CRLF. The depth
vectors cover 79, 80, 81, 85 and 100 array levels. K now recognizes the
reader's recursion refusal for this sequence of array openers. Other
malformed TOML can still differ in its reason and highlight span. The
adapter also uses Rust to serialize an incoming `toml::Table` for
`ceiling`. Both remainders belong to the partial library row.

## Verification and limits

The adapter probe records a bit after a successful compiler-generated
FFI call and checks it separately for every runtime entry. In throwaway
copies I made each of the nine entries return early in turn. All failed,
including a constant true for `is_counted("src/lib.rs")`. The real
adapter and unmodified Rust are compared independently of this guard.

The event buffer needs 13 words per provisional event. The adapter
checks that 13 times the input byte sum plus its 128-byte allowance fits
a u32 word count. Larger requests can be refused before Rust would
refuse them. The native suite checks the largest accepted and first
rejected capacity calculations without allocating those buffers.
The Rust adapter owns the backing vectors, typed return values and
retained query inputs. K suballocates, scans, orders and checks the rows.

The check compares the test counts and failure names from the actual
stock and adapted exact-governs runs. It preserves a failing integration
exit status. See `evidence.json` for the host, compiler, replay and suite
results. No integration credit is claimed for this crate.

## Observed rerun at compiler 9d7587d8

A clean macOS arm64 archive regenerated 151 vectors. All 169 tests passed
on optimized native, ASan/UBSan, Pilot and Wasm. Lean verified both
targets with 797 of 1,480 sites approved. All 20 named faults failed
compiled tests and all nine generated million-case comparisons matched.

The per-file search at 2f0700f0 in `oracle/review-faults.tsv` seeded 303 faults
across the nine authored implementation files. The unchanged declaration
file offered zero candidates. There were 288 initial refusals, one
non-advancing scan timeout and 14 survivors. Six survivors now fail on
replay, including both equality positions on the CR diagnostic line.
Eight are equivalent as explained in `mutation-survivors.tsv`. No
timeout counts as a refusal. The search sampled up to 40 faults per
file. Vendored snapshots and the replay harness are outside this count.

The stock and adapted tests both passed 45 of 48. The failures were
`a_check_that_names_nothing_is_refused`, `every_tracked_path_is_governed`
and `every_header_parses`. The check exited 1 with the archive unchanged.

Update 4 left two additional checked multiplications in
`vendor/base/number.lsrk` at lines 94 and 95. They convert limb counts
to bit counts. Lean no longer establishes the upper bounds on n and m
at this point in `base_exact`. The 120-word backing arrays and runtime
checks remain. Both targets showed the same change. The 169-test
replay had zero Pilot fuel exhaustions.

The follow-up mutations were also rechecked at 9d7587d8. All matching
operator positions in the six non-equivalent survivors failed replay.
