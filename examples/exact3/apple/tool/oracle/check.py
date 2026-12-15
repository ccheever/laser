import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

work = Path(os.environ["AT_WORK"]).resolve()
tree = work / "exact3"
laser = os.environ["LASER"]
native = os.environ.copy()
if native.get("AT_SDKROOT"):
    native["SDKROOT"] = native["AT_SDKROOT"]

def run(args, cwd=None, env=None, log=None):
    output = subprocess.run(args, text=True, cwd=cwd, env=env,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if log:
        (work / log).write_text(output.stdout)
    if output.returncode:
        print(output.stdout[-4000:], flush=True)
        raise RuntimeError(f"{args[0]} returned {output.returncode}")
    return output.stdout

def harvest():
    run([sys.executable, "-B", "oracle/workspace.py"])
    cmd = ["cargo", "run", "--offline", "--locked", "-p", "exact-apple-tool", "--example", "at_reference"]
    with (work / "reference.log").open("w") as log, (work / "actual.jsonl").open("w") as out:
        result = subprocess.run(cmd, cwd=tree, stdout=out, stderr=log)
    if result.returncode:
        raise RuntimeError((work / "reference.log").read_text()[-3000:])
    if (work / "actual.jsonl").read_bytes() != Path("oracle/vectors.jsonl").read_bytes():
        raise RuntimeError("Rust results differ from committed oracle/vectors.jsonl")
    return " ".join(cmd)

def literal(data):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in data) + '"'

def replay(rows):
    tests = []
    for i, row in enumerate(rows):
        if 'event' in row:
            call = f"at_is_gesture_commit({row['event']})"
        else:
            call = f"at_plan_uses_gesture_commits({literal(row['events'])})"
        tests.append(f"pub fn test_at_{i}() -> bool:\n\treturn {call}=={str(row['commit']).lower()}\n")
    return '\n'.join(tests)

def suite(folder, source, tests):
    path = folder / "replay.lsrk"
    path.write_text(source + '\n' + tests)
    return run([laser, "test", str(path)], env=native)

def main():
    rows = [json.loads(s) for s in Path("oracle/vectors.jsonl").read_text().splitlines()]
    source = Path("controls/gesture_hooks.lsrk").read_text()
    tests = replay(rows)
    unit = work / "apple_tool.lsrk"
    unit.write_text(source)
    build = run([laser, "build", str(unit), "--release", "--lean", "--static-lib",
                 str(work / "libat.a"), "--emit-abi", str(work / "abi")], log="lean.log")
    approved, sites = map(int, re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean', build).groups())
    if sys.argv[1:] == ["bench"]:
        from bench import bench
        bench()
        return
    cargo = harvest()
    result = suite(work, source, tests)
    print(result)
    passed, total = map(int, re.search(r'(\d+)/(\d+) passed', result).groups())
    assert passed == total == len(rows)
    bad = source.replace("event==34", "event==35")
    assert bad != source
    (work / "mutant.lsrk").write_text(bad + '\n' + tests)
    mutant = subprocess.run([laser, "test", str(work / "mutant.lsrk")], text=True,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=native)
    (work / "mutant.log").write_text(mutant.stdout)
    assert mutant.returncode and "test_at_" in mutant.stdout, mutant.stdout
    evidence = dict(exact3_pin=os.environ["EXACT3_PIN"], compiler_pin=os.environ["K_PIN"],
                    rustc=run(["rustc", "--version"]).strip(), host=platform.platform(),
                    rung1=dict(commands=["laser build apple_tool.lsrk --release --lean --static-lib libat.a --emit-abi abi"],
                               approved=approved, residual=sites-approved),
                    rung2=dict(commands=[cargo, "cmp actual.jsonl oracle/vectors.jsonl",
                                         "laser test replay.lsrk", "laser test mutant.lsrk"],
                               vectors=len(rows), tests=passed, mutations_refused=1),
                    rung3=dict(commands=[], passed=0))
    Path("evidence.json").write_text(json.dumps(evidence, indent=2) + '\n')

if __name__ == '__main__':
    main()
