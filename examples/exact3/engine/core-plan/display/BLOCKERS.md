# Display group

## Rung 3 blocked on the reference census

In the unmodified Exact3 fa6a2bcc workspace with Rust 1.100.1, run

```sh
EXACT_CORE_PLAN_CENSUS_OUTPUT="$CARGO_TARGET_DIR/display-stock.tsv" \
  cargo test --offline --locked --no-fail-fast -p exact-core-plan --test census
```

Cargo exits 101. The failure occurs before installing any replacement.
The observer and the K adapter reproduce it. On compiler 91ed8193
the full group check exited 1 with the following message.

    Stock census blocks rung 3. Observer and adapter match stock. No additional test failures.

The adapter run passed 634 tests, failed this one and ignored two.
The group now reports an integration mismatch separately with exit 2.

```
engine/core-plan/tests/census.rs:344:9
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
engine/core-plan/tests/census.rs:355:10
called `Result::unwrap()` on an `Err` value: Any { .. }
test app_and_declared_fixture_plans ... FAILED
```

The default tests/census.tsv has 81 apps, 101 plans and 16 fixtures.
The emitted census has 83 apps, 103 plans and 16 fixtures. The extra plans
are frame and web-fixture/routes/appearance. There are also count changes
including scroll margins and padding for apple-appearance. All three
candidate files have the same SHA-256 digest.

```
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904
```

The reference owner needs to reconcile the ledger and inputs at the pin.
The port leaves the ledger, app set and tests unchanged.

## Other integration findings

The old `duplicate Lean function 198` error at 57ddbe47c came from
bytecode and links. The merged graph at 9a723f226 stopped on a
different pair of providers. The first diagnostic is

    ValueError: SC_NONE defined in both sites/vendor/schema/selected.lsrk and native/vendor/join0.lsrk

Supplying SC_NONE and sc_flag once in scratch revealed

    [LSR0102] Error line 6730:2 (286334..286375): unknown K function `base_read_decimal`
    [LSR0102] Error line 9785:2 (400806..400845): unknown K function `base_read_decimal`
    [LSR0102] Error line 9872:2 (403126..403204): unknown K function `base_read_decimal`
    [LSR0105] Error line 9875:2 (403264..403322): integer literal 9218868437227405312 does not fit `u32`

The earlier scratch join passed all seven steps after using the full
links number and fields providers and the system linker. A later
integration at f871cbfb9 supplied the decimal provider but failed at
oracle/combined.py line 126.

    ValueError: SC_NONE defined in both vendor/kernel/schema/common.lsrk and sites/vendor/schema/selected.lsrk

Removing only identical copies of SC_NONE and sc_flag from the sites
selection and native/vendor/native0.lsrk in a scratch archive passed
all nine checks. The lead's change at 2cd2451f3 now compares the
projections before omitting repeats. An unmodified archive passed all
nine steps on macOS with the platform linker. The aggregate ledger
also lists each display path once. Both issues are resolved.

Two candidates for the dependent check already failed on stock Rust.
The direct dependent exact-engine-origin passed and is used by check.sh.
The stock command prefix for the trials was
`cargo test --offline --locked -p exact-core-plan`.

- `-p exact-core-link` failed compiling example product_textgrid.
  Adding `--lib --tests --no-fail-fast` failed compiling test unread.

```
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-link/examples/../tests/fixtures/products/textgrid.expr:1:1
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-link/tests/fixtures/products/unread.expr:1:1
```

- `-p exact-core-layout --no-fail-fast` failed the plan census and
  three layout tests.

```
table::every_site_names_a_call at engine/core-layout/tests/growth/table.rs:661:9
assertion `left == right` failed: layout/api/src/style.rs:800
  left: Some("}")
 right: Some("let end = (self.offset + TEXT_PART_BYTES).min(text.len());")
a_long_ascii_run_keeps_one_grapheme_table at engine/core-layout/tests/turns.rs:576:9
assertion `left == right` failed: 65544-byte allocations
  left: 2
 right: 3
census::every_public_call_has_a_place at engine/core-layout/tests/turns/census.rs:311:9
LayoutJob::txn_set_text_style is a public call with no place in engine/core-layout/tests/turns/census.rs
```

## Friction

On macOS 27, even the following test needs the system linker.

    pub fn test_small() -> bool:
        return true

The carried-style test in tier2.rs hit the same failure under laser test.

    ld64.lld: error: could not load TAPI file at /Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/lib/libm.tbd: malformed file
    /Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/lib/libm.tbd:4:20: error: unknown architecture

Used CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld for laser test. Prefer automatic
selection of the system linker for SDKs lld cannot parse. No K change.

The stock release crate also requires -Clto=thin for the oracle on macOS.
Initial rustc output included "Unknown attribute kind (105) (Producer:
'LLVM23.1.5-rust-1.100.1-stable' Reader: 'LLVM APPLE_1_2100.4.1.1_0')".

