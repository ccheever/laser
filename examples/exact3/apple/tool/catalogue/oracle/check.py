"""Compare the original catalogue entry points with the K library."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

root = Path.cwd().parent
sys.path.insert(0, str(root / "oracle"))
import compiler_guard
import recipe_tests

work = Path(os.environ["AT_WORK"]).resolve()
tree = work / "exact3"
vectors = Path("oracle/vectors.jsonl")
env = os.environ.copy()
if env.get("AT_SDKROOT"):
    env["SDKROOT"] = env["AT_SDKROOT"]


def source():
    return "\n".join(Path(x).read_text() for x in Path("order").read_text().splitlines())


def cases():
    rows = [json.loads(line) for line in vectors.read_bytes().splitlines()]
    assert {r["entry"] for r in rows if "entry" in r} == set(range(5))
    result = []
    for i, r in enumerate(rows):
        if "argv" in r:
            result.append(recipe_tests.case(i,r))
            continue
        message = r["message"].encode()
        n, entry = len(message), r["entry"]
        text = 'b"' + ''.join(f"\\x{v:02x}" for v in message) + '"'
        call = f"at_catalogue_remote(entry: {entry}, edit result: words.as_mut_slice().take_mut(2), edit dst: buf.as_mut_slice().take_mut("
        result.append(f"""pub fn test_at_catalogue_{i}() -> bool:
	facets fuel
	var words: FixedArray[u32, 3]=fixed_new()
	var buf: FixedArray[u8, {n+1}]=fixed_new()
	for j in 0..<3: words[j]=81
	for j in 0..<{n+1}: buf[j]=62
	for j in 0..<{n}:
		if {call}j))!=-{n}: return false
	if at_catalogue_remote(entry: {entry}, edit result: words.as_mut_slice().take_mut(1), edit dst: buf.as_mut_slice())!=0: return false
	for j in 0..<3:
		if words[j]!=81: return false
	for j in 0..<{n+1}:
		if buf[j]!=62: return false
	if {call}{n}))!={n}: return false
	if buf[{n}]!=62 or words[2]!=81: return false
	return words[0]=={r['tag']} and words[1]==0 and buf.as_slice().eq_at(0,{text})
""")
    result.append("""pub fn test_at_catalogue_invalid() -> bool:
	facets fuel
	var words: FixedArray[u32, 2]=fixed_new()
	var dst: FixedArray[u8, 64]=fixed_new()
	words[0]=91
	dst[0]=93
	if at_catalogue_remote(entry: 5, edit result: words.as_mut_slice(), edit dst: dst.as_mut_slice())!=0: return false
	if at_catalogue_remote(entry: 4294967295, edit result: words.as_mut_slice(), edit dst: dst.as_mut_slice())!=0: return false
	return words[0]==91 and dst[0]==93
