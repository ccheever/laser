from pathlib import Path
import os
import shutil
import subprocess
import json
import re

base = Path(__file__).resolve().parent
work = Path(os.environ["AT_WORK"])
tree = work / "exact3"
tool = tree / "apple/tool"

def install(library=work):
    subprocess.run(["rustc", "--edition=2021", "-O", str(base / "header.rs"),
                    "-L", f"native={library}", "-l", "static=at", "-o", str(work / "header")], check=True)
    header = subprocess.check_output([work / "header"])
    expected = next(json.loads(line)["bytes"] for line in Path("oracle/vectors.jsonl").read_text().splitlines()
                    if json.loads(line).get("writer") == "header")
    assert header == expected.encode()
    (library / "gesture.h").write_bytes(header)
    assert not (tool / "build.rs").exists()
    shutil.copyfile(base / "build.rs", tool / "build.rs")
    shutil.copyfile(base / "bridge.rs", tool / "src/at_bridge.rs")
    with (tool / "src/lib.rs").open("a") as lib:
        lib.write("\nmod at_bridge;\n")
    mod = tool / "src/build"
    source = mod / "control_hooks.rs"
    tests = source.read_bytes()
    tests = tests[tests.index(b"#[test]"):]
    source.write_bytes((base / "control_hooks.rs").read_bytes() + b"\n" + tests)
    shutil.copyfile(base / "gesture_hooks.rs", mod / "gesture_hooks.rs")
    assert source.read_bytes().endswith(tests)
    (tool / "examples/at_reference.rs").unlink()

def isolated():
    env = os.environ.copy()
    env.setdefault("CARGO_HOME", str(Path.home() / ".cargo"))
    env.setdefault("RUSTUP_HOME", str(Path.home() / ".rustup"))
    home = work / "home"
    home.mkdir(exist_ok=True)
    env.update(HOME=str(home), CLANG_MODULE_CACHE_PATH=str(home / "clang"),
               SWIFT_MODULECACHE_PATH=str(home / "swift"))
    return env

def test(package, flags, log, target=("--lib",)):
    cmd = ["cargo", "test", "--offline", "--locked", "-p", package, *target, "--",
           "--test-threads=1", *flags]
    env = isolated()
    # Both the macOS resource test and iOS exchange test bind a socket.
    # A nested build workspace can exceed the platform's sockaddr_un.
    if package in ("exact-macos", "exact-session-ios"):
        short = env.get("AT_TEST_TMPDIR")
        if not short and env.get("LANE_ROOT"):
            short = str(Path(env["LANE_ROOT"]) / "scratch")
        if short:
            env["TMPDIR"] = short
    with (work / log).open("w") as out:
        run = subprocess.run(cmd, cwd=tree, env=env, stdout=out, stderr=subprocess.STDOUT)
    return summarize(cmd, run.returncode, log)

def summarize(cmd, status, log):
    output = (work / log).read_text()
    results = re.findall(r"test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out", output)
    # The Apple library spawns fixture Cargo tests of its own. Only
    # the outer libtest summary belongs to the selected test binary.
    if "--lib" in cmd or "--test" in cmd:
        results = results[-1:]
    if not results or status:
        print(output[-2400:])
    stats = {"command":" ".join(cmd), "exit":status, "suites":len(results)}
    for i, key in enumerate(["passed", "failed", "ignored", "measured", "filtered"], 1):
        stats[key] = sum(int(row[i]) for row in results)
    if not results and not status:
        raise RuntimeError(f"missing test totals in {log}")
    if status:
        stats["failures"] = [line for line in output.splitlines() if line.endswith(" ... FAILED")]
    print(stats, flush=True)
    return stats
