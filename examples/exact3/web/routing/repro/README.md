# Routing provider checks

These files are excluded from the production join. From the routing
directory, with the lane environment loaded and TMPDIR in scratch, run
`python3 -B repro/check.py`. The two negative builds request operations
named in the [mutation](../../mutation/README.md) and
[routespec](../../routespec/README.md) interface tables. The harness
uses the production files currently present. When none exist it stages
only the shared declarations. The diagnostics demonstrate the missing
exports. The proposed arguments do not define either provider's ABI.

[counted.lsrk](counted.lsrk) is the earlier reduced Lean cutpoint case.
For that experiment copy it beside snapshot 006 under the name minimal.lsrk
in scratch and run `"$LASER" build "$TMPDIR/minimal.lsrk" --release --lean --emit-abi "$TMPDIR"`.
The production launch writer uses explicit while cursors.
