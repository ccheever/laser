## For the lead

No schema changes requested. The flow coverage rows count lines with
the parent inventory's split on newline. The brief and wc -l count
787 + 343 + 65 = 1,195 physical lines. The inventory includes the
terminal empty field in each file.

## Baseline plan

Use single-line normal collapse on clean borrowed input and on dirty
bidi, segment and space runs. Compare byte contents and Cow variant
before timing. Alternate the order of optimized Rust and K on identical
inputs. Record raw samples and allocation requests separately. Treat
shared-machine measurements as baselines only.

## First differential run

The engine suites pass on the initial adapter. Its local return audit
reported `RuntimeError: missing native K return: te_flow_styles_valid`.
The lead's integration also runs a supplemental probe. Flow now checks
this predicate on the original and linked APIs in its separate probe.
Mutation 18 of whitespace suppressed the malformed input return. Its
native process was stopped after 177 seconds without termination. Bound
the native part of each mutation run to 15 seconds and retest the fault.
