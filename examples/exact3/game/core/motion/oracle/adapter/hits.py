"""Instrument only the test binding, after a successful call to the native symbol."""
import json
import os
from pathlib import Path
import re
import sys

out = Path(os.environ["TMPDIR"])
sample = {"gc_sampling_exact_track_" + name for name in
          "started past ticks fraction ease units f32 colour".split()}
sample.update(("gc_sampling_accept_fraction", "gc_sampling_accept_past"))
keeper = {"gc_motion_" + name for name in
          "init begin stage seal publish retain replay running next end row".split()}
keeper.update(("gc_registration_seed_deadlines", "gc_sim_tracks_moving",
               "gc_sim_looks_until", "gc_sim_deadline_work", "gc_sim_deadline_storage"))


def instrument():
    abi = (out / "abi/motion.rs").read_text()
    found = set()

    def mark(match):
        name = match[1]
        found.add(name)
        return match[0] + '''
    static HIT: std::sync::Once = std::sync::Once::new();
    HIT.call_once(|| {
        if let Some(dir) = std::env::var_os("MOTION_HITS") {
            std::fs::write(std::path::Path::new(&dir).join("''' + name + '''"), b"ok").unwrap();
        }
    });'''

    traced = re.sub(r'let st = unsafe \{ laser_(gc_\w+)\(.*?\) \};\s*LaserError::from_status\(st\)\?;', mark, abi)
    assert (sample | keeper) <= found, (sample | keeper) - found
    (out / "traced.rs").write_text(traced)


def seen(directory):
    return {p.name for p in directory.iterdir() if p.read_bytes() == b"ok"}


def require(observed, expected):
    missing = expected - observed
    if missing:
        raise RuntimeError("no successful K return for " + ", ".join(sorted(missing)))


def check():
    core = seen(out / "hits-core")
    # Core exercises detach. The matched probes call the public units
    # and tracks_moving APIs that the stock suite never calls directly.
    common = sample | keeper | {"gc_motion_header", "gc_motion_seen"}
    probe_only = {"gc_sampling_exact_track_units", "gc_sim_tracks_moving"}
    require(core, (common - probe_only) | {"gc_motion_copy", "gc_motion_size"})
    probes = seen(out / "hits-probe")
    require(probes, common | {"gc_motion_overlay_moving"})
    # The unmodified crate ran identical probes and returned identical
    # bytes. Its lack of native calls must still reject either substitution.
    stock = seen(out / "hits-stock")
    if stock:
        raise RuntimeError("stock control unexpectedly used K")
    for group in (sample, keeper):
        try:
            require(stock, group)
        except RuntimeError:
            continue
        raise RuntimeError("Rust fallback was accepted")
    record = dict(core=sorted(core), probes=sorted(probes), stock=sorted(stock),
                  rejected_substitutions=["sampling", "deadlines"])
    (out / "hits.json").write_text(json.dumps(record, indent=2) + "\n")
    print("Successful native entries", len(core), "in core and", len(probes),
          "in matched probes. Rejected both Rust substitutions.")


if __name__ == "__main__":
    if sys.argv[1] == "instrument":
        instrument()
    else:
        check()
