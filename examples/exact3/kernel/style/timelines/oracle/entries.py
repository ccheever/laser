"""Exercise each public forward separately, even when several share one ABI call."""
from pathlib import Path
import json
import os
import re
import subprocess
import sys

sys.path.insert(0, "oracle")
import check as c

here = Path("timelines/oracle")
work = c.work = c.target / "timelines-run"
abi = work / "abi"
stage = c.stage = c.report["rung3"]


def cases():
    # Parse an invalid token so skipping the call (a default zero length)
    # cannot accidentally produce the right answer for a default value.
    rows = {}
    for ty in ["AnimationRange", "AnimationTimeline", "TimelineScope", "TimelineName",
               "DragTimeline", "ViewTimelineInset"]:
        rows[ty+"::parse"] = ("timeline_parse", ty+'::parse("!")')
        rows[ty+"::css"] = ("timeline_css", ty+"::default().css()")
    return dict(rows, **{
        "link": ("timeline_link", "is_linked()"),
        "is_linked": ("timeline_is_linked", "is_linked()"),
        "reads_x": ("timeline_reads_x", "reads_x(exact_kernel_style::TimelineAxis::X)"),
        "AnimationTimeline::anonymous": ("timeline_parse", 'AnimationTimeline(Some("view()".into())).anonymous()'),
        "AnimationTimeline::name": ("animation_timeline_name", 'AnimationTimeline(Some("--a".into())).name()'),
        "AnimationTimeline::clock": ("animation_timeline_clock", 'AnimationTimeline(Some("-exact-clock(a)".into())).clock()'),
        "TimelineScope::scopes": ("timeline_scope_scopes", 'TimelineScope::All.scopes("--a")'),
        "Offset::along": ("offset_along", "Offset::Px(1.).along(2.,3.)"),
        "RangeName::name": ("range_name_name", "RangeName::Entry.name()"),
        "RangeName::offsets": ("range_name_offsets", "RangeName::Exit.offsets(1.,2.,3.,[0.,0.])"),
        "AnimationRange::place": ("animation_range_place", "AnimationRange::default().place([1.,2.], |_|None)"),
        "AnimationRange::is_finite": ("timeline_finite", "AnimationRange::default().is_finite()"),
        "ViewTimelineInset::is_finite": ("timeline_finite", "ViewTimelineInset::default().is_finite()"),
        "AnimationRange::lengths": ("animation_range_lengths", 'AnimationRange::parse("1 2").unwrap().lengths()'),
    })


def check():
    rows = cases()
    methods = []
    for module in ["time", "scroll", "range"]:
        owner = ""
        for line in (here/(module+".rs")).read_text().splitlines():
            if line.startswith("impl "):
                owner = line.split()[1]+"::"
            if line == "}":
                owner = ""
            method = re.match(r"\s*pub fn (\w+)\(",line)
            if method:
                methods.append(owner+method[1])
    assert sorted(rows) == sorted(methods), set(rows)^set(methods)
    c.report["compiler_pin"] = c.run("git","rev-parse","--verify",os.environ["K_PIN"]+"^{commit}").strip()
    c.report["rustc"] = c.run("rustc","--version").strip()
    src = 'use exact_kernel_style::timeline::*;\nfn main(){link();match std::env::args().nth(1).unwrap().as_str(){\n'
    for name, (_, expr) in rows.items():
        src += f'"{name}" => println!("{{:?}}", {expr}),\n'
    src += '_=>unreachable!(),}}\n'
    flags = f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
    for key in ("stock", "integrated"):
        path = work/key/"kernel/style/examples/time_entry.rs"
        path.write_text(src)
        try:
            env = dict(RUSTFLAGS=flags) if key == "integrated" else None
            c.cargo(key, "build", "--jobs=1", "-p", "exact-kernel-style", "--example", "time_entry", env=env)
        finally:
            path.unlink()

    trace = work/"entry.trace"
    def observe(key, name, fault=""):
        trace.write_text("")
        exe = c.target/key/"release/examples/time_entry"
        result = subprocess.run([exe,name], capture_output=True, timeout=30, cwd=work,
                                env=dict(os.environ, KS_TRACE_PATH=str(trace), KS_SKIP_K=fault))
        return result.returncode, result.stdout, trace.read_text().splitlines()

    refused = stage["refused"] = {}
    for name, (binding, _) in rows.items():
        target = "ks_"+binding
        rc, answer, _ = observe("stock", name)
        assert rc == 0 and answer
        rc, value, calls = observe("integrated", name)
        assert rc == 0 and value == answer and target in calls, (name, calls)
        rc, wrong, calls = observe("integrated", name, target)
        assert target in calls and (rc or wrong != answer), name
        refused[name] = dict(binding=target, exit=rc, output_changed=wrong != answer)
    print(len(refused), "public entry skips refused", flush=True)


if __name__ == "__main__":
    try:
        check()
    except Exception as exc:
        c.report["failures"].append(repr(exc))
        raise
    finally:
        (here.parent/"entries.json").write_text(json.dumps(c.report, indent=2)+"\n")
