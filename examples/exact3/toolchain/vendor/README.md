# K sources

Implementation files copied byte for byte from the Exact3 ports at f871cbfb9.
Directories filesystem, grants (including its own transitive vendor tree),
trust and api map to ../filesystem, ../grants, ../trust and ./api relative
to the toolchain root. Base files are from ../base/snapshot/006. Keep
the modules independent. Only link what a group actually uses. The API
order is types, json, writer, names, schema, unicode, update, android_sdk,
core, release, cohort, toolchain. Keep this tree separate from api/ itself.

The grants order file refers to vendor/base/002/text by its historical
path. This transitive base dependency also uses snapshot 006 verbatim.
No grants implementation or order file was edited.
