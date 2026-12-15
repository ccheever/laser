# Playtest port study

## Protocol codec

Snapshot 002 supplies base_encode64 and base_six. The playtest decoder
accepts intermediate padding, noncanonical low bits and ASCII whitespace
except vertical tab. Length refusal precedes alphabet and padding checks.
The decoder leaves an unpublished prefix on refusal. The initial mutation
selector matched two shifts. After narrowing it the changed shift passed
all five tests because dynamic eq_at ignored the comparison. The explicit
byte loop catches it. The original run printed 5/5 passed on the mutant.

The baseline workload encodes a 4096-byte repeating ramp 5000 times per
sample including result allocation. The two arms alternate order for ten
pairs. Compare elapsed ns per pair. See oracle/bench.csv. Both allocate
5464 result bytes per iteration. Rust directly fills the String. The K
binding receives a zeroed loan. Neither needs another heap buffer. No
process peak or adoption claim. The machine is shared.

The core types, game/data modules and available replay kernels are
vendored unchanged. Their presence does not provide generic Game, Sim,
checkpoint, Recorder or Replay implementations. No ID-pass K is present.
