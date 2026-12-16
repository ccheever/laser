## For the lead

The resident adapter now uses shared/engine_registry.lsrk and the
lead's registry_join.lsrk at integration 9103dc16d5. Keep the import
beside types.lsrk. The 11 local implementation files in sources.order
include registry.lsrk. All 49 public layouts are unchanged.

The registry supplies repeatable make requests, receipts, paired
comparison loans, a single publication decision, disposal and Post
verdict loans. The host uses one private session ID per State,
factory slot 1, alternating engine slots 1 and 2 and one synchronous
event and verdict loan. The generation and attempt serial have no
shadow Rust counters.

For complete State ownership the engine provider still needs to expose
the captured application and CompileSession as typed factory inputs,
return a candidate or the original diagnostic, and expose per-engine
loans for E::Capability, Turn, Seen, Event and Reply. Supply canonical
Entry and Between bytes plus the equality results for the portions
of Turn and Seen outside the URL and body loans. A loan must remain
valid until comparison ends. Release all engine-owned payloads before
the retired engine's drop receipt. State termination also needs a
release operation for the remaining live engine and registered
factory. The present op 49 covers only a retired engine. Post grants
one verdict handle. Its typed value and effect remain in CoreEngine.

The actor is partial. The resident assembly includes the history and
selection providers. repro/history.lsrk selects a real journal rank with
ses_record after a reset and checks the arrival. repro/selection.lsrk
uses ses_select_history and ses_select_includes on successive resident
candidates. The standalone adapter still needs the following joins to
replace the private Rust fields.

- Have history read only the committed prefix of SesResidentTurn and
  SesResidentCall, and the corresponding release and mount loans. Keep
  release retirement, admitted replies and saved-call transfer with
  resident. Route ses_record, ses_why, ses_between_call and
  ses_test_delivery through this owner.
- Have selection supply prefix membership and the full identity for
  each (n, cursor, selected) returned by ses_resident_locate. Use its
  continuation after a miss. Wire ses_select_history, ses_state_style
  and ses_studio to epoch-scoped selection, edit and board pools.
See BLOCKERS.md for the Rust consumers and remaining fixture failures.


The linked adapter has replaced the five BTreeSet ticket fields and both
BTreeMap ticket indices. Callers must use SesResidentIndex for membership,
rank, erasure and retention. Its zero slot means absent. Release each
nonzero dropped slot once, after the corresponding retained loan ends.
Use SesResidentMountKey with the original byte and component loans.
A mount row returned by index is a representative of an equal-key class.

The current 16-group assembly stops in checks because its vendored
Contract members/test_steps.lsrk differs from the published file.
Editing also needs updated Forma packet, roles, declarations and the
diagnostic helpers from wide.lsrk. Please reconcile SesHostOffer and
ses_host_link in hosting and host_edits, deduplicate the shared CLI
and host declarations, and agree on the ses_host_argument and
ses_under_root signatures. See BLOCKERS.md for the scratch attempts.
