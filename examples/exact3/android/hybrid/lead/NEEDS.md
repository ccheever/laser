# Requests for the Android hybrid lead

## One field ledger and two checks

Please keep this group's [coverage.csv](coverage.csv) as the only
ledger for `android/hybrid/src/fields.rs` and
`android/hybrid/tests/fields_1246.rs`. Both paths also appear in
the parent ledger at `9103dc16d5`. The latter calls the test file
untouched. This group now replays all six cases. From this directory,
the duplicate rows can be reproduced with

```sh
cut -d, -f1 ../coverage.csv coverage.csv | grep '^android/hybrid/' | sort | uniq -d
```

Please run the standalone field check alongside the joined adapter
check. The parent adapter needs the segmented calls and a matching
overflow profile. [HANDOFF.md](HANDOFF.md) identifies the affected
lines and commits. The group uses the existing record declarations,
delta colour rotation and scene byte writer. No new shared layout
is requested.

## Dependent required for rung 3

From the pinned Rust workspace, run

```sh
cargo tree --offline --locked --workspace -i exact-android --depth 1
```

The tree contains only exact-android. Its own tests exercise the
adapter, but there is no real dependent to supply the second required
suite. Please identify a real consumer if one becomes available.
Until then the maximum supported claim for both rows is rung 2.

## Scene lookup

Please request an ordered, typed FieldHints loan for each retained
scene revision from the scene owner. The existing projection copies
up to 4,096 rows per window and walks the scene again for each
requested node. K searches the projected rows by node ID. Sharing
one sorted loan per revision would eliminate repeated projection.
The eleven-word layout is in [README.md](README.md). This is a
performance improvement and does not block the current checks.
