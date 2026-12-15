# Exact Studio

The board follows Exact3 LLP 1172.020 E2. The interface below is the
target. See coverage.csv for the evidence reached so far.

| Rust public item | K counterpart | State and lifetime |
|---|---|---|
| api (exact_studio_api) | vendor/studio/api, st_op and st_said schema | Clients lend typed operations and receive owned results. |
| Copy | Studio copy slot, studio_worker | Host holds the opaque trait object until K asks for Close or transfers it to the live slot. |
| Hosts | studio_call carrier and launch requests | Caller supplies opaque launcher callbacks. K chooses when to invoke each one. |
| Board | studio_new and private board storage | One board owns declaration order, scenarios, previews, bounds, revision, failures, generations, launch ids and pending workers. |
| Board::new | studio_new | Request a revision before publishing an empty board or returning the failure with its fix. App and scratch paths are opaque host handles. |
| Studio for Board, Studio::call | studio_call | One operation at a time. K chooses declaration, selection, input, edit, tick, read and deselection effects and publishes ordered results. |
| Drop for Board, Drop::drop | studio_call shutdown | Close live slots, drain refreshes, then remove scratch. A worker owns its copy until it closes or transfers it. |

K directs replay, matching work in release order against the first answering
fixture, and preview reads. The host executes requests for files, Contract
edits, launcher and copy calls, threads and channel operations. Stale work
releases its credit even when K discards its result. The current revision
and the entry generation both matter for publication. Storage is private
to the board and each worker. A trap invalidates the unpublished operation.

The intended primary timing comparison is repeated selection past the
live bound on a declared board. Alternate optimized builds, check the
entire result and record paired times and peak resident memory.

The first checkpoint replays twelve Rust launch observations with
`./check.sh`. The caller supplies RUST_TREE and the port environment.
