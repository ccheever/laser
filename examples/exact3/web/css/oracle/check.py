import exports
import site_cases
import traces
import motion
import sheet
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path as P

env = os.environ
work = P(env["TMPDIR"]).resolve()
mode = sys.argv[1] if len(sys.argv) > 1 else "check"
laser = env["LASER"]
evidence = dict(host=platform.platform(), compiler_pin=env["K_PIN"], rust_pin=env["EXACT3_PIN"])
stage = evidence["rung1"] = dict(commands=[])


def run(*args, reject=False, **kw):
    label = shlex.join(list(map(str, args)))
    for name in ["LASER", "TMPDIR", "CARGO_TARGET_DIR", "RUST_TREE", "HOME"]:
        if env.get(name):
            label = label.replace(env[name], "$"+name)
    print(label, flush=True)
    stage["commands"].append(label)
    p = subprocess.run(args, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, **kw)
    if bool(p.returncode) != reject:
        print(p.stdout[:2000], p.stdout[-4000:], flush=True)
        raise RuntimeError(label)
    return p.stdout


def source():
    print(run("python3", "../../base/refresh.py", "vendor/base"))
    for f in list(P("vendor/base").glob("*.lsrk"))+[P("../types.lsrk")]:
        shutil.copyfile(f, work/f.name)
    import providers
    providers.stage(work)
    imports, body = {}, [providers.plan()]
    for path in sorted(P(".").glob("*.lsrk")):
        for line in path.read_text().splitlines():
            if line.startswith("from "):
                mod, names = line.split(" import ")
                imports.setdefault(mod, set()).update(names.split(", "))
            else:
                body.append(line)
    import gesture
    body.append(gesture.provider())
    imports['from "plan_view.lsrk"'].add('web_view_str_is')
    head = [m+" import "+", ".join(sorted(names)) for m,names in imports.items()]
    return "\n".join(head+body)+"\n"


def verify(src):
    path = work/"webcss.lsrk"
    path.write_text(src)
    for target in ["native64", "wasm32"]:
        v = json.loads(run(laser, "verify", path, "--lean", "--target="+target, "--json"))
        assert v["ok"] and v["lean_certify_ok"]
        n = v["lean_approved_sites"]
        stage[target] = dict(approved=n, residual=v["lean_total_sites"]-n)
    run(laser, "build", path, "--lean", "--release", "--emit-abi", work, "--static-lib", work/"libwebcss.a")
    run(laser, "build", path, "--lean", "--release", "--target=wasm32", "-o", work/"webcss.wasm")


def harvest():
    rust = P(env["RUST_TREE"])/"web/src"
    css = (rust/"css_sheet.rs").read_text()
    if mode != "bench":
        stage["generated_sheet"]=traces.harvest(P(env["RUST_TREE"]),work,run,vectors,mode in ("check","differential","scoped"))
        site_cases.harvest(css,work,run,vectors)
        exports.harvest(P(env["RUST_TREE"]),work,run,vectors)
        motion.harvest(P(env["RUST_TREE"]),work,run,vectors)
        count=sheet.normal(css, work, run, vectors, mode in ("check","differential","scoped"))
        if count is not None: stage["generated_normalizations"],stage["reverse_order"]=count
    num = re.search(r"pub\(crate\) fn fmt_css_num.*?\n}", css, re.S)[0]
    inputs = re.findall(r'assert_eq!\(fmt_css_num\((.*?)\), "', css)
    assert inputs
    oracle = P("oracle/numbers.rs").read_text().replace("/* css_sheet tests */", ", ".join(inputs))
    (work/"numbers.rs").write_text(num+"\n"+oracle)
    run("rustc", "-O", "--edition=2021", "numbers.rs", "-o", "numbers", cwd=work)
    vectors("numbers", run(work/"numbers"))


def vectors(name, data):
    dest = P("oracle")/(name+".txt")
    if mode == "harvest":
        dest.write_text(data)
    assert dest.read_text() == data, name
    stage[name] = len(data.split("\n")[:-1])


