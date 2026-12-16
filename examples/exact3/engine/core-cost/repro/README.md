# Limits at the pin

Run `"$LASER" check repro/phase.lsrk` and the same command with
`poll`, `reply`, `hit` and `admit` in place of `phase`. The first
two isolate a host callback at an exported boundary. Private functions
can accept a statically named K target in this compiler. The other three show
the direct dependency interfaces a full K implementation would use.
Their missing types are dependency gaps. These are negative examples
outside the library and the test join.

For Linux, run these from the crate with the lane environment active.

```sh
grep -hv '^from ' $(cat modules) > "$CARGO_TARGET_DIR/cc_probe.lsrk"
cat repro/counter.lsrk repro/anchor.lsrk repro/map.lsrk repro/footprint.lsrk >> "$CARGO_TARGET_DIR/cc_probe.lsrk"
"$LASER" test "$CARGO_TARGET_DIR/cc_probe.lsrk"
/usr/bin/time -l true
```

The last
command checks the actual host's support for physical footprint reports.
The map and footprint examples only model the missing input. The table
example reduces the actual anchor to one line. Run the full check for
the reference assertions and outputs.
