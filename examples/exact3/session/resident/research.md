# Resident journal experiment

The first workload continues the session FNV-1a digest across 10,000
calls on the same 4,096 bytes. One untimed comparison warms both paths.
Seven pairs alternate first runner, compare final values and keep raw
nanoseconds. The input is a single stack array. Neither loop asks for
heap allocation. The Rust function is copied verbatim from session/src/lib.rs
in scratch and optimized at level 3. K uses the generated Rust binding
and a release archive. Timings include this boundary. The measurement
excludes formatting, journal storage and engine work. It cannot establish
end-to-end parity.

The resident uses the FNV routine from base snapshot 007 and supplies
the session-specific zero seed rule. The mount constructor reserves a
nonzero key-vector handle even for an empty vector. An unrepresentable
ordinal or use returns an absent row. The adapter checks that result
before publishing the Rust key. Rust retains its strings.

## Books and presentation

The Rust harness reuses reissue with eight and 64 requests. It renames
opaque generations to distinct small numbers and records archive hits,
errors and lookup counts. K tests cover the verdict and whether a holder
comparison and an archive lookup are required. Rust's unmodified counters
continue to check actual lookup multiplicity in the integrated run.
A separate hostless fixture captures full presentation text, missed
conditions and how many between-turn operations were recorded.

K keeps releases sorted by ticket. It reserves queue and release rows
before inserting either. Removal of an outstanding ticket leaves its
release available to history. The test driver forces a one-row drain to
check retry order and saved-call transfer. These are K-owned transitions
over lent row storage. The integrated Rust Books still supplies typed
capabilities and the actual collections to history and selection.
The archived holder search remains with the archive provider. The
standalone build imports the unchanged waits condition file, adding its
base_validate import in scratch. The session build resolves waits in the
joined graph. Number, text, fields and checksum come from base 007.

The initial scene replay attempted a row slice window, which K rejected.
Passing the two live lengths separately also made it possible to test
out-of-range prefixes and refusal before the first store.

## Checkpoint search

The actor keeps a physical turn count and a distinct count of movements.
The between-turn fold consumes length-delimited canonical Debug images
and skips resets. A search continuation enumerates possible prefixes,
including all equal moved counts in chronological order and the latest
presentation first. Selection checks each offered prefix in its own
history. Rust still supplies Debug encoding and typed selection history.
The current adapter builds dense rows and a byte tape per checkpoint.
No timing comparison of that allocation-heavy projection is available.
