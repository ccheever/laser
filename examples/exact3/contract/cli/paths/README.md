# Workspace paths

## SDK discovery

The K state machine in root.lsrk owns checkout precedence, Unix absolute
paths, ancestor iteration, exact marker paths, fallback selection,
publication and both errors. Each call supplies a completion bit and
retains the raw bytes returned by previous host operations. Start with
five zero u32 words. The caller lends a candidate path and output area.
K requests larger loans with -1 before changing state. On -2 discard
the request. The word at index 2 delimits the output. A terminal step
cannot be resumed.

| Request | Host operation |
|---|---|
| 1 | Get EXACT_ROOT |
| 2 | Get current directory |
| 3, 7, 8 | Stat the specified marker as a file |
| 4 | Get CARGO_MANIFEST_DIR |
| 5 | Get current executable |
| 6 | Canonicalize executable |
| 9 | Publish selected raw Unix bytes once |
| 10 | Return K's UTF-8 refusal |

The host supplies the immutable fallback constant and a process lifetime
OnceLock for atomic publication. K chooses which loan sdk_root exposes.
The lookup is synchronous and has no cancellation primitive. Neither the
Unix path nor the environment value must be UTF-8. K decodes lossily only
when displaying a rejected name.

The deterministic oracle in oracle/prepare.py instruments the pinned
root.rs at the host calls and publication. It retains std::path::absolute
and the original Rust search and refusal logic. The recorded transcripts
in oracle/root.tsv include every marker path in order. Relative paths also
use the host cwd in the generated comparison. The adapter control compares
the real Rust crate and real host calls including a second publication.

## Workspace policy

Run ./check.sh from this directory in the same environment as the
crate check. Build products and raw logs go to the cli-paths subdirectory
of CARGO_TARGET_DIR. The harness regenerates the committed transcripts,
verifies the K modules with Lean, replays in all three K builds, and
compares native adapters with the pinned Rust modules. The CLI itself
requires Unix. The portable K replay suites also run as wasm32
exports under Node. Each suite uses the same generated input as the
native test and the driver checks every export and the total count.
Filesystem effects and the Rust comparison still run on the host.

K validates segments, normalizes paths, selects canonicalization requests,
scrubs root names, and folds the lexical paths used by watchers. The read
state machine takes immutable path and credit inputs. State word 4 is
the resulting charge, even on a failed text conversion. For a successful new workspace
the canonical directory must have opened before state words 3 and 6
publish the file and total limits. The driver uses policy_config.lsrk
and active_policy.lsrk from shared for setup and budget consumption.
K selects a captured or on-disk diagnostic input from an explicit
presence bit. Empty captures take the same containment and credit
checks as other captures. The K traversal owns depth, visited and
emitted counts, truncation, prefix restoration and heap sort over
stored byte ranges. The filesystem owner's
[Directory module](../vendor/filesystem/shared/fs_directory.lsrk) owns
descriptor transfers, the packed name batches and the request tickets.
The adapter passes the already opened root as the first completion.
Each child borrows only the suffix beyond its parent's name table.
K selects a single file name by index. Closing a directory consumes
its ticket even on error.

The Linux host adapter uses the owner's original effect and completion
log, with a relative include for generated bindings. The additional
[walk driver](oracle/adapter/directory/walk.rs) supplies resizable
backing and executes the requested calls. The reference keeps Rust
Directory. The live comparison requires a nonempty trace. It also
challenges both the diagnostic source and traversal calls by skipping
them, then substituting their results in a separate run.

The virtual host tests replay a scripted Directory in each arm. The
separate live check compares the actual dependency on disk. It covers
symlinks, absent parents and leaves, ordered output, non-UTF-8 data,
individual and cumulative limits and error text. Early returns are injected
only in oracle copies. Neither the integration adapter nor the pinned
source has a runtime bypass option.

## Package exports

The base 006 pull reader and unquote function build a preorder table of
nodes. K checks the final event, resolves escaped and duplicate names,
chooses direct subpath keys or nested contract and default conditions,
and constructs exact syntax errors with line and column. The raw entry
accepts one complete JSON document. The other entry accepts an existing
Value as flat nodes. The adapter carries every member through the ABI
and returns the original string by index when the public result borrows
it. This part of resolve.rs takes a previously parsed Value as input.
The raw package reader, workspace matcher, dependency lookup and
design discovery consume bytes in K. No serde reader, derive or glob
library is part of the resolution adapter.

## Import resolution

The public resolve, resolve_within and resolve_view families enter
cli_specifier. It routes built-ins, app-local modules, relative files
and packages. cli_source selects an origin's directory or source
provider. cli_module_path builds the schema and pinned paths. For
relative files cli_relative publishes two watcher spellings when
appropriate, requests canonicalization and consults overlays only
after an eligible missing file. Its five words hold the step, message
length, two retained path lengths and refusal index.

cli_package owns workspace membership, the nearest declared version,
override eligibility, pinned selection, boundary checks, watch order,
export resolution and error formatting. Start with 32 zero words,
except words 7 and 8 from cli_specifier's two path offsets. For
member_declares supply the name length for both. The caller retains
the unmodified loans across requests and may grow them on -1. Bytes
below state[3] in the arena retain the boundary, declaration and
manifest fields indexed by pairs in words 20 through 31. Append-only
ranges expire together when the host copies the final response.

