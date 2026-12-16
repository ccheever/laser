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
