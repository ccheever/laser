# SQLite fixture/oracle diary

Times below are observed UTC clock readings on 2026-10-21. This lane wrote
`fixtures.py` and this diary; generated databases and the manifest belong under
ignored `generated/fixtures/`. The coordinating lane owns integration and the
repository check.

- **07:12:51 UTC — context loaded.** Read root AGENTS, rules, scope fence, and
  the local style and llp-orient skills. Foundation contains no ratified LLPs.
  The relevant MoonBit research (LLP 0003.006) and SQLite workload proposal
  (LLP 0001.009) remain Draft; neither turns this probe into a Fire compiler or
  a complete SQLite implementation.
- **07:14:26 UTC — first implementation correction verified.** The generator
  creates eight valid fixtures through Python's standard-library SQLite and
  thirteen rejection fixtures. A review caught that the first bad-cell-offset
  mutation targeted a presumed primitive-table leaf; that table can instead
  have an interior root. Moved the mutation to a known one-row leaf and reran.
  The resulting 21 databases occupy 1,526,783 bytes. Python reports SQLite
  3.54.0. This is corpus size, not a speed or memory measurement.
- **07:15:04 UTC — independent checks completed.** Regenerating every file
  produced identical SHA-256 hashes for all 22 generated files, including the
  manifest. The valid SELECT oracle contains 1,843 rows. Every malformed
  fixture was independently rejected by SQLite integrity_check or SQLite
  SELECT through Python. The invalid-UTF-8 case passes container integrity but
  raises a text-decoding error when selected, so its rejection is an explicit
  reader policy rather than a claim that SQLite forbids such storage. Observed
  the valid empty database's header text encoding is zero; a reader must allow
  that empty-schema case.

- **07:16:46 UTC — integration protocol correction.** The first reader/harness
  comparison reported three mismatches because this lane serialized blob cells
  with a `value` property while the agreed TypeScript/core protocol uses `hex`.
  Corrected that property to `hex`; the lowercase bytes still come directly
  from SQLite-returned Python bytes. This changes the transport field name,
  with no change to the independently obtained expected blob contents. Reran
  generation and the hash comparison successfully across all 22 files. An ad
  hoc assertion initially miscounted the corpus as six blob cells; enumerating
  the fixtures gives five (two primitive, two overflow, one wide). The protocol
  check now verifies the shape of every actual blob cell instead of a hand
  count.

- **07:19:21 UTC — Unicode coverage gap identified by core review.** The initial
  source had literal `U0001f680` text in three fixtures, so the earlier astral
  coverage claim was wrong. Replaced each intended rocket with `chr(0x1F680)`
  and verified actual SQLite-derived text contains that code point in the
  primitives, overflow, and wide fixtures. Added positive- and negative-infinity
  fixtures: SQLite SELECT and typeof confirm both are REAL infinities; the
  finite JSON protocol deliberately reports unsupported. Regeneration now
  yields 23 fixtures (8 valid, 9 malformed, 6 unsupported), 1,497,087 database
  bytes, with identical hashes for all 24 generated files across two runs.

- **07:30:58 UTC — reproducible reference-probe correction.** Review identified
  that the earlier corruption cross-check existed only as an ad hoc command.
  The generator now retains each malformed fixture's SQLite version, check
  performed, text factory, status, diagnostics/error, and conclusion under
  manifest `reference`. All nine are probed independently with bytes text
  retrieval. SQLite integrity rejects eight; invalid UTF-8 passes integrity
  and bytes SELECT and fails only Python's default text decoding. The expected
  strict-reader UTF-8 rejection remains unchanged. A SELECT-only check is
  insufficient: overflow-cycle and bad-cell-offset queries succeed although
  integrity reports corruption; page-cycle reaches the explicit 10,000-row
  query bound while integrity rejects it. This supersedes any reading of the
  earlier wording as nine SQLite format rejections. All 24 generated files
  remain byte-identical across regeneration with these observations retained.

## Oracle boundary and lessons

[observed] `fixtures.py` obtains expected schema and values from SQLite
`SELECT` and `PRAGMA`, with `integrity_check` before accepting valid fixtures.
The small varint/page helpers locate corruption mutations only; they do not
produce expected records. The core reader never supplies expected values.

[observed] A physical record dump differs from SQL projection. An
`INTEGER PRIMARY KEY` alias is stored as NULL in its record, while SELECT
returns the rowid. The oracle detects the alias with `table_info` plus
`index_list`; the `INTEGER PRIMARY KEY DESC` exception has a real primary-key
index and preserves its stored integer. An explicit fixture checks both forms.
REAL-affinity projection may convert an integer storage value into a SQL real,
and ALTER TABLE defaults can manufacture trailing SQL columns absent from the
record. This corpus deliberately avoids those two projection differences.

[observed] Valid fixtures exercise empty schema/table, 512/4096/65536-byte
pages, interior table B-trees, all SQLite integer serial widths, signed 64-bit
integer and rowid extremes, negative nine-byte varint rowids, NULL, fractional
and large finite reals, empty/Unicode/astral/NUL text, empty/binary blobs,
overflow payloads, and schema entries for indexes, views and triggers.
Rejection fixtures cover UTF-16, WITHOUT ROWID, virtual FTS5 tables when the
host provides FTS5, a synthetic WAL header without a sidecar, truncated files,
positive/negative REAL infinity, magic corruption, bad cell offsets, invalid
child pages, table/overflow cycles,
reserved serial types, oversized payload declarations, and invalid UTF-8.

[inferred] Decimals encoded as strings are the simplest reviewable JSON
boundary for exact 64-bit values in the TypeScript harness. Hexadecimal blobs
also avoid binary/Unicode ambiguity at that boundary. This fixture work tests
format correctness and rejection behavior; it supplies no evidence about
MoonBit compile speed, ergonomics, runtime throughput, or Fire language design.

Run `python3 experiments/moonbit-sqlite/fixtures.py` from the repository root.
The manifest has `fixtures`, `notes`, and `skipped`; each fixture has a relative
`path` and either inline `expected` data or an `error` category (`malformed` or
`unsupported`). No timestamps or machine-specific paths enter generated data.
