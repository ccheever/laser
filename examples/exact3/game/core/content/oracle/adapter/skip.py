"""Refuse each omitted binding, and a replacement after a successful call."""
import os
from pathlib import Path
import subprocess

expected = Path("vectors").read_bytes()
entries = set(Path("adapter.entries").read_text().splitlines())
positive = Path("content.calls").read_text().splitlines()
observed = {line.split()[-1] for line in positive}
assert entries == observed, (entries - observed, observed - entries)
main = {line.split()[-1] for line in positive if line.startswith("main ")}
# These four paths require the original test crate's private fixtures.
cargo = {
    "gc_authoring_description_commands": ("exact-game-scene-text", "--test=development",
                                            "a_numeric_wrapper_keeps_its_command_extent"),
    "gc_content_part_pack": ("exact-game-core", "--lib",
                             "look_rows::tests::the_real_part_reader_counts_at_the_row_codec_boundary"),
    "gc_history_restore_input": ("exact-game-core", "--lib",
                                  "sim::queued_tests::queued_logs_preserve_their_recording_and_restore_cursor"),
    "gc_registration_content_seeded": ("exact-game-core", "--test=suite",
                                        "content_initialisers::a_computed_edit_is_refused_and_admitting_it_breaks_the_next_load"),
}
assert entries-main == set(cargo), entries-main


def control(name, replace=False):
    mode = "GC_CONTENT_REPLACE" if replace else "GC_CONTENT_SKIP"
    env = {**os.environ, mode: name, "GC_CONTENT_NEGATIVE": "1"}
    marker = ("replaced " if replace else "skipped ") + ("g" if name == "*" else name)
    if name in cargo:
        package, target, case = cargo[name]
        assert case + " " + name in positive
        args = ["cargo", "test", "--offline", "--locked", "-p", package, target,
                "--", case, "--exact"]
        p = subprocess.run(args, cwd="integrated/game", env=env, capture_output=True, timeout=600)
        log = p.stdout + p.stderr
        Path(f"{name}-{mode}.log").write_bytes(log)
        assert p.returncode and f"test {case} ... FAILED".encode() in log, (name, log[-800:])
    else:
        p = subprocess.run(["./reference"], env=env, capture_output=True, timeout=60)
        log = p.stderr
        assert p.returncode or p.stdout != expected, (mode, name, "matched stock")
    assert marker.encode() in log, (mode, name, log[-800:])


control("*")
for entry in sorted(entries):
    control(entry)
    control(entry, True)
Path("skipped").write_text("*\n" + "".join(n+"\n" for n in sorted(entries)))
Path("replaced").write_text("".join(n+"\n" for n in sorted(entries)))
print("Detected whole-adapter bypass and individual skips and replacements for", len(entries), "entries")
