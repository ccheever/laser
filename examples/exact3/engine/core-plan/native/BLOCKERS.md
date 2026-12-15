# Native group

## Friction

The compiler emits “git unknown” in the ABI banner. The environment K_PIN
still names dc92ac9b. Read the updated compiler-pin file and hash both tools
instead. A revision in the compiler output would remove the ambiguity.

## Integrated test blocker

At the Exact3 pin, in the unmodified workspace, run

    cargo test --offline --locked --no-fail-fast -p exact-core-plan -p exact-core-cost -- --test-threads=2

Set EXACT_CORE_PLAN_CENSUS_OUTPUT to a fresh scratch file. The default
catalogue in engine/core-plan/tests/census.tsv begins with 81 apps and
101 plans. The reference writes 83 and 103. The unchanged assertion at
tests/census.rs line 344 reports

    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
    error: test failed, to rerun pass `-p exact-core-plan --test census`

The pin and ledger belong to the upstream owner. No filtering, ignored
failure, replacement ledger or test edits are part of the gate.

## Dispatch and exchange

Rust native_tables.rs stores Option<fn(...)> in NativeTables and fills
the slots in a generic const constructor. Minimal K probe on 2f0700f0

    record Reader:
        check: fn(u32) -> bool

With a tab before check, `laser check reader.lsrk` reports

    reader.lsrk: K line 2: expected one typed field per line

A callable field or a typed dispatch binding would simplify the bridge.
The PLAN rule already gives a viable K representation. CpNativeTables
uses integer tokens, including a distinct combined check token. The
default Rust adapter retains a const mask and host for callers requiring
const construction. It has no exact_native function-pointer table.
The native readers require the mounted property set and scene side
arenas for publication. The two modules stage rows on borrowed inputs.
They cannot install those rows into the shared session here. Presentation
also relies on projected plan values, parent and selection facts.
These are partial ports until the surrounding plan, scene and session
owners exchange the inputs, adopt the rows and release the storage.

## Friction in the join and harness

* In a parameter list, `edit rows,ids: Slice[u32]` leaves ids read-only.
  The write failed with LSR1003. Use `edit rows: Slice[u32], edit ids:
  Slice[u32]`. A grouped edit applying to both names would be clearer.
* The generated ABI directory words and a rustc executable named words
  conflicted. rustc reported “the generated executable for the input
  file ... conflicts with the existing directory "words"”. Use scan_words
  and keep the directory. A dedicated output subdirectory for each
  executable avoids sharing that namespace.
* A port record consumed by Option::map_or caused Rust E0382 at the
  later presence query. The adapter now borrows via as_ref().
* Multiple providers of the same symbol stop the combined build. The
  sites and native projections both selected SC_NONE and sc_flag. Native
  defers to sites only in the lead join. Per-module imports with
  dependency deduplication would let the caller use the same source
  graph for native, wasm and the lead's combined library.

## Combined providers at 9a723f226

The lead join initially stopped on duplicate SC_NONE and sc_flag.
After deduplication, laser check over the ten landed groups reported
11 diagnostics. These are representative lines from the unmodified
lead graph with this group's manifest.

    [LSR0102] Error line 6730:2 (286334..286375): unknown K function `base_read_decimal`
    [LSR0102] Error line 7527:2 (320834..320923): unknown K function `base_padded`
    [LSR0102] Error line 7564:3 (322293..322336): unknown identifier `PLAN_CODE_LAYOUT`
    [LSR0107] Error line 7566:3 (322348..322388): unsupported call target in K
    [LSR0105] Error line 9818:2 (398493..398551): integer literal 9218868437227405312 does not fit `u32`

Adding the four existing providers listed in NOTES.md to the scratch
join exposed an overlapping definition.

    [LSR0102] Error line 7346:1 (306884..306959): duplicate function `base_float`
    [LSR0102] Error line 363:1 (10574..10649): first declaration of function `base_float`

The two base_float definitions are byte identical. The lead can keep
the links entry and exclude this export from number.

Adding those providers and omitting the duplicate export in scratch
produced “OK (61377.48 ms, 0 diags, 1780/6550 checks deleted)”.
This trial touches no other group. The shared build script belongs
to the lead.
