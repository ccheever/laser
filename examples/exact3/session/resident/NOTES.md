## For the lead

Keep the 49 record layouts unchanged. Include resident in the
oracle/suite.py cases branch that calls oracle/render.py replay with no
arguments. Add resident after waits to the linked group list. Its ten
production files are ordered in sources.order. The cross-group import
of ses_presented resolves to waits/condition.lsrk. Base 007 supplies
checksum, number and text. The standalone Rust bridge also includes the
unchanged api/checkpoint.lsrk to parse raw ids. The combined actor
accepts already parsed counts from the API.

The actor is partial. At aa4e82d684 the history and selection providers
join successfully. repro/history.lsrk selects a real journal rank with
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
- The engine needs to supply canonical input bytes, typed release
  equality and a live candidate handle through replay. The candidate
  must stay separate until the engine, URL, releases and edit validate.
  A failed swap cannot release the old payloads. The current K state
  machine accepts those results through explicit inputs.

See BLOCKERS.md for the Rust consumers and remaining fixture failures.


The linked adapter has replaced the five BTreeSet ticket fields and both
BTreeMap ticket indices. Callers must use SesResidentIndex for membership,
rank, erasure and retention. Its zero slot means absent. Release each
nonzero dropped slot once, after the corresponding retained loan ends.
Use SesResidentMountKey with the original byte and component loans.
A mount row returned by index is a representative of an equal-key class.

Please supply a reusable engine factory registry keyed by session,
generation and operation with a new candidate result for every replay.
SesModuleFactory transfers a module worker once and SesCarrying starts
a carrier. Neither owns State<E>'s repeatable make closure or the live
and staged E::Capability, Seen, Event and Reply values. The registry
must retain an old generation through failed replay, dispose of the
failed candidate, and lend the canonical bytes and typed equality
results to the journal owner. For Post(Event) return a SesCompletion
matching the original session, epoch and serial, with a payload loan
for the typed verdict before Run. The host can execute the registered
call. Policy belongs in K.
