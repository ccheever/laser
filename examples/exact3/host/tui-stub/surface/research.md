# Surface group findings

The signature probe compiles both unchanged Contract strings from
tui_integration.rs and borrows the resulting source and parameter
tables. Rust supplies all matching names, missing names, prefixes,
a NUL suffix and a non-ASCII miss. The first differential matched
17 lookups. The combined check passed 53 tests per arm and Wasm and
31 explicit faults failed. The linkage audit saw the runtime lookup.
Plan storage and the VM remain live in the Rust reference.

The first sample refused 38/40. A change from end<start to end<=start
excluded an empty name. Disabling name validation had been masked by a
second malformed record in the refusal test. The tests now check empty
names and isolate the invalid UTF-8 row.

The second signature sample refused all 40. The VM supplied 45 frame
results and exact errors, plus 22 mount decisions. The default profile
and terminal library were exercised on native Linux. K handles dimensions,
mount filtering, option defaults, error order and output fields. Pixel
formats, raster modes, scale fit and frame size checks come unchanged
from host/terminal with base 006 codec and radix helpers. An isolated
compile without the base dependencies reported LSR0102 for base_find,
base_padded and base_encode64. The first combined run after adding frame
mutations printed `ValueError: too many values to unpack (expected 1)`
because a label mask test occurred in two modules. Each mutation now
names its module. The rerun matched a million generated inputs each for
source names and the three option types. All 60 tests passed per arm
and Wasm. Four of 40 frame mutations were equivalent unsigned saturation
or output checks. Rust still drives the surface effects and VM objects.
The installed K pin changed during development. The next combined run
will refresh the archive and evidence.