""")
    result.append(recipe_tests.malformed())
    return "\n".join(result), len(result)


def native(folder, strict=True):
    tests, n = cases()
    shutil.copyfile(root / "types.lsrk", folder / "types.lsrk")
    (folder/"catalogue_test.lsrk").write_text(source()+"\n"+tests)
    proc = subprocess.run([env["LASER"], "test", "catalogue_test.lsrk"], cwd=folder, env=env,
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if strict:
        (folder/"native.log").write_text(proc.stdout)
        print(proc.stdout[:700], flush=True)
    if proc.returncode or f"{n}/{n} passed" not in proc.stdout or "3-arm parity" not in proc.stdout:
        raise SystemExit(1)
    return n


def build(name, args):
    cmd = [env["LASER"], "build", name, "--release", "--lean", *args]
    p = subprocess.run(cmd, cwd=work, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work/(name+".log")).write_text(p.stdout)
    if p.returncode:
        raise RuntimeError(p.stdout[:1550])
    m = re.search(r"LEAN (\d+)/(\d+)", p.stdout)
    ok, all_sites = map(int, m.groups())
    return dict(command=" ".join(["laser", *cmd[1:]]), approved=ok, residual=all_sites-ok)


def rust(linked):
    name = "at_catalogue_linked" if linked else "at_catalogue_reference"
    target = tree / "apple/tool/examples" / (name+".rs")
    original = Path("oracle/reference.rs").read_text()
    if linked:
        module = tree / "apple/tool/src/build/at_catalogue_remote.rs"
        shutil.copyfile("oracle/adapter/remote.rs", module)
        original = original.replace("build/catalogue_remote.rs", "build/at_catalogue_remote.rs")
        original += '\n#[path = ' + json.dumps(str(work/"abi/catalogue.rs")) + '] mod at_bridge;\n'
    build_dir = tree/"apple/tool/src/build"
    original += Path("oracle/recipes.rs").read_text()
    tests = (build_dir/"catalogue_tests.rs").read_text()
    a = tests.index("    let override_config = format!(", tests.index("fn catalogue_local_compile_keeps_"))
    b = tests.index("    let mut seed = args.clone();",a)
    seed = "{\n"+tests[a:b]+'    recipe_input("workspace",args);\n}'
    (target.parent/"at_catalogue_seed.in").write_text(seed)
    if linked:
        original += Path("oracle/adapter/recipes.rs").read_text()
    else:
        body = (build_dir/"catalogue.rs").read_text()
        for begin, end in [("fn cargo_options_end(", "pub(super) fn force_build_directory("),
                           ("fn flag<'a>(", "#[cfg(test)]")]:
            start = body.index(begin)
            original += body[start:body.index(end,start)]
        original += Path("oracle/recipe_reference.rs").read_text()
    target.write_text(original)
    cmd = ["cargo","rustc","--offline","--locked","-p","exact-apple-tool","--example",name,
           "--message-format=json","--","-C","opt-level=3","-C","debug-assertions=no"]
    if linked:
        cmd += ["-L",f"native={work}","-l","static=catalogue"]
    proc = subprocess.run(cmd, cwd=tree, capture_output=True, text=True)
    stream = [json.loads(line) for line in proc.stdout.splitlines()]
    log = work/(name+".log")
    log.write_text(proc.stderr + "\n".join(line["message"]["rendered"] for line in stream
                                            if line["reason"]=="compiler-message"))
    if proc.returncode:
        raise RuntimeError(log.read_text()[-1850:])
    binary, = [line["executable"] for line in stream if line.get("executable") and line["target"]["name"]==name]
    actual = subprocess.check_output([binary], cwd=tree)
    (work/(name+".jsonl")).write_bytes(actual)
    return actual, " ".join(cmd).replace(str(work),"$AT_WORK")


def mutations():
    results = {}
    for unit in Path("order").read_text().splitlines():
        output = work/(unit+".tsv")
        output.unlink(missing_ok=True)
        cmd = ["kmutate", "catalogue/"+unit, "--root", ".", "--seed", "1",
               "--max", "1000", "--jobs", "1", "--out", output, "--run",
               'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cd catalogue && python3 -B oracle/check.py once']
        status = subprocess.call(cmd, cwd=root)
        if status not in (0, 1):
            raise RuntimeError("mutation runner failed")
        rows = list(csv.DictReader(output.open(), delimiter="\t", quoting=csv.QUOTE_NONE))
        def key(r):
            return tuple(r[col] for col in ("file", "line", "was", "became"))
        known = csv.DictReader(Path("mutation-survivors.tsv").open(), delimiter="\t", quoting=csv.QUOTE_NONE)
        allowed = Counter(key(r) for r in known if r["file"]=="catalogue/"+unit and r["reason"].strip())
        actual = Counter(key(r) for r in rows if r["result"]=="SURVIVED")
        if not 0 < len(rows) < 1000 or any(r["result"] not in ("refused", "SURVIVED") for r in rows):
            raise RuntimeError("invalid or incomplete mutation run: "+unit)
        if actual != allowed:
            raise RuntimeError((actual-allowed,allowed-actual))
        results[unit] = dict(seeded=len(rows), refused=len(rows)-sum(actual.values()),
                             equivalent=sum(actual.values()),source_sha256=hashlib.sha256(Path(unit).read_bytes()).hexdigest())
    return results


def main():
    if sys.argv[1:]==["once"]:
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            native(Path(tmp), False)
        return
    if sys.argv[1:] not in ([], ["build"], ["harvest"]):
        raise SystemExit("usage: ./check.sh [build|harvest]")
    pin = compiler_guard.identity()
    if sys.argv[1:]!=["build"]:
        subprocess.run([sys.executable,"-B","oracle/workspace.py"], cwd=root, check=True)
        data, ref = rust(False)
        if sys.argv[1:]==["harvest"]:
            print(work/"at_catalogue_reference.jsonl")
            return
        assert data == vectors.read_bytes(), "original catalogue vectors changed"
    shutil.copyfile(root/"types.lsrk", work/"types.lsrk")
    (work/"catalogue.lsrk").write_text(source())
    lib = build("catalogue.lsrk", ["--static-lib", "libcatalogue.a","--emit-abi", "abi"])
    n = native(work)
    tests, _ = cases()
    (work/"catalogue_wasm.lsrk").write_text(source()+"\n"+tests.replace("pub fn test_", "@export_abi\npub fn test_"))
    wasm = build("catalogue_wasm.lsrk", ["--target=wasm32","-o","catalogue.wasm"])
    subprocess.run(["node",root/"oracle/wasm.js",work/"catalogue.wasm",str(n)],check=True)
    compiler_guard.verify(pin)
    if sys.argv[1:]:
        return
    actual, adapter = rust(True)
    assert actual == data, "linked result does not match Rust"
    matrix = mutations()
    compiler_guard.verify(pin)
    results = dict(**pin, exact3_pin=env["EXACT3_PIN"],
                   scope="Non-Unix module compiled by path on the build host, plus Unix archive paths and Cargo flag helpers. No archive command executed.",
                   library=lib, wasm=wasm, commands=[ref, adapter, "laser test catalogue_test.lsrk",
                   f"node ../oracle/wasm.js catalogue.wasm {n}"], vectors=len(data.splitlines()),
                   sha256=hashlib.sha256(data).hexdigest(), native=n, wasm_passed=n,
                   linked=len(actual.splitlines()), kmutate=matrix, rung3=False)
    Path("evidence.json").write_text(json.dumps(results,indent=2)+"\n")


if __name__=="__main__":
    main()
