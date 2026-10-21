# Field evolution

[observed] `./target/debug/laser test examples/field_evolution` passes four
checks of an editable nullable profile `bio`: JSON patch ingress, validation,
fake filesystem persistence, public projection, old-client compatibility,
and UI state. A bio is at most 80 Unicode scalars. Omission preserves it;
null clears it. Invalid input leaves persisted and public state unchanged.
Private notes are neither editable nor publicly selected.

[observed] The CLI test
`composition_examples_execute_all_their_tests_and_preserve_the_old_client`
constructs a pre-bio package by reversing exactly five declaration changes,
then executes the identical `legacy.lsr` in both packages. The old client's
name-only edit and exact response bytes are unchanged.

| Declaration changed | Purpose |
| --- | --- |
| `Profile` | Store `bio: Option<string>` |
| `PublicProfile` | Explicitly expose bio |
| `ProfileEdit` | Explicitly allow editing bio |
| `initial` | Initialize new profiles with no bio |
| `validate` | Enforce the bio length once |

[observed] Three type declarations meet the RFC's shape target, but **five
production declarations** change when functions are counted. Initialization
and field-specific validation are additional work. Tests for the new behavior
are also new; the old-client test is unchanged. `save`, `load`, `submit`,
`form`, `UiState`, `LegacyProfile`, and their schemas need no additional field
lists. This is counterevidence to a literal three-declaration total.

[inferred] Defaults and validation remain explicit application policy. This
example chooses versioned public projections so old clients do not receive
unknown fields. It does not migrate stored pre-bio JSON: a missing required
record field is still a schema error. Storage uses Pilot's fake filesystem;
UI state is an object model, not a rendered frontend. This is the generated
nominal arm only; no structural-record, TypeScript, native-speed, or agent
productivity comparison is claimed.