def replay():
    lines = [P("oracle/replay.lsrk").read_text()]
    for i, row in enumerate(P("oracle/numbers.txt").read_text().split("\n")[:-1]):
        bits, want = row.split()
        lines.append(f'pub fn test_web_css_num_{i}() -> bool:\n\tfacets fuel\n\treturn web_css_test_number(bits: {bits}, want: b"{want}")')
    lines.append(P("oracle/motion.lsrk").read_text())
    lines.append(P("oracle/traces.lsrk").read_text())
    lines.append(P("oracle/seams.lsrk").read_text())
    traces.tests(lines)
    site_cases.tests(lines)
    exports.tests(lines)
    lines.append(P("oracle/motion_files.lsrk").read_text())
    motion.tests(lines)
    sheet.tests(lines)
    return "\n".join(lines)+"\n"


def test(src, reject=False):
    path = work/"replay.lsrk"
    tests = replay()
    path.write_text(src+"\n"+tests)
    t = json.loads(run(laser, "test", path, "--json", "--pilot-fuel", "200000000",
                       "--native-timeout-ms", "3600000", reject=reject))
    if reject:
        assert t["failed"] > 0
    else:
        assert t["ok"] and t["passed"] == tests.count("pub fn test_web_")
        assert t["test_report_version"] == 2 and not t["entry_errors"]
        entry, = t["entries"]
        assert P(entry["path"]) == path and entry["status"] == "complete"
        expected = re.findall(r"pub fn (test_web_\w+)\(", tests)
        assert sorted(row["name"] for row in entry["tests"]) == sorted(expected)
        assert all(row["status"] == "passed" for row in entry["tests"])
        stage["test_report_version"] = t["test_report_version"]
        stage["complete_entries"] = [path.name]
        assert t["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
        stage.update(passed=t["passed"], arms=t["arms"])
        print(t["passed"],t["arms"],flush=True)


assert mode in ("check", "differential", "scoped", "k", "harvest", "audit", "bench")
evidence["rustc"] = run("rustc", "--version").strip()
version=run(laser,"--version")
compiler=re.search(r"git=([0-9a-f]{40})",version)[1]
assert compiler==env["K_PIN"]
evidence["compiler_pin"]=compiler
src = source()
if mode not in ("k", "harvest", "audit"):
    verify(src)
stage = evidence["rung2"] = dict(commands=[])
if mode not in ("k", "audit"):
    harvest()
if mode == "bench":
    from bench import compare
    compare(work, run)
    sys.exit()
if mode == "harvest":
    sys.exit()
if mode != "audit":
    test(src)
if mode in ("check","differential","scoped"):
    from gates import gates
    stage["adapter_bypasses_refused"]=gates(work,run)
if mode == "k":
    sys.exit()
evidence["source_sha256"]=hashlib.sha256(src.encode()).hexdigest()
if mode!="audit":
    stage["wasm"]=json.loads(run("node","oracle/wasm.mjs",work/"webcss.wasm"))
    (work/"comparisons.json").write_text(json.dumps(evidence,indent=2)+"\n")

ok=True
if mode in ("check","scoped"):
    from integrate import exercise, stock
    integration=dict(commands=[])
    stock_ok=stock(work,integration)
    ok=exercise(work,integration,run,mode=="check") and stock_ok
    integration["passed"]=ok
    evidence["rung3" if ok and mode=="check" else "integration_attempt"]=integration
    (work/"integration-progress.json").write_text(json.dumps(integration,indent=2)+"\\n")

import audit
if mode=="audit":
    stage=dict(commands=[])
import guards
tests=replay()
audit.audit(stage,work,tests)
guards.verify(stage,work,tests)
if mode=="audit":
    sys.exit()
(work/"audit/evidence.json").write_text(json.dumps(evidence,indent=2)+"\\n")
P("evidence.json").write_text(json.dumps(evidence,indent=2)+"\\n")
sys.exit(0 if ok else 1)
