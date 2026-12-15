# Response to the model audit

The audit correctly refuted the previous six-file completion claim.
The working baseline after merging the coordinator branch was 4c2a6677.
The audit regressions came first in 24313e60. The old Wasm object
returned status 48 on all twelve valid JSON cases, 49 on the last ticket
and 44 on both session wrap cases. The old native adapter returned
Accepted for Timer to Durable and for both Timer and Subscription
crossings where the reference returned UnknownCapability.

## Changes and checks

| Finding | Change | Evidence |
|---|---|---|
| F1 JSON compatibility | K accepts positional structs, skips syntactically valid extension values with an explicit stack, and reads unit variants as strings or single-entry maps with null. Known fields still reject duplicates. | oracle/json.rs includes all twelve accepted forms, nested extensions, numeric limits, malformed extensions, escapes, missing and duplicate fields. K emits the reference bytes or status 48 for refusal. |
| F2 Rust serde | The integrated workspace removes the six derives and both serde dependencies. The bridge passes typed paths to K to quote, hash, compare and decode. The generic Serialize and Deserialize contracts remain outside K. | The integrated Cargo.lock contains only the model, explorer and K bindings. prepare.py checks for residual serde references. The 361 identity and JSON comparisons are differential evidence. The protocol row is partial at rung 3 for the integrated subset only. |
| F3 capability identity | K receives the ticket, session, generation, owner and kind. It checks the presented identity in door order before spending an issued reply. K also selects foreign delivery records. | oracle/cap.rs runs unchanged against Rust and the integrated model. Eight comparisons include verdict, full observation and complete records. Wasm also checks the original Timer to Durable crossing for unchanged observation. |
| F4 general app | app.lsrk defines the app helpers. The join accepts an independent provider for selection, setup, initial state, durable keys, laws and proposals. State keys and recovery use the provider's keys. Writes and intents accept source spans and intents accept ordering keys. | oracle/echo.sh builds with oracle/echo.lsrk in place of fixtures.lsrk. The provider needs no engine edits. Eight trace and checkpoint results from the independent Rust Echo app match on all three arms and Wasm. See README.md for the contract. Rust integration still binds Model of Fixture. |
| F5 ownership | model_session retains the model in a K-managed live region. It stages one transaction, commits on success, and invalidates the session on consumption or close. The Rust adapter stores the opaque region and a test-only fault selector. It has no command log or observation cache. K issues and looks up capabilities. | oracle/loans.lsrk exercises use before open, double open, failed publication, retry, sequential writes, bad input, failed consumption, use after consumption and invalid press mode. Wasm compares 218 live sessions over 2,459 individual steps to the reference snapshots and traces. |
| F6 explorer | Rust exact-explore remains the driver and K supplies the subject and canonical search key. No explorer source lines count toward this port. | The two implementations reach 7,589 states over 45,652 transitions at depth three. Ten seeded 80-step walks run twice. The search keys use distinct byte encodings. Equal counts are finite evidence only. |
| F7 surviving edits | The oracle adds the witnesses below. The mutation runner now builds all twelve audit edits and three extra edits covering the new paths. | oracle/mutate.py requires each changed source to build with Lean and fail a Wasm comparison. Errors building the mutant or a Wasm trap fail the runner. The separate verdict mutation and 48 integrated fault cases remain. |
| F8 reproducibility | check.sh locates its own directory and uses the supplied trees, tools, target and cache. It hashes 27 reference inputs against the pinned manifest and records compiler and checker digests. The model object supplies the production entry points. The separate bridge exposes only model_encode. Only an explicitly selected Rust test fault dispatches to model_fault_session. | The standalone native and Wasm builds used a git archive with no Rust source supplied. The full run used the relocated archive, a fresh target and cache, and no lane variables. Both pins, tool hashes, Lean results, commands and counts are in evidence.json. The compiler revision comes from the pin file. The binary has no revision query. |
| F9 identity exhaustion | Plain restore uses the session's own saved durable state. K uses release wrapping for the namespace and ticket increments. Validation of external images still rejects a maximum session and zero next counters. | oracle/harvest.py adds the three top-of-range schedules. oracle/codec.rs checks the external counter boundary independently. Callers must still reserve distinct namespaces. |

## Mutation witnesses

| Edits | Inputs that distinguish them |
|---|---|
| A, D, G, J | Existing full queue, signed addition, inactive ancestor and source span vectors |
| B | Restore subscription slot 1 to −922337203685477581, issue work and deliver sequence 0 with value 0. The adjacent in-range value is also tested. |
| C | Decode an empty durable world with next ticket 0 and next operation 1. |
| E | Create three owners, adopt a checkpoint, then create visit 7. The first new owner has id 1. |
| F | MutationRefetch setup, two posted calls and Boot action 2. Inspect the second waited drain's request issue turn. |
| H, I, L | A leading zero in parent_instance, a duplicated file field and the unsupported reverse-solidus x41 string escape |
| K | Restore held send 5 and read 7. A longer case includes a second send 5 and reads on 5, 7 and 65535. |

The adapter still marshals typed Rust values into temporary K row layouts
for text output. Those layouts cross a trusted test boundary. They do
not carry the live engine between calls. Neither the typed marshaller
nor the Rust explorer is counted as library K. Only the coordinator can
award independent review credit.
