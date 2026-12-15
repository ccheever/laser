# K sources

Implementation files copied byte for byte from the Exact3 ports at 2cd2451f3.
Directories filesystem, grants (including its own transitive vendor tree),
trust and api map to ../filesystem, ../grants, ../trust and ./api relative
to the toolchain root. Base files are from ../base/snapshot/006. Keep
the modules independent. Only link what a group actually uses. The API
order is types, json, writer, names, schema, unicode, update, android_sdk,
core, release, cohort, toolchain. Keep this tree separate from api/ itself.

The grants order file and its transitive text module now both use
snapshot 006 at the path published by grants.

The release verifier uses crypto/sha512.lsrk byte for byte from
../data/crypto at 3b5476346. oracle/source.py joins it with the
unchanged trust/field and trust/ed25519 in that order as trust_verify.
The group and aggregate evidence include the hash of that module.
