# Defects group blockers

## File held at partial

| Rust path | Lines held back | Capability | Minimal input |
|---|---:|---|---|
| loop/src/defects.rs | 821 | A generic deserializer ABI for Rust consumers of Table, Defect and Record | [deserialize.lsrk](repro/deserialize.lsrk) |

The 821 lines count the one indivisible source coverage row. The
eight test rows remain Rust by design. Compiler 3214567e now permits
a public execution record, a local array of imported result records
and functions that edit the loans. The adapter no longer rebuilds the
decoded table or stores Rust UnitRun results for the command. The
remaining serde consumers choose the concrete deserializer outside
this module. A finite list of named K operations cannot implement
that open interface. This alone prevents a complete source claim.

## Integration

PLAN.md and Cargo metadata identify no dependent of exact-loop. Rung 3
requires a real dependent. The lead also owns the change that removes
duplicate placeholder rows from the crate ledger.


## Combined inventory

After merging 31a620780c, running the lead check in a scratch copy of
examples/exact3/loop stops at oracle/check.py:114 with
`AssertionError: ('inventory', 'rows in both ledgers')`. Defects still
has duplicate placeholders too. Only the lead may change coverage.csv
in that directory. The group adapter and K builds are independent.

## Friction

### Closed operations and host state

A named K operation works for a fixed choice in the same module. The
Rust reading call also borrows a guard and signal monitor belonging
to this invocation. Its smallest capturing form is
[reader.lsrk](repro/reader.lsrk). At 3214567e,
`laser check repro/reader.lsrk` reports

```
repro/reader.lsrk: K line 4: [LSR0013] expected expression; found `|`
```

The phase tag and call sequence remain in the K step. The Rust host
invokes the scoped measurement service. Its direct host symbol probe
is [callback.lsrk](repro/callback.lsrk).


### Generic serde and callbacks

The Rust Table and Defect derive Deserialize, Record derives both
Serialize and Deserialize. Census uses a generic serde visitor from a
different Rust crate. In K a generic visitor parameter would need this
form (deserialize.lsrk).

```
pub fn decode[D](input: D) -> u32:
	return 0
```

`laser check deserialize.lsrk` at 3214567e reports
`K line 1: use fn name(parameters) -> type:`. There is no trait or
generic deserializer ABI. I wrote lo_defects_decode over the published
TOML schema and lo_defects_record over ten fields. The generic Rust
derives remain on the projection for unmodified consumers. This keeps
the source partial under WORKAROUNDS R10.

Rust execute_unit passes a capturing closure to measure::reading.
The host callback I wanted to call from K (callback.lsrk) was

```
pub fn observe(step: Slice[u8]) -> u32:
	return host_observed(step)
```

`laser check callback.lsrk` reports
`[LSR0102] Error line 2:2 (41..67): unknown K function \`host_observed\``.
WORKAROUNDS 17 has no extern declaration. I wrote lo_defects_step with
a sequenced action and completion loop. The scoped reading callback,
Guard, monitor, OS path handling and use of external crate services
are still in the Rust adapter. There is no landed artifacts module in
the integration tree at 31a620780c. The shared catalog supports lookup
but cannot issue those operations. The exact needed service is a
guard handle that can prepare, supply shell commands under that guard
and finish even on a failed build, plus a reading driver that reports
which callback is last and supplies the raw bytes and judged Output.

### Text loans

Writing `dst.tail_mut(start)` for the debug formatter requires first
knowing that the escaped string fits. Measuring it and then filling it
cost two walks. I wanted a growing byte writer with a checked append
and a reusable prefix. I used explicit required lengths and a retry
with a larger initialized loan. The TOML growth loop saturates at u32::MAX and other
writers return their required lengths. K receives one record at a
time for output, so the file writer no longer joins all lines in
one String. The present reader, digest and witness interfaces still
require an addressable input loan, and LoProgress.published is u32.
The implementation cannot currently handle an individual input
over 4 GiB or a publication larger than that count. Closing this gap
requires chunked reader, digest and witness state plus a publication
continuation across the lead's progress records. These are outstanding
port limits, not claims about Rust's maximum input.

## Pinned census failure

In the indexed, single-commit export, the unmodified cargo test
defects_census fails at loop/tests/defects_census/main.rs:30:5. There are
17 ignored tests without a scheduled unit, two ledger entries to remove
and a missing host/windows/tests selection path. Exact output is in
laser/examples/exact3/loop/defects/oracle/stock-failure.log. The same
findings in the same order are required of the adapter run. The nine
assigned files do not include the inventory or the owning unit tables.
