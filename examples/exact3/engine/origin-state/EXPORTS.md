# Origin state K exports

| Rust API | Consumer | Vendor unchanged | Example |
|---|---|---|---|
| `time::Launch`, `time::Place`, `time::WallTime` | `semantics/difftest` launch, script and oracle | [shared/launch.lsrk](shared/launch.lsrk) | [shared/launch_tests.lsrk](shared/launch_tests.lsrk) |

## Launch v1

Copy just `shared/launch.lsrk`. It has no imports. The public record names,
field order, widths and operation signatures in this file are fixed.
The example imports this same file as a sibling. Import each record type
you name directly from the file. Laser rejects unused imports.

```text
from "launch.lsrk" import OsLaunchText, OsWallTime, OsLaunchPlace, OsLaunch, os_launch_none, os_resolved_launch, os_launch_zone

pub fn test_fixed_zone() -> u32:
	var bytes:FixedArray[u8,69]=fixed_new()
	var launch=os_launch_none()
	if not os_resolved_launch(epoch:f64_to_bits(1234.0),offset:0,zone:b"UTC",edit text:bytes.as_mut_slice(),at:0,edit launch:): return 1
	if launch.has_time!=1 or launch.has_place!=1: return 2
	let zone=os_launch_zone(launch)
	if zone.len!=3 or not bytes.as_slice().eq_at(zone.start,b"UTC"): return 3
	return 0
```

| Public record | Fields in declaration order |
|---|---|
| `OsLaunchText` | `start:u32`, `len:u32` in bytes |
| `OsWallTime` | `epoch_bits:u64`, `offset_bits:u64` |
| `OsLaunchPlace` | `locale:OsLaunchText`, `time_zone:OsLaunchText`, `seed_bits:u64`, `format_locale:OsLaunchText` |
| `OsLaunch` | `has_time:u8`, `time:OsWallTime`, `has_place:u8`, `place:OsLaunchPlace`, `has_clock:u8`, `clock_bits:u64`, `has_window_name:u8`, `window_name:OsLaunchText`, `rooted:u8` |

All numeric facts use f64 bits, including signed zero. Epoch is Unix
milliseconds at local clock zero. Offset is minutes east of UTC. Flags
are 0 or 1. `OsLaunchPlace` is named separately from the private fold
search result `OsPlace`. Rows can be stored in a caller's `Arena[OsLaunch]`
and indexed by script and oracle handles. The caller retains the text
store while any row refers to it.

## Construction and lookup

- `os_launch_none()` returns the all-absent launch. Use this when
  difftest has neither epoch nor zone. An explicitly supplied zero
  epoch is distinct from absence.
- `os_resolved_launch(epoch, offset, zone, edit text, at, edit launch)`
  takes the resolved millisecond and offset bits and the exact zone bytes.
  It supplies the Rust place defaults of `en-US`, seed zero and empty
  format locale. Pass `UTC` when the request omitted its zone. The
  caller owns Date and Intl resolution, caching and host errors.
- `os_fixed_launch(has_time, epoch, offset, has_place, locale, zone, format, seed, edit text, at, edit launch)`
  takes two independent presence booleans. It applies the same filters as
  Rust `launching_with`. Missing or invalid facts are omitted independently.
  Clock and window name are absent and rooted is zero.
- For explicit validation before filtering, `os_wall(epoch, offset)` and
  `os_place(locale, zone, format, seed)` return booleans. The latter checks
  the host field syntax and seed range. The host resolves zone names.
- Both writers return false on an invalid cursor or insufficient storage,
  preserving bytes and row. On success they replace the row and, for an
  admitted place, write the three byte strings consecutively starting at
  `at` with no terminators. Reserve at most 192 bytes (69 for the resolved
  form). Advance to `launch.place.format_locale.start + launch.place.format_locale.len`
  only if `has_place==1`. Otherwise the cursor stays at `at`.
- `os_launch_locale`, `os_launch_zone` and `os_launch_format_locale` each
  take a launch and return a span. Read `text.tail(span.start).take(span.len)`.
  The format lookup follows the locale when the raw format is empty.
  `os_launch_seed` returns the exact seed bits. Check `has_place` before
  interpreting zero bits or an empty span. Check `has_time` before reading
  either wall field.

## Verification

Run `./check.sh launch` from the crate with the [usual environment](README.md#reproduction).
It regenerates the [snapshot vectors](oracle/launch.txt) from the Rust
pin and tests a separate consumer importing the single published file.
The [recorded run](launch-evidence.json) includes the module digest.
`./check.sh k` replays the committed cases without Rust source.
To run only the example consumer from a copy of the two shared files,
use `laser test launch_tests.lsrk --json` in their directory.