DisplayScope and OffsetBases use a caller loan such as
`edit w: Slice[u32]` plus explicit offsets and request codes. The same
source must build for wasm32 and native. I would use a scoped growable
arena with typed rows and borrowed views on both targets if available.
Shared integer record imports help native declarations. They still cannot
express the borrowed plan and mutable loans in a shared record. The group
uses the prescribed join for the ABI and wasm32 replay. No additional
compiler defect is needed to explain the census.

Two local harness errors were corrected before collecting evidence.
The first harvest got

    error[E0689]: can't call method `checked_sub` on ambiguous numeric type `{integer}`

An explicit integer width fixed it. A first fault selector failed
`assert base.count(old)==1` because typography also tested 204. The selector
now includes the next comparison. The first full mutation run reported

    SURVIVED frames.lsrk:60  `mode==0` -> `false`
    RuntimeError: mutation check incomplete

A duplicate-caller case now
requires rejection even when both caller IDs match. The research note
describes other cases added during development.

## Steering audit

All 1,450 source lines have K implementations. No missing compiler
capability holds back any source lines. The rung 3 failure reproduces
with the Rust-only command above, before compiling K.

Growing the test dispatch encountered the following Lean failure.

    Lean certify gate failed on `probe` (724 residual site(s)): function 99 failed Lean cutpoint check, function 100 failed Lean cutpoint check, function 101 failed Lean cutpoint check

I split the direct helper tests into cp_display_private and kept the
packet decoder in cp_display_case. I would prefer a diagnostic naming
the failed function and loop. The same test inputs then passed the
Lean build and both target replays.

An initial standalone build using bare mktemp on macOS allocated outside
the explicit TMPDIR. I moved those files into scratch and changed the
launcher to pass a template rooted at TMPDIR. A new clean export built
with no Rust directory and all outputs under the requested scratch root.

The first 503-change run after adding boundary cases found one more
observable change beyond the five equivalent substitutions.

    SURVIVED blocks.lsrk:47  `and` -> `or`   if a[i+3]!=2 and picked==CP_DISPLAY_NONE:
    RuntimeError: mutation check incomplete or survivor ledger differs

The old panel was safe even with the erroneous choice. Two new cases
supply an unsafe panel with no block candidate. Repeating the substitution
in scratch now fails with `packet 410 rejected (status 0)`. The correct K
passes both cases. No ledger exception was added for this mutation.

## Independent audit regressions resolved

Before changing the implementations the validated two-node plan
sharing one binding aborted with exit 134.

    adapter/display_bridge.rs:32:9
    assertion failed: len <= n

The caption comparison failed with exit 1.

    parent None button 4294967295 expected (false, 0) got (true, 1)

Both now pass. An initial probe encoded LoadParam with four operand
bytes and hit `validated instruction: Malformed { pc: 3 }`. The corrected
probe uses its two-byte operand. Selecting the unoptimized build-time
exact-num library also caused the ThinLTO error
`failed to get bitcode from object file for LTO (Can't find section __bitcode)`.
The probe takes the optimized artifact from Cargo and retains all
dependency search directories.

The first per-file sample of the revised style source found

    SURVIVED styles.lsrk:111  `a.len!=2` -> `false`
    SURVIVED styles.lsrk:118  `>` -> `>=`

Length and catalogue boundary cases now reject both. The negative
control with a modified snapshot file exited 1 with
`ValueError: vendor/base/text.lsrk differs from pinned snapshot digest`.
The early-return controls exited 1 at `./audit unread` and
`./audit scope`. See AUDIT-RESPONSE.md for the full reproductions.

## Second audit regressions resolved

Running the mixed-mode vector before changing the cache exited 1.

    first false mode true expected true got false
    first true mode false expected false got true
    RuntimeError: ./audit mixed

The adapter now invalidates its projection and workspace together.
A solver fixture initially tried to write a private field and failed
with `error[E0616]: field style of struct BoxStyle is private`. It now
uses BoxStyle::apply. The twelve new named faults all fail a packet.
See [the second-round response](AUDIT-RESPONSE.md) for the controls.

A direct call of oracle/mutation.py with CARGO_TARGET_DIR unset produced
`KeyError: 'CARGO_TARGET_DIR'`. The standalone launcher sets it for its
own process. For direct Python invocations set the target directory
explicitly. With that variable set and no Rust tree, both packet probes
passed all 1,356 cases. The K-only launcher built successfully with the
variable unset.

## Final audit checks

The earlier packet replay accepted Y2 and Y4, each with 1,356 of
1,356 passing. The new packets reject both after successful compilation.

    Y2   packet 705 rejected (status 0)
    Y4   packet 691 rejected (status 0)

The first scratch reproduction of SKIPA used an unqualified BindingKind
and failed to compile with E0433. Qualifying exact_plan::BindingKind
reproduced the missed fault. The previous quick check exited 0.
With the identical edit in a new scratch export the changed-reply
control exited 1.

    RuntimeError: ./audit reply unread_rows: adapter result unchanged after altering K reply

The controls live only in the comparison harness. The production K
and the integration adapters are unchanged by these three checks.
