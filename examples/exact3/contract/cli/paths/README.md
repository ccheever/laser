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
requires Unix. The group has no separate browser target.

K validates segments, normalizes paths, selects canonicalization requests,
scrubs root names, and folds the lexical paths used by watchers. The read
state machine takes immutable path and credit inputs. State word 4 is
the resulting charge, even on a failed text conversion. The walk owns
the depth stack, visited and emitted counts, truncation, prefix restoration
and heap sort over stored byte ranges. The host retains directory handles
and name batches until K asks to close them. All other scratch loans are
private to a call and discarded on return. The adapter still calls the
Rust exact-filesystem dependency and converts results into the original
Rust representations. This remains a partial port of workspace_policy.rs.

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
The remaining file discovery and manifest callers still use Rust.

The combined crate check builds each group separately and runs one
stock and one adapted suite against all linked groups. A standalone
paths/check.sh installs only paths. Both modes use the same test runner
and place the test executable inside the scratch checkout.
