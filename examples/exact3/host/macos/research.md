# macOS host port study

## Executable names

The workload is the literal slugs harvested from defaults_for calls in the
reference sources and tests plus seeded ASCII, Unicode and fallback cases.
A Rust binary links the unmodified crate for the committed vectors. For
timing and the million generated strings, bench.py extracts the same
executable_name method verbatim into a one-field carrier and builds it
with rustc -O. Only this method runs inside the measured Rust loop.
K validates UTF-8 using unmodified base snapshot 006 text.lsrk, filters
bytes into a caller loan and returns the required count. The binding
allocates initialized storage, truncates and checks the result as UTF-8.
A short loan may contain unpublished bytes. No retry is needed at the
tested upper bound of max(name length, 8).

[Six raw pairs](bench.json) alternate process order. 470,000 calls per
sample emitted 3,595,000 bytes. Median Rust and K times were 27.43 ms and
35.16 ms. Median process peak RSS was 2,899,968 and 2,859,008 bytes.
That includes runtime and fixture storage. It cannot isolate allocations.
K was slower in this run. The samples are noisy, lack a same-language
control and do not measure a complete build. Keep the shipping path.

The test SDK is selected from the local package receipt only for Laser
when present. The first test link failed with the macOS 27 SDK. See the
lane blocker log for the diagnostic. No other lane files were modified.

All 94 name vectors from the linked crate and one malformed input passed
on all three arms. The committed two mutations changed results for nine
and six cases. The separate seeded sweep in oracle/config-mutations.tsv
rejected 40/40. The first rustc invocation reported E0463 because retaining
one artifact per crate name dropped alternate versions from the search
path. Keep every dependency directory in Cargo's artifact stream.
