# Native group

## Integrated test blocker

With the unchanged Exact3 workspace at fa6a2bcc and rustc 1.100.1, set
EXACT_CORE_PLAN_CENSUS_OUTPUT to a fresh scratch file and run

    cargo test --offline --locked --no-fail-fast -p exact-core-plan -p exact-core-cost -- --test-threads=2

The default engine/core-plan/tests/census.tsv begins with 81 apps and
101 plans. Rust writes 83 and 103. The unchanged assertion at
tests/census.rs line 344 reports

    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
    error: test failed, to rerun pass `-p exact-core-plan --test census`

The pin and ledger belong to the upstream owner. No filtering, ignored
failure, replacement ledger or test edits are part of the gate. This
blocks rung 3 for all 798 native and 524 presentation lines. It holds
back zero lines of K logic. Rust alone reproduces it with no K loaded.

## Friction

* `laser check repro/reader.lsrk` on 91ed8193 rejects a stored function
  pointer with “K line 2: expected one typed field per line”. A typed
  callable field would simplify the bridge. K uses integer tokens and
  an explicit table instead. Const dispatch is generated from K for
  all masks. Runtime callbacks use property requests, a reply word and
  caller-owned row storage. No source lines remain blocked by this
  compiler restriction.
* Grouped edit parameters caused LSR1003. In `edit rows,ids: Slice[u32]`
  only rows is writable. Use `edit rows: Slice[u32], edit ids: Slice[u32]`.
  A modifier applying to both names would be clearer.
* The generated ABI directory words and a rustc executable named words
  conflicted. rustc reported “the generated executable for the input
  file ... conflicts with the existing directory "words"”. The harness
  now uses scan_words. Separate binding and executable directories
  would make name collisions less likely.
* Reading an optional port after Option::map_or caused E0382. Borrow it
  via as_ref(). Collect projected facts while the plan owner is live
  and use indices across calls. No loan escapes.
* The ABI banner says “git unknown”. Record the pin and tool hashes
  independently. A compiler revision in the banner would aid auditing.
* The previous repeated decimal and layout definitions were resolved
  by the lead. The current eleven-group join passes without edits.
* The audits exposed an omitted no-std guard. The original code
  returned 0 for a pan plus rotation while the adapter returned 128.
  The adapter now propagates the configuration to K. Explicit
  configuration inputs and paired harness builds keep this visible.
* The original single packed command map made the 32-bit slice limit
  apply to the entire store. The new trie lends individual rows and
  bounded windows of key bytes. A native 64-bit slice ABI would avoid
  the chunk protocol. Plan and mounted property projections still
  use u32 offsets. Out-of-memory behavior was not compared.
