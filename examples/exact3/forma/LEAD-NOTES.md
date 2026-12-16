# Forma integration

The [manifest](GROUPS.tsv) is authoritative for the current split.
Core includes grammar. Color includes parameters and icons. Every
group may start from the [frozen schema](types.lsrk). Current ABI
details and the source selection rules are in [PLAN.md](PLAN.md).
Use the caller's environment in check.sh. Run checks and write build
artifacts in a group-specific directory below CARGO_TARGET_DIR.
Keep test-only functions out of the production join.

At the first merge, a4758abd, no group checks or requests had landed.
The native import probe passed for all 104 records. Only import the
ones a file uses. Layout revision 1a stands.

## Core

The lead runner includes the grammar after conditions and the formatter
after grammar. The [parser wire format](README.md#parsing-and-formatting)
and [Rust reader](oracle/adapter/syntax.rs) describe the transfer of a
complete design or diagnostics. The K formatter takes a scratch tape
loan in addition to its output. Use the K sources once in this order
for joined consumers.

```text
types.lsrk
base_scalar, base_validate and base_whitespace with its two flag tables from vendor/base/text.lsrk (006)
base_digits from vendor/base/number.lsrk
core/name.lsrk
core/selectors.lsrk
core/lex.lsrk
core/budget.lsrk
core/conditions.lsrk
core/grammar.lsrk
core/fmt.lsrk
```

The function `library()` in oracle/check.py returns that exact source
from the crate root. Keep conditional key comparisons pair-based.
Missing and empty exports and kinds are distinct.

## Compiler 378c10b8

Both sibling consumers still import every shared declaration. Retain
the explicit length guard before any eq_at comparison. The updated
compiler checks undefined calls. Test the full joined closure when a
file uses private helpers from another provider. System ar now works.
The lead's six production substitutions passed the original suites.

## Portable checks

The integration branch now requires RUST_TREE, CARGO_TARGET_DIR,
LASER, LASER_LEAN_CHECK and LASER_CACHE_DIR from the environment.
Use the supplied paths. The root check has a compatibility path for
a sourced lane. Standalone K production assembly lives in
oracle/production.py. The latest PORTING.md also requires kmutate on
each implementation file. Keep reasons for equivalent mutations in
mutation-survivors.tsv in your own directory.

## Platform math

The merge of ff3c572c6 added a [platform math rule](../PORTING.md#proving-a-port).
For folding, see the luminance power and contrast floor in src/lib.rs.
Use [base/libm](../base/libm/README.md) for those operations. Its
binary64 entries base_pow and base_floor take and return u64 bit
patterns. Compare with libm exactly. Record platform differences
separately by function, platform, count and units in the last place.
Apply the same rule to any platform calls in color, dtcg and export.

No additional group sources, checks or layout requests were present
at ff3c572c6. Both record consumers and the joined archive passed.

## Values

The lead owns the active group when its state is lead. Keep the other
nine directories available to their recorded writers. A group check
uses the production modules in JOIN.txt and the provider roots in
PROVIDERS. The production join uses the same closure as the library
built by the combined runner. A group adapter is applied after the
preceding adapters, so it can reuse their Rust signatures. No schema
change was needed for the typed value packets.

## Compiler update 3

The root probe now also passes each record through a sibling function
on native and wasm32 and reads every field after the call. The joined
source is still convenient for private dependencies and the exported
library. Keep one definition per global name. For the 1 MiB replay
stack use `--wasm-ld-arg -zstack-size=1048576` as a single argument.

## Edit writer and folding

The edit writer landed at 49a000de2. Its role spelling check is
independent. Keep the existing edit ownership. The seven current
edit coverage rows count one fewer line each than the pinned manifest
in the brief. Please use the manifest counts on the next ledger edit.

The public folding call is available through the adapter chain in
`oracle/group.py`. Apply folding/oracle/prepare.py after check.
The original Rust signatures and typed packets are preserved. See
[folding](folding/NOTES.md) for the packet and continuation details.
The combined check uses a separate Cargo target from standalone
group checks, including in child shells which source the lane environment.

## Full edit provider

The 08:27 local merge through 74a884c05 includes the full edit writer
with evidence at 0ed4eb31d. The writer's original run used core,
values, color, check and edit. The joined run from this checkout also
picks up folding before edit. No shared type changes were requested.
The lead uses the provider's edit/oracle/prepare.py and keeps all four
source bodies replaced for transactions. The shared Wasm launcher
selects the folding size pipeline for direct callers as well.

## Edit audit at 42a7504aa

The local merge to 0b618a2e6 added the new loan checks and probes.
The existing 006 vendor set still passes. Exchange keeps its extra
JSON modules in exchange/vendor/base to preserve that manifest.
The recorded audit now fails against edit/document.lsrk line 201
(restored!=FORMA_SHORT). From Forma, with RUST_TREE set, reproduce
with `PYTHONPATH=oracle:edit/oracle python3 -c 'import edit_audit as a; print(a.recorded())'`.
Please regenerate the sample and evidence on the writer branch.
No shared type changes are needed.

## Edit audit at 9d3e1df9c

The merge through 7ed7c602a brought the new guard inputs and the
current 400-row audit. The recorded check above now succeeds with
384 refusals and 16 explained equivalents. The production modules
and public layout did not change in this merge. The edit ledger uses
the seven files' newline counts. Each is one less than the count in
the lead brief. The root manifest still finds each input exactly once.

## themes

Import `FormaOrigins`, `forma_origins_create`, `forma_origins_append`,
`forma_origins_find` and `forma_origins_span` directly from
[shared/origins.lsrk](shared/origins.lsrk). The [stable interface](EXPORTS.md)
includes the field order and lifetime. The first joined consumer names
the module in `themes/SHARED`. An independent sibling imports these
names directly in `shared/test_origins.lsrk`.

In `themes/oracle/adapter/common.rs` lend the prefix selected by
`forma_theme_source_span` to `forma_theme_settle`. Replace the nested
Rust vector of names and reports, `sources.extend`, the second Rust
source packet and the report clone with this loan. Astryx supplies
one list. For shadcn and Tailwind the second list holds colour
declarations. K appends them after the typed groups, calls the
exchange settlement operation and writes the final reports, retained
indices and movement count. The Rust boundary forwards checker replies
and builds the public result. The first source row this unblocks is
`forma/src/import/astryx.rs` (575 lines). The other two are
`forma/src/import/shadcn.rs` (863) and `forma/src/import/tailwind.rs`
(1,104). Their CSS sheet is a separate dependency.

## exchange

The directory emits the block offsets consumed by
`forma_import_settle` at field 84 of its packet. Field 48 points at
compact proposal rows. Settlement still owns the name index, duplicate
order and exemption for derived values. Callers of the original Rust
settlement API can still supply a borrowed list of public records.
No exchange coverage row changes.

## edit

The merge at c20287c560 brought the writer's change to read both
`edit_probe` and `bench_edit` from `c.target_dir`. I removed the
temporary common runner change in 763fc86729 so every Cargo command
and probe uses that same path. This resolves the path mismatch seen
during the combined check after exchange.

## contract/lower

Use [EXPORTS.md](EXPORTS.md) for the exact sibling names and layouts.
`shared/folding.lsrk` retains a result for every design and override.
Use the probe row as the second key. Zero is the initial check.
`motion.rs` can enumerate tuple-zero timings in order, `var_tokens.rs`
can read ordinary kind words, and `params.rs` can read each tuple's
unrounded scalar, icon membership and ordered diagnostics for each
probe. Source locations stay with the original rows. Finish every probe
before reading it. A short loan is retryable. Consumer adoption and
the policy for independent and grouped range probes belong to lower.

Stage `shared/design.lsrk` with `python3 oracle/vendor.py "$destination"`.
This also stages the grammar as a sibling and the published Folding
module. See the two tests for direct K consumers. Keep package
admission in lower, including its line-band and namespace checks.
Give Forma accepted application and package inputs in that order.
The K arena retains source ID, band, original grammar bytes, parent,
home, eligible aliases and every override handle. Read the name from
the params row and the value from the selected base or when row.
Pass the handle to Folding to retain independent outcomes.

### Contract lower package and override callback

Use [materialize.lsrk](shared/materialize.lsrk) after package admission.
`forma_materialize` appends a frozen `FormaDesign` to the caller's arena.
For each independent selection pass the original merged input, so no
probe inherits another probe's replacements. The appended record's
`params` and `tokens` are table handles for lower's `cl_design_probe`
when the same loan also holds the merged design. The complete record
is usable directly as well. Pass the resulting design index and the
same probe key to `forma_check_probe` in [probe.lsrk](shared/probe.lsrk).
The checker builds the parameter index, evaluates references, runs
the dial and icon checks and seals the reply in the existing result
arena. Give it lower's declarations and the vocabulary. It reads the
selected values directly from the materialized rows. A diagnostic
header has no corresponding `FormaFolding`. Read it using
`forma_folds_error`. The sample [K caller](shared/test_probe.lsrk)
checks two presentations of Card.gap and a refused third value.
`./shared/check.sh lower` additionally exercises lower's own calls.
Run `python3 oracle/vendor.py "$destination"` to stage the generated
checker sibling with the parser and shared sources.
See [EXPORTS.md](EXPORTS.md#design-package-and-override-materialization)
for byte offsets and lifetime rules.

### Contract CLI parse cache

Use the [Design and Folding loan](EXPORTS.md#design-and-folding) as
the value of `cli_cache_handle` for a design. Register the parsed
index and the source bytes once per source version. The immutable
digest can be read before the checker completes. Bind only the
selected fold from that design, and check the generation on every
read after a cache hit. Look up a parameter by its resolved token
name. For theme names and source diagnostics, walk materialized
frames and dereference their original handles in the Design loan.
Use `./shared/check.sh cli` to run the cache integration example.

### Contract CLI transfer providers

Use the [transfer journal](EXPORTS.md#dtcg-and-pen) with the same
generation arena as the cache. Use one revision and serial through
the export, import or re-import operation. The job carries the chosen
baseline into the result. A Pen reply needs the follow-up marks call
before publication, including the case with no marks. Do not claim a
whole importer or exporter row merely for moving the callback. The
stock examples still call the original provider bodies until those
groups land.

### Adoption of source groups

The three theme importers now share `FormaOrigins`. Astryx is the
first complete row at this boundary, 575 lines. The shadcn and
Tailwind checks now also cover the sheet and shadcn callbacks.
These two rows add 1,967 source lines at rung 3. Reuse the settlement directory directly for
ordered source groups and keep its loan alive across any check.

### shadcn and Tailwind

Use FormaSheet for both block readers. Do not reconstruct counts
after executing the commands. The shared literal and draft operations
own retries and early stopping. The packed theme axis supplies the
ownership name even without a new axis. See the tests beside each
module for exact-size loans and misses.

### DTCG reader

Use [the exchange tape](dtcg/NOTES.md) throughout token collection.
Resolve inherited references against the original root. Preserve
member order and work charges even for a parent whose keys are all
overridden. The CLI transfer keeps the same generation and baseline
until a complete import is available.

### DTCG file lists and modes

Use `forma_dtcg_read` for named sources. Decode the
[read packet](dtcg/NOTES.md#layers-and-mode-ownership) once for each
import. A layer may have several scopes and an axis may have several
original spellings. Keep the sorted spelling report separate from
the ordered modes. The root directory is the original source list,
so a relative reference never requires a filesystem callback.

### DTCG typed values and aliases

Give [each tuple](dtcg/NOTES.md#typed-values-and-tuple-resolution)
its own winner pairs and caches. Definitions and token names are
shared. A value's type follows the first typed path through an
alias chain, even when the referenced value cannot be imported.
A colour keeps both its spelling and its resolved text. The
planner uses the latter to break cycles across modes. A missing
name at a collision still allows resolution by path.
