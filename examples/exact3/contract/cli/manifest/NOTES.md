## For the lead

Use the existing shared records. Three producer joins are missing from the
standalone adapter.

* Supply the live `CliActivePolicy` arena and index with a Directory request
  handle for manifest and localization reads. Keep one charge history across
  reads by the compiler, manifest and strings. The request and settlement
  operations in shared/active_policy.lsrk already implement the budget rules.
  A newly activated policy per reader would give back credit.
* Supply the syntax File and Plan handles, per-compile `CliSourceTable`,
  `CliSourceUnit` arena, associated spans and grant environment for account
  checks. The group consumes header secrets through the vendored lower
  operation. The remaining producer calls are Plan.account_call, source_use,
  kept_names and source-path resolution on that same file. Grants has K
  operations for its own data. The adapter needs their live input tables.
* Connect the pending parse, resolution and compilation stages of
  `CliCompileCall` to the driver, including the path case, and expose the
  formatter for declared-source replay. A successful turn without a real
  plan cannot satisfy the origin assertion.

The eight assigned files use wc -l, totaling 2,850. GROUPS.tsv counts
the final empty segments as eight extra lines.

## Integration

Stage as in oracle/check.py and oracle/extras.py. Use
oracle/adapter/methods.py as the list of installed bodies. Its controls
run one substitution at a time in a separate test binary. The installer
requires a marked scratch workspace and links seven K archives. The
group does not change the pinned Rust checkout.
