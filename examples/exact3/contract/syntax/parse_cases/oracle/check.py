from pathlib import Path
import json, os, platform, re, subprocess, sys

oracle = Path(__file__).resolve().parent
group = oracle.parent
syntax = group.parent
work = Path.cwd()
laser = os.environ["LASER"]
env = os.environ
steps = []


def run(*args, cwd=work, output=None, **kwargs):
    cmd = list(map(str, args))
    label = " ".join(cmd)
    for path, key in [(laser, "$LASER"), (str(work), "$WORK"), (str(syntax), "$SYNTAX"),
                      (env["CARGO_TARGET_DIR"], "$CARGO_TARGET_DIR"), (env.get("RUST_TREE", "-unset-"), "$RUST_TREE")]:
        label = label.replace(path, key)
    print(label, flush=True)
    steps.append(label)
    raw = subprocess.check_output(cmd, cwd=cwd, **kwargs)
    if output:
        Path(output).write_bytes(raw)
    return raw.decode()


def compile_reference():
    tree = Path(env["RUST_TREE"]).resolve()
    artifacts = run("cargo", "build", "--offline", "--locked", "-p", "contract-syntax",
                    "--release", "--message-format=json", cwd=tree)
    libs = {}
    for row in map(json.loads, artifacts.splitlines()):
        if row["reason"] == "compiler-artifact":
            for path in row["filenames"]:
                if path.endswith(".rlib"):
                    libs[row["target"]["name"]] = Path(path)
    deps = sorted({p.parent for p in libs.values()})
    return ["-Ldependency="+str(d) for d in deps]+["--extern", "contract_syntax="+str(libs["contract_syntax"])]


def parity(file, wanted):
    result = json.loads(run(laser, "test", file, "--json", output=file+".json"))
    assert result["ok"] and result["passed"] == len(wanted) > 0 and result["failed"] == 0
    entry, = result["entries"]
    assert entry["path"] == file and entry["status"] == "complete"
    assert {row["name"] for row in entry["tests"] if row["status"]=="passed"} == wanted
    return result["passed"]


def main():
    print(run(sys.executable, syntax/"oracle/join.py", work, "lex", "tree"))
    replay = Path("joined.lsrk").read_text() + (oracle/"census.lsrk").read_text()
    if sys.argv[1:] == ["build"]:
        run(laser, "build", "graph.lsrk", "--release", "--lean", "--target=native64")
        return
    libs = compile_reference()
    run("rustc", "--edition", "2024", "-C", "panic=abort", "-O", oracle/"census.rs", *libs, "-o", "census")
    vectors = run("./census", output="census.vectors")
    Path("cases.lsrk").write_text(replay+vectors)
    proof = run(laser, "verify", "cases.lsrk", "--lean", "--target=native64", output="proof.log")
    lean = [s for s in proof.splitlines() if "LEAN " in s]
    assert lean
    print(lean)
    wanted = set(re.findall(r"pub fn (test_cs_\w+)", vectors))
    passed = parity("cases.lsrk", wanted)
    evidence = dict(compiler_pin=env["K_PIN"], exact3_pin=env["EXACT3_PIN"],
                    host=platform.platform(), rustc=run("rustc", "--version").strip(),
                    lean=lean, three_arm=passed, commands=steps)
    (group/"evidence.json").write_text(json.dumps(evidence, indent=2)+"\n")
    print(passed, "three-arm tests")


if __name__ == "__main__":
    main()
