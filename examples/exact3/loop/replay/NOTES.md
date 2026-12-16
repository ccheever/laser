## For the lead

Remove the five replay placeholders from the top-level coverage.csv
when integrating this ledger. No change to types.lsrk requested.
The artifacts group needs to expose undeclared, Plan::key, check_key
and workspace_directory. Dispatch supplies Limits::for_all, commands_in
and commands_for. Policy supplies replay_bounds.

Stage shared/unit_catalog.lsrk and schedule/admission.lsrk as
unit_catalog.lsrk and schedule.lsrk. Replay also imports the unmodified
base JSON and digest modules. Copy replay/vendor/base/{pull,radix,json,digest}.lsrk
beside the shared base. Keep the snapshot's fields, number and text
definitions unique. Rewrite imports inside the copied modules to
base.lsrk when joining that module. The group check uses an independent
copy of all seven files from snapshot 007.

The combined check after 9103dc16d5 fails at
`AssertionError: ('inventory', 'rows in both ledgers')` before building
groups (oracle/combined.log). The lead should also remove placeholders
for the other groups that now have ledgers. Replay adopted
shared/tree_digest.lsrk. Its vendored digest is the same as process.
