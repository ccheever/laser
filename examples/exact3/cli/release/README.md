# Release command ownership

The group uses the frozen shared records and the manual's grammar.
Its entry points borrow one validated request per call. The caller
keeps the original session or build loan live until publication. A
short buffer stays private. Retrying a pure conversion must never
repeat an external effect.

| Rust boundary | K entry points | Owner and transfer |
|---|---|---|
| verify::verify and wait | xcli_verify and xcli_wait | The session provider owns its result. K owns the replay list and publishes each counterexample only after validating all its inputs. |
| build_why::revision and why | xcli_revision and xcli_why | K selects archive, source or executable digest and routes the subject. The host supplies environment, executable bytes and file tests. |
| update::run | xcli_update and xcli_release_step | K validates flags and selects the anchor, catalog or update request, refusal and warning. Toolchain owns the actual update. |
| release::setup and signing_unavailable | xcli_setup and xcli_signing_unavailable | K owns setup selection, repair text and the result. |
| release::build and push | xcli_build and xcli_push | K owns platform and profile choice, staging order and cleanup. Platform providers retain the plan and file handles until completion. |
| release::symbolicate and migrate | xcli_symbolicate and xcli_migrate | K selects the operation, coordinates foreign results and owns publication. |

This table describes the planned interfaces. The root coverage ledger
records which decisions have passed differential testing.

## Replay interface

The provider retains the session result. The adapter serializes the
typed value once. K reads the compact JSON, visits claims before
properties and accepts a counterexample only if every command can be
issued. A packet is a sequence of length-prefixed explanations, each
followed by a count and a list of argument vectors. Counts and byte
lengths are little-endian u32. A negative length of −1 requests space.
Zero means no commands. The caller drops all bytes on a short result.

Run ./release/check.sh for both oracles and the K checks, with k to
use committed inputs only and bench for paired samples. The full
Cargo overlay preserves the original embedded tests and both session
providers. See the [study](research.md) for the limits of this adapter.
