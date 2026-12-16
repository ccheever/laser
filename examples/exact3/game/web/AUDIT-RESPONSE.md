# Response to the independent game/web audit

This records the earlier audit response at 2f0700f0. See [research](research.md)
for the subsequent compiler update and measurements.

The reviewer confirmed the status and evidence rung of all 23 files.
[Coverage](coverage.csv) keeps those statuses. The changes below address
the three findings and the receipt contract note. The port remains
partial. No file claims reviewer approval at rung 4.

## Reproductions and fixes

| Audit input | Change | Regression check |
|---|---|---|
| M11, move left from x=1 with sprite 0x010001 | Added the first movable position to the zero and interior cases. Rust and K both return 0x010100. | test_walk_one_left rejects changing x>0 to x>1. |
| M02, refused adoption with outcome ok and reason byte 0xff | Added invalid reason and invalid outcome inputs. Both refuse with GW_BAD. The direct quote check also exercises the private UTF-8 guard. | test_invalid_adoption_text rejects removing the guard. |
| Direct case 22, truncate negative zero | The previous integer round trip produced positive zero. gw_time now converts only strictly positive values below the signed conversion bound. | test_signed_zero_clock compares the pair to [0x8000000000000000, 0] and also checks positive zero. A named mutation restores the old behavior. |
| Section 7, unsupported receipt modes | gw_receipt rejects a mode above 2 before examining the prefix or copying any bytes. | test_invalid_receipt_mode tries 3 with invalid UTF-8 and the largest u32 with valid text. The destination stays unchanged. |

The tests were committed first in e038918d3. The run before the fixes
passed 407 of 409. Both test_signed_zero_clock and test_invalid_receipt_mode
failed on optimized native, ASan/UBSan and Pilot. The first fixed run
passed 409 of 409 and rejected 153 named mutations. Three more cases
cover the newly ported operations.

Running `python3 -B oracle/reviewer.py` against the pinned compiler
rejected all eleven behavior-changing mutations on the original
affected K functions. In particular M02 failed test_invalid_adoption_text
and M11 failed test_walk_one_left on all three builds.

The reviewer also tried M03, starting the bounded action scan at loop
counter 1. The counter bounds iterations and never indexes the text.
An accepted line consumes at least a digit and a tab. An input needing
one iteration per byte has no accepted lines. The proof is recorded
separately in [the survivor ledger](mutation-survivors.tsv). The other nine rejections reproduced in the original cases.

The independent sweep also exposed a missing credit refusal in the
test suite. Removing the guard on held < previous passed the first
bridge sweep. test_boundaries now checks previous=2 against held=1
and held=2. The former refuses before subtraction. The latter replaces
the old payload. The repeated sweep refused all 40 bridge
mutations. The fast suite also rejected this exact mutation.

Across the 15 implementation files and the fixture formatter, kmutate
seeded 620 faults. The final batches refused 609 with no timeouts.
The [ledger](mutation-survivors.tsv) explains each of the 11 sampled
equivalences plus the separate M03 mutation. The first eight files
(canvas, reload, panic, stamp, schema, bytes, devices and exports) ran
through laser test. The remaining eight ran the same selected vector
bodies through checked native builds with WEB_AUDIT_NATIVE=1. The
full positive suite and the 164 named negative cases used laser test.

## Reproduction on a fresh checkout

Run `./check.sh` with the environment described in [README](README.md).
The runner obtains the compiler commit and binary digest, asks rustc
for its version and uses Cargo for all dependency resolution. Workspaces
and evidence go under the build root. The K-only command reads no Rust
source. Only SEED, ACTIONS and SPRITE use build-time K answers.

* **Missing Wasm linker.** The previous run on the review machine stopped
  at the standalone suite link. The runner now locates wasm-ld through
  the active Rust sysroot, with a rust-lld alias or PATH fallback.
  The Node runner still has to execute every exported suite case.
* **R9, bypassing K.** The audit's stubbed gw_name failed a Rust test.
  The runner now requires every expected direct native binding to be
  observed. It runs the successful native callers again with each
  observed binding individually returning an error before entering K.
  The caller must fail or change its deterministic output. Internal
  helpers and release-only diagnostics are listed separately in the
  evidence. The log starts after constant generation.
* **R10, ownership.** There is no serde derive. Rust retains the Data
  declarations for HostRecord and Physical, the typed Physical and
  InputEvent decoders, LookPart decoding, frame and holding encoders,
  and callback and storage ownership. The affected rows are partial.
* **R11, generated comparisons.** The seeded generator tests adoption
  headers, seed extraction, omission strings, action and binding rows,
  schema names, JSON refusal output, receipt writes, CLI selection and
  clock conversion. It compares one million cases per path with Rust.
  It reports the first differing input and generator state. The full
  Unicode comparison covers every scalar.
* **R12, refusals.** The linked probes compare exact published bytes,
  codes and text with stock Rust, including invalid UTF-8 before
  trailing data. The separate K suite checks overflowing sums without
  allocating multi-gigabyte inputs. The test census uses the current
  Cargo summaries and requires identical stock and linked test names.

## Work on the remaining files

| Reference | New K work or verification | Remaining boundary |
|---|---|---|
| src/bridge.rs | gw_omit uses the vendored game/data reader to decode a canonical string and report the first error and byte offset. | Typed readers, holding encoding and consumer macros |
| src/devices.rs | gw_flag interprets the raw control words. Integrated calls exercise 0, 1, 2 and u32::MAX. | Physical decoding, typed effects and consumer macros |
| src/exports.rs | gw_abi_len decides output visibility and representable diagnostic lengths. | Named ABI declarations in downstream crates and live raw pointers |
| src/lib.rs | gw_input orders stamp consumption, health, event decoding, enqueue and immediate delivery. gw_time preserves signed zero. | Open game implementations, captured callbacks, typed codecs and backing storage |
| examples/canvas2d/wasm.rs | Stock and linked release modules exercise the existing platform entry. | Both export macros expand in the consuming Rust crate. The six platform lines remain untouched. |

The lane's BLOCKERS.md records spans and diagnostics. The compiler at
2f0700f0 still refuses the three minimal examples in repro/macros.lsrk,
repro/callback.lsrk and repro/game.lsrk with status 2. Macro expansion
affects bridge, devices, exports and the platform entry. The callback
and trait examples apply to lib.rs.
