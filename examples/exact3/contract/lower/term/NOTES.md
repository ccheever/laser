## For the lead

Use the shared declarations once. Concatenate group K sources in the
order in oracle/join.py. No shared type changes requested.

The joined prefix also needs vendor/plan/types.lsrk, vendor/plan/reader.lsrk,
vendor/plan/code/layout.lsrk and vendor/plan/code/decode.lsrk, in order,
after base. The evaluator uses plan_bytecode_decode from that snapshot.

The four extra prefix files are listed relative to vendor/base in
base.txt so groups.py can pick up the existing Plan snapshot once.
Do not repeat those four files in the group body.
