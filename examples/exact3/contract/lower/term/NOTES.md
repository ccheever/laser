## For the lead

Use the shared declarations once. Concatenate group K sources in the
order in oracle/join.py. No shared type changes requested.

The joined prefix also needs vendor/plan/types.lsrk, vendor/plan/reader.lsrk,
vendor/plan/code/layout.lsrk and vendor/plan/code/decode.lsrk, in order,
after base. The evaluator uses plan_bytecode_decode from that snapshot.

The four extra prefix files are listed relative to vendor/base in
base.txt so groups.py can pick up the existing Plan snapshot once.
Do not repeat those four files in the group body.

The projection and frame protocol are in README.md. A producer with an
admitted plan can use the same projection in K. Scratch offsets are local
to a single analysis. Pass seed 0 in production.

At aa03d03c8 the lead assembly accepted the group's manifest and all
names. The combined check reported eight diagnostics in locales/intersect,
assets/bundled, assets/sounds and sources/root_names. Their join needs
base_float, plan_is_portable_asset_path, sha256_digest and base_map_bytes.
The remaining diagnostics involve at and 8589934592. No type change for
termination. The independent term prefix builds with the Plan decoder.

A scratch reproduction at d2870c951 passed `laser check` with zero
diagnostics. Prepend the following four existing modules to the 61
files returned by oracle/groups.py assemble(), using joined(path)
and expandtabs(2) on each.

1. vendor/base/number.lsrk
2. vendor/base/table.lsrk
3. vendor/base/digest.lsrk
4. vendor/plan/semantics/paths.lsrk

The last calls Plan helpers that the common assembly already includes.
These four dependencies belong to the consuming groups, so the term
manifest contains only its Plan requirements.

The same scratch source also passed `laser verify joined.lsrk --lean`
(2,937 of 5,481 sites certified, 2,544 residual) and `laser build
joined.lsrk --release --lean --static-lib libjoined.a --emit-abi
joined-abi` with the 378c10b8 compiler.