| Request | Host operation |
|---|---|
| 1 | Read under the given root using the active policy |
| 2 | Canonicalize the requested path |
| 3, 4 | Test for a file or symlink |
| 5 | Read UTF-8 text without a boundary |
| 6, 7 | Publish a watcher or unreadable export |
| 8, 9 | Return pinned or installed origin and key |
| 10, 11 | Return false or true from member_declares |

The ABI is synchronous. K returns -10 minus the public error length
and a refusal index. The host converts that index to a static Rust
identifier, performs OS and external crate requests, and marshals
existing values. The missing-file helper uses K and the local module
service uses the published K port with its own Rust result adapter.
The fixture test measures paths, watcher order, credit and messages
on disk. resolution.tsv carries the Rust decisions and scripted OS
completions used by all three K test modes. The separate generated
comparison checks each host request, including requests on failures.


The combined crate check builds each group separately and runs one
stock and one adapted suite against all linked groups. A standalone
paths/check.sh installs only paths. Both modes use the same test runner
and place the test executable inside the scratch checkout.

## Dependency boundaries

shared/missing_key.lsrk calls cli_cx_key_step in session/cx_keys.lsrk.
The driver stages the shared implementation as missing.lsrk. The
older paths/missing.lsrk is only an independent comparison for the
session group's path_join until that group retires the comparison.
The original Unix path, canonical parent and state belong
to one lookup. K requests a symlink-aware stat, canonicalizes only
the parent of an absent leaf with a name, verifies the directory and
publishes the key. An unpublished key is discarded. The mock changes
only OS replies to the pinned private Rust function. Real resolution
uses the same K and live requests.

For a virtual file, overlay_lookup.lsrk borrows the ordered path bytes
and end offsets. It interns the keys in K, retains the original text
ordinal and calls cli_resolve_held from shared/resolve_inputs.lsrk.
The component walk preserves an initial relative dot and parent
segments. The session, overlay and active-policy records come from
the frozen shared types and shared/{context,overlays,resolve_inputs}.
The adapter no longer answers membership with BTreeMap::contains_key.

oracle/local_schema.py joins the published module schema with the
current vendored base and syntax inputs. The resolver's two schema
calls share the owner's Workspace::read lease. inputs returns only
the ordered path loans. declaration passes the retained K bytes
directly to ms_declaration. The materialized ModuleSchema used by
other schema clients is absent on both resolver paths. A separate
Cargo graph isolates cli_local_schema from the original library.

For local modules, cli_local_module publishes app.json before asking
the schema owner for inputs. Return its success bit and input count
to the pending turn. A watcher request lends a single input ordinal.
K advances the cursor, selects the final path or failure and rejects
a second resume. For pinned declarations, cli_registry_path receives
the SDK canonicalization result and chooses the published root.
cli_builtin_read_error supplies the refusal bytes for a file read
on a built-in module. The original crate remains the
reference. Rust source and all generated bindings stay in scratch
for the overlay. The published adapter itself is vendored unchanged.

The SDK harness reads each build call in tests/it/sdk_root.rs and
preserves the absence of both environment variables, any explicit
checkout override and the distinction between an executable inside
the tree and one copied out. It substitutes stable directory names
for the test process and scratch checkout. Every lookup and refusal
is recorded from Rust and replayed in K. The full suite separately
runs both original tests against the installed executable.

## Asset test inputs

The harness runs every test body from tests/it/asset_paths.rs, including
the Cargo watcher subprocess. In scratch it redirects the public calls
through a recorder and adjusts the relative include paths. The original
library still produces the answers. Each of the 29 calls records the
complete source and file bytes or the source-only loan. Each filesystem
input also runs through the reference WorkspacePolicy. The temporary root
becomes /w and every path below it retains its spelling.

The recorder borrows the pinned syntax parser and literal iterator to
capture ordered, inlined visits. For the one two-file input it supplies
the single imported Logo component to that iterator. It records the
reference SVG parser's replies separately from the CLI's actual errors
and warnings. K replays the reads, byte limits, target names, repeated
source suppression, folder checks, raster recognition, SVG diagnostic
severity and messages, normalized watch paths and graph membership.
The source-only call uses captured text and skips folder checks.

The asset provider joins whole functions from the lower, plan and
svg-file snapshots. It uses the same indentation convention as the
lower owner. The plan path predicate shares the base text unit for its
no_alloc proof. After both targets run the harness restores the base
unit before sampling the production modules. This replay covers the
path decisions. The full parser, SVG document construction, inlining,
compilation and Cargo output formatting still run in Rust.

## Built-in source lifetime

builtins.lsrk holds the full text of the two Contract library modules
at the pin. The build consumes these committed bytes directly. After
cli_specifier chooses an ordinal, cli_builtin_bytes returns the
negative required length for a short buffer and the copied length
on success. Invalid ordinals return zero. Neither failure writes.
The Rust signature lends static text. One OnceLock per ordinal
retains the UTF-8 conversion of the K result for that lifetime.
The test generator reads the original library files independently
and challenges every payload byte, retry, end sentinel and invalid
ordinal on both targets.

The transcript lives in oracle/asset/assets.tsv. It is local to the
standalone asset replay and is checked afresh on every run. No other
module consumes its rows. Shared transcripts in the parent directory
still participate in every production mutation sample.
