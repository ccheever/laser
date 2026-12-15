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
