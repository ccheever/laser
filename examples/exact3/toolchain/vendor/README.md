# K sources

Snapshots copied byte for byte from the Exact3 ports at 9a723f226.
Directories filesystem, grants (including its own transitive vendor tree),
trust and api map to ../filesystem, ../grants, ../trust and ./api relative
to the toolchain root. Base files are from ../base/snapshot/005. Keep
the modules independent. Only link what a group actually uses. The API
order is types, json, writer, names, schema, unicode, update, android_sdk,
core, release, cohort, toolchain. Keep this tree separate from api/ itself.
