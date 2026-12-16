"""Run unchanged test files, with and without the selected K providers."""
from collections import Counter, defaultdict
import json
import os
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path.cwd() / "oracle"))
import bridge
import check as c
import combined
import integration

WORK = c.WORK / "paired"
WORK.mkdir(exist_ok=True)
(WORK / "abi").mkdir(exist_ok=True)
GROUPS = ["media", "delta", "session"]
TESTS = ("video", "vectors", "symbols", "transforms_href", "image_placeholder")


def install_missing(pkg):
    # The session port exposes the missing-feature gate but its normal
    # adapter builds with all three features. Bind these same predicates
    # at their original call sites in the transforms-only build.
    path = pkg / "src/core_engine.rs"
    s = path.read_text()
    start = s.index("    if exact_core_link::plan_uses_video(plan)")
    end = s.index("\n}", start)
    s = s[:start] + "    crate::session_loan::admit(3,&[0,2 * exact_core_link::plan_uses_video(plan) as u32,0]).map(|_| ())" + s[end:]
    for pred, mask in [("vectors", 8), ("hrefs", 64)]:
        start = s.index(f"    if exact_core_link::plan_uses_{pred}(plan)")
        end = s.index("\n    }", start) + 6
        s = s[:start] + f"    crate::session_loan::admit(3,&[0,{mask} * exact_core_link::plan_uses_{pred}(plan) as u32,0])?;" + s[end:]
    path.write_text(s)


def observe(entries):
    # Count successful calls after the actual foreign invocation. There
    # is no hook in a shipping source or in an unmodified test.
    path = WORK / "abi/switch.rs"
    src = path.read_text()
    for entry in entries:
        start = src.index("pub fn " + entry + "(")
        at = src.index("LaserError::from_status(st)?;", start) + len("LaserError::from_status(st)?;")
        assert "laser_" + entry + "(" in src[start:at]
        src = src[:at] + """
    if let Some(path) = std::env::var_os("AH_MEDIA_LOG") {
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
        let line = format!("{} {}\\n",std::thread::current().name().unwrap_or("-"),"ENTRY");
        f.write_all(line.as_bytes()).unwrap();
    }
""".replace("ENTRY", entry) + src[at:]
    path.write_text(src)


def suite(mode, flags, targets):
    cmd = ["cargo", "test", "--offline", "--locked", "-p", "exact-android",
           *c.FEATURES, "--no-fail-fast", *targets]
    hits = WORK / (mode + ".hits")
    hits.unlink(missing_ok=True)
    stats = {}
    observed = {}
    for kind in ("stock", "k"):
        tree = c.workspace()
        pkg = tree / "android/hybrid"
        (pkg / "examples/harvest.rs").unlink()
        env = dict(os.environ, RUSTFLAGS=flags, RUST_TEST_THREADS="1")
        if kind == "k":
            entries = bridge.install(c.ROOT, pkg, GROUPS, WORK)
            if mode == "omitted":
                install_missing(pkg)
            observe([name for name in entries if name.startswith(("ah_media_", "ah_video_", "ah_transforms_",
                     "ah_vectors_", "ah_symbols_", "ah_delta_paint", "ah_session_admit"))])
            env.update(AH_MEDIA_LOG=str(hits), AH_ABI=str(WORK / "abi"), AH_ADAPTER=str(WORK))
        for test in TESTS:
            rel = Path("android/hybrid/tests") / (test + ".rs")
            assert (tree / rel).read_bytes() == (Path(env["RUST_TREE"]) / rel).read_bytes()
        log = WORK / f"{mode}-{kind}.log"
        print("+", mode, kind, *cmd, flush=True)
        stats[kind] = integration.suite(tree, cmd, env, log)
        observed[kind] = sorted(re.findall(r"^test (\S+) \.\.\. (ok|ignored|FAILED)", log.read_text(), re.M))
        assert observed[kind]
    assert observed["stock"] == observed["k"]
    relevant = {name for name, result in observed["k"] if result == "ok"}
    calls = defaultdict(Counter)
    for line in hits.read_text().splitlines():
        case, entry = line.rsplit(" ", 1)
        if case in relevant:
            calls[case][entry] += 1
    assigned = {}
    for test in TESTS:
        case_source = (pkg / "tests" / (test + ".rs")).read_text()
        for case in sorted(relevant):
            if "fn " + case.split("::")[-1] + "()" in case_source:
                assigned[case] = calls[case]
    if mode == "omitted":
        assert any("transforms_only_build" in n and c["ah_transforms_encode_transform_tail"] for n,c in assigned.items())
        for name in ("video", "vector"):
            assert any(n.startswith("unlinked_" + name) and c["ah_session_admit"] for n,c in assigned.items())
    else:
        assert assigned["transparent_vs_authored_image_background_wire_projection"]["ah_delta_paint"]
        for key in ("ah_symbols_encode_symbol", "ah_vectors_encode_vector_tail",
                    "ah_transforms_press_or_external_href", "ah_video_encode_video_tail"):
            assert any(row[key] for row in assigned.values()), key
    return dict(stats, command=cmd, rustflags=flags, calls=assigned)


def main():
    inputs = combined.joined(WORK, GROUPS)
    out = c.run([c.LASER, "build", "hybrid.lsrk", "--release", "--lean",
                 "--static-lib", "libfields.a", "--emit-abi", "abi"], WORK)
    print(out, flush=True)
    approved, total = map(int, re.search(r"LEAN (\d+)/(\d+)", out).groups())
    meta = json.loads(c.run(["cargo", "metadata", "--offline", "--locked", "--format-version=1", "--no-deps"],
                            Path(os.environ["RUST_TREE"])))
    assert any(p["name"] == "exact-android" for p in meta["packages"])
    dependents = [p["name"] for p in meta["packages"] if any(d["name"] == "exact-android" for d in p["dependencies"])]
    result = dict(groups=GROUPS, providers=inputs, approved=approved, residual=total-approved,
                  dependents=dependents, commands=c.LOG)
    result["full"] = suite("full", c.FLAGS, [])
    omitted = c.FLAGS
    for name in ("video", "vectors", "vector_images", "hrefs"):
        omitted = omitted.replace(" --cfg exact_" + name, "")
    tests = [v for name in TESTS for v in ("--test", name)]
    result["omitted"] = suite("omitted", omitted, tests)
    c.release_workspace()
    (WORK / "paired.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
