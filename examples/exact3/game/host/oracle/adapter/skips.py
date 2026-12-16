"""Interrupt one generated FFI entry at a time in a separate probe build.

If an adapter starts doing a job itself, that interruption no longer
reaches the client. Never modify the bindings used by the normal suites.
"""
from pathlib import Path
import json
import os
import re
import subprocess

here = Path(__file__).resolve().parent
out = Path("skip")
out.mkdir()
source = Path("kapi/api.rs").read_text()
# List the expected runtime calls independently of the adapter text. The
# five special entries below belong only to Rust's deliberate test faults.
test_only = {"gh_age", "gh_offset", "gh_take", "gh_pixels_biased", "gh_write_bounded"}
internal = {"gh_changed", "gh_field_key", "gh_audio_limits"}
names = set(re.findall(r"^pub fn (gh_\w+)\(", source, re.M)) - test_only - internal
# The first call of each entry in the specified public probe has a
# known stock answer. For private protocol fields use the encoding of
# that answer (e.g. slot 0 for the first device). Replace one field
# *after* a successful K call. The fixed Rust substitute must defeat
# the perturbation, and thus fail the dependency check.
public = "public_conversions"
record = "whole_forces_same_fields"
queue = "stopped_run_keeps_release"
retry = "retry_after_callback_unwind"
controls = {
    # probe, output location, Rust answer for this input, wrong answer
    "gh_place": (public, "out_ret", "1", "2"),
    "gh_pixels": ("finite_edge", "out_ret.width", "24", "0"),
    "gh_pressure_max_hz": (public, "out_ret", "30", "15"),
    "gh_negotiate_capabilities": (public, "out_ret.request", "3", "1"),
    "gh_open_result": (public, "out_ret.retry", "true", "false"),
    "gh_factor": (public, "out_ret", "0.65", "0.75"),
    "gh_from_factor": ("tier_edge", "out_ret", "2", "1"),
    "gh_from_thermal": (public, "out_ret", "0", "1"),
    "gh_scale_view_facts": ("two_pixel_floor", "out_ret.size.width", "2", "1"),
    "gh_project_world_anchor": ("finite_edge", "out_ret.visible", "true", "false"),
    "gh_project_all": (public, "rows[6]", "20f32.to_bits()", "0"),
    "gh_get": (public, "out_ret", "1", "0"),
    "gh_origin_part": ("spanning_origin", "out_ret.rank", "5", "3"),
    "gh_origin": ("empty_origin", "out_ret.rank", "0", "3"),
    "gh_rgba_readback": (public, "pixels[0]", "3", "1"),
    "gh_occupancy": (queue, "out_ret.entries", "1", "0"),
    "gh_is_empty": (public, "out_ret", "false", "true"),
    "gh_admit": (public, "out_ret", "0", "2"),
    "gh_admit_released": (queue, "out_ret", "0", "2"),
    "gh_release_device": (retry, "q[89]", "1", "0"),
    "gh_snapshot": (public, "dst[0]", "129", "1"),
    "gh_restore": ("old_envelope_refuses_focus", "out_ret", "5", "0"),
    "gh_begin": (queue, "out_ret.error", "0", "1"),
    "gh_batch": (queue, "out_ret", "true", "false"),
    "gh_finish_tick": (queue, "run.admitted", "1", "0"),
    "gh_finish_run": (queue, "q[0]", "1", "0"),
    "gh_peek": (queue, "out_ret.tag", "1", "3"),
    "gh_free_slot": (queue, "out_ret", "0", "65"),
    "gh_stage": (record, "out_ret.full", "false", "true"),
    "gh_write_str": (record, "out_ret", "true", "false"),
    "gh_record": (record, "out_ret.sequence", "0", "1"),
    "gh_whole": (record, "r.has_fields", "false", "true"),
    "gh_write": (record, "r.sequence", "1", "2"),
    "gh_write_plan": (record, "out_ret.write", "true", "false"),
    "gh_refusal": ("only_loss_can_use_last_slot", "dst[0]", "b'i'", "b'I'"),
    "gh_haptic": (public, "out_ret.kind", "3", "4"),
    "gh_failed_counts": (public, "out_ret.admitted", "0", "1"),
}
assert names == controls.keys(), names ^ controls.keys()
for name in sorted(names):
    probe, field, stock, wrong = controls[name]
    pattern = rf"^(pub fn {name}\([^\n]*\{{\n)(.*?)(    Ok\([^\n]+\n\}})"
    guard = f'if std::env::var("GH_SKIP").as_deref()==Ok("{name}") {{ return Err(LaserError::Fail(271828)); }}\n'
    after = f'''
    static FIRST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
    if std::env::var("GH_CHANGE").as_deref()==Ok("{name}") &&
       FIRST.swap(false, std::sync::atomic::Ordering::Relaxed) {{
        assert_eq!({field}, {stock}, "unexpected control input");
        {field} = {wrong};
        std::hint::black_box(&{field});
        if std::env::var_os("GH_SUBSTITUTE").is_some() {{
            {field} = {stock};
        }}
        eprintln!("changed {name}");
    }}
'''
    source, n = re.subn(pattern, lambda m: m[1]+guard+m[2]+after+m[3], source, flags=re.M|re.S)
    assert n == 1, name
(out/"ffi.rs").write_text(source)
gpu, = [p for line in Path("integrated-artifacts.jsonl").read_text().splitlines()
        for item in [json.loads(line)] if item["reason"] == "compiler-artifact"
        and item["target"]["name"] == "exact_gpu_device"
        for p in item["filenames"] if p.endswith(".rlib")]
cmd = ["rustc", "--edition=2021", "-L", "native=.", "-L", "dependency=skip",
       "-L", "dependency=" + str(Path(gpu).parent)]
subprocess.run(cmd + ["--crate-type=rlib", "--crate-name=laser_host_binding",
                       str(out/"ffi.rs"), "--out-dir", str(out)], check=True)
deps = ["--extern", "exact_gpu_device="+gpu]
subprocess.run(cmd + deps + ["--crate-type=rlib", "--crate-name=exact_game_host",
    "integrated/host/src/lib.rs", "--extern", "laser_host_binding=skip/liblaser_host_binding.rlib",
    "--out-dir", str(out)], check=True)
subprocess.run(cmd + deps + ["--test", str(here/"probes.rs"),
    "--extern", "exact_game_host=skip/libexact_game_host.rlib", "-lstatic=api", "-o", "skip/run"], check=True)
subprocess.run(["skip/run"], stdout=subprocess.DEVNULL, check=True)
for name in sorted(names):
    probe = controls[name][0]

    def run(**env):
        return subprocess.run(["skip/run", "--exact", probe, "--nocapture"],
                              env=dict(os.environ, **env), timeout=30, text=True,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT)

    p = run(GH_SKIP=name)
    assert p.returncode == 101 and "Fail(271828)" in p.stdout, (name, p.stdout)
    print("refused skip", name)

    def consumed(**env):
        p = run(GH_CHANGE=name, **env)
        assert f"changed {name}" in p.stdout and p.returncode in (0, 101), (name, p.stdout)
        return p.returncode == 101 and f"test {probe} ... FAILED" in p.stdout

    assert consumed(), ("K answer ignored", name)
    assert not consumed(GH_SUBSTITUTE="1"), ("missed Rust substitute", name)
    print("refused substitution", name)
