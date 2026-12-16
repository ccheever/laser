"""Compose flight with every published Android state owner it uses."""
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path.cwd() / "oracle"))
import bridge
import check as c
import combined
import navigation

OWNERS = ["text", "motion", "colours", "media", "views", "navigation",
          "dialogs", "delta", "flight"]


def install(pkg, work):
    groups = [name for name in combined.groups() if name in OWNERS]
    assert groups == OWNERS
    inputs = combined.joined(work, groups)
    (work / "abi").mkdir(exist_ok=True)
    print(c.run([c.LASER, "build", "hybrid.lsrk", "--release", "--lean",
                 "--static-lib", "libfields.a", "--emit-abi", "abi"]), flush=True)
    navigation.install(c.ROOT, pkg)
    entries = bridge.install(c.ROOT, pkg, groups, work)
    navigation.install_visits(c.ROOT, pkg)
    assert {"ah_flight_drive", "ah_buffer_view", "ah_delta_encode_delta",
            "ah_invoker_view", "ah_live_reset", "ah_modal_view", "ah_face_reset",
            "ah_retained_update", "ah_path_reset", "ah_accent_reset"} <= entries.keys()
    flight = (pkg/"src/flight.rs").read_text()
    for call in ("self.roots.flight_loan()", "self.tier2_delta.reset()",
                 "self.snapshot_back_popped.publish(&self.engine.back_popped_visits())",
                 "self.snapshot_back_popped.publish(&[])", "self.error.set(4,"):
        assert call in flight, call
    assert "fn publish_visits(" not in flight
    assert "self.snapshot_back_popped.view()" in (pkg/"src/delta.rs").read_text()
    return groups, inputs


if __name__ == "__main__":
    tree = c.workspace()
    work = c.WORK
    pkg = tree / "android/hybrid"
    install(pkg, work)
    env = dict(os.environ, RUSTFLAGS=c.FLAGS, RUST_TEST_THREADS="2",
               AH_ABI=str(work/"abi"), AH_ADAPTER=str(work))
    print(c.run(["cargo", "test", "--offline", "--locked", "-p", "exact-android",
                 *c.FEATURES, "--test", "flight_1247", "--lib"],tree,env=env))
