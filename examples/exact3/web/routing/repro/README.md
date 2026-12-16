# Routing provider checks

The mutation group now exports the two operations requested by routing.
Run `python3 -B repro/check.py` with TMPDIR set to scratch. These two
small K tests use the actual producers in the same source join as the
publication probe. They replace the earlier provisional negative calls.

The frame writer borrows three completed byte spans. It supplies the
activation and view range. The earlier page, plan and census transaction
still has to produce those spans. The request writer formats a projected
fetch. It does not select carried sources. See the joined invocation
counts in [providers.json](../providers.json).

[counted.lsrk](counted.lsrk) preserves the earlier reduced Lean cutpoint
case. Copy it beside the six vendored base files in scratch under the
name minimal.lsrk and run `"$LASER" build "$TMPDIR/minimal.lsrk" --release --lean --emit-abi "$TMPDIR"`.
The production launch writer uses explicit while cursors.

On 3214567e this reduced example now builds, with 105 approvals and 59
runtime checks. The previous refusal is historical.
