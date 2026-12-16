# Inline expansion study

## Names

The primary workload for this first boundary is 100,000 owned UTF-8
strings from lifted("viewport", i), i from 0 through 99,999. Run eight
alternating paired samples and retain all elapsed nanoseconds and byte
totals. Both drivers materialize and drop each String. K borrows a
zeroed buffer with eleven spare bytes. Include the generated binding
and Rust output validation. The allocation sizes and host conversions
differ, so these samples describe the boundary and cannot establish
shipping parity. Timing does not gate further work.
