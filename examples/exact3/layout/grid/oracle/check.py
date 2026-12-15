import json, os, platform, re, shlex, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
lane = Path(os.environ["LANE_ROOT"])
rust = lane / "rust"
laser = os.environ["LASER"]
work = Path(tempfile.mkdtemp(dir=lane / "scratch", prefix="grid-"))
os.environ["GRID_REF"] = str(rust / "layout/grid")
evidence = dict(rust="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
                compiler=re.search(r"Current pin: ([0-9a-f]+)", (Path(os.environ["KPORT"]) / "COMPILER.md").read_text())[1],
                host=platform.platform(), commands=[], rung3=None)

def run(*args, cwd=root, reject=False, **kw):
    args = list(map(str, args))
    cmd = shlex.join(args).replace(str(work), "$WORK").replace(str(lane), "$LANE_ROOT").replace(laser, "$LASER")
    evidence["commands"].append(cmd)
    print(cmd, flush=True)
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, **kw)
    if (p.returncode != 0) != reject:
        print(p.stdout[-3000:])
        raise RuntimeError(cmd)
    return p.stdout

def harness():
    raw = run("cargo", "build", "--offline", "--locked", "--release", "-p", "exact-layout-grid",
              "--message-format=json", cwd=rust)
    deps = {}
    for line in raw.splitlines():
        if line.startswith("{"):
            for f in json.loads(line).get("filenames", []):
                if f.endswith(".rlib"):
                    deps[Path(f).stem[3:].split("-")[0]] = Path(f)
    return ["--edition=2021", "-O", "-Cpanic=abort", "-Clto=thin", *["-Ldependency="+str(d) for d in sorted({f.parent for f in deps.values()})],
            *["--extern="+n+"="+str(deps[n]) for n in ["exact_layout_grid", "exact_layout"]]]

def literal(h):
    return 'b"' + ''.join('\\x'+h[i:i+2] for i in range(0,len(h),2)) + '"'

def main():
    run("rustc", root/"oracle/harvest.rs", *harness(), "-o", work/"harvest", cwd=rust)
    raw = run(work/"harvest")
    (root/"oracle/vectors.tsv").write_text(raw)
    rows = raw.splitlines()
    suite = ["pub fn test_gd_identifiers() -> bool:", "\tfacets no_gc, fuel"]
    for row in rows:
        op, name, expected = row.split("\t")
        suite.append(f"\tif gd_valid_name({literal(name)})!={expected}: return false")
    suite.append("\treturn true\n")
    prod = Path("names/identifier.lsrk")
    proof = json.loads(run(laser, "verify", prod, "--lean", "--json"))
    assert proof["lean_certify_ok"]
    a = proof["lean_approved_sites"]
    evidence["rung1"] = dict(approved=a, residual=proof["lean_total_sites"]-a)
    raw = prod.read_text()
    for change in [False, True]:
        text = raw.replace("if first: return false", "if first: return true") if change else raw
        src = work / ("mutation.lsrk" if change else "test.lsrk")
        src.write_text(text+"\n"+"\n".join(suite))
        result = json.loads(run(laser, "test", src, "--json", reject=change))
        if change:
            assert result["failed"]
        else:
            assert result["ok"] and result["passed"] == 1
            evidence["rung2"] = dict(arms=result["arms"], vectors=len(rows), passed=result["passed"])
    evidence["rung2"]["mutations_refused"] = 1
    (root/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__ == "__main__":
    main()
