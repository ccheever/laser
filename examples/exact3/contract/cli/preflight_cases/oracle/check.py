import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

src = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
laser = os.environ["LASER"]
commands = []

def run(*cmd, cwd=work, log=None, allow=()):
    cmd = list(map(str, cmd))
    proc = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if log:
        (work/log).write_text(proc.stdout)
    commands.append({"cmd": " ".join(cmd), "exit": proc.returncode})
    if proc.returncode and proc.returncode not in allow:
        print(proc.stdout[-2400:])
        raise SystemExit(f"{cmd[0]} exited {proc.returncode}")
    return proc.stdout

def capture():
    rust = Path(os.environ["RUST_TREE"]).resolve()
    cli = rust/"contract/cli"
    tests = cli/"tests"
    os.environ.update(EXACT_ROOT=str(rust), CARGO_MANIFEST_DIR=str(cli),
                      CAPTURE=str(work/"vectors.jsonl"))
    log = run("cargo","test","--offline","--locked","-p","contract","--test","preflight",
              "--test","it","--no-run","--message-format=json",cwd=rust,log="cargo.log")
    artifacts = [json.loads(s) for s in log.splitlines() if s.startswith('{"reason":"compiler-artifact"')]
    libs = {}
    for a in artifacts:
        for f in a["filenames"]:
            if f.endswith(".rlib"):
                libs[a["target"]["name"]] = f
        if a["target"]["name"] == "contract" and a["executable"]:
            os.environ["CARGO_BIN_EXE_contract"] = a["executable"]
    flags = []
    for folder in sorted(map(str,Path(os.environ["CARGO_TARGET_DIR"]).glob("debug/build/*/*/out"))):
        flags.extend(["-L", "dependency="+folder])
    for name in ("contract","serde_json","exact_plan","sha2"):
        flags.extend(["--extern",name+"="+libs[name]])
    unit = (tests/"preflight.rs").read_text().split('#[path = "preflight/local.rs"]')[0]
    unit = re.sub(r'include_str!\(\s*"',lambda m: f'include_str!("{tests}/', unit)
    site = '        assert_eq!(\n            output.status.code()'
    assert unit.count(site)==1
    unit = unit.replace(site, '        capture::command(&self.0, args, &output);\n'+site)
    unit += '\nmod capture {\n'+(src/"oracle/capture.rs").read_text().replace("fn command(", "pub(super) fn command(")+'\n}\n'
    (work/"harvest.rs").write_text(unit)
    run("rustc","--edition=2024","--test","harvest.rs",*flags,"-o","harvest")
    (work/"vectors.jsonl").write_text("")
    out = run(work/"harvest","--test-threads=1","seeded_order","no_imports_still_refuse_an_unused_package_roster",
              cwd=cli,log="capture.log")
    print(out[-300:])
    return [json.loads(s) for s in (work/"vectors.jsonl").read_text().splitlines()]

def literal(data):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in data)+'"'

def pack(rows):
    data = bytearray()
    for r in rows:
        path = b"".join(x.encode()+b"\0" for x in Path(r["file"]).parts)
        name = b"\1"+r["name"].encode() if "name" in r else b""
        for field in (r["code"].encode(),path,r["pointer"].encode(),r["remedy"].encode(),name):
            data.extend(len(field).to_bytes(4,"little"))
            data.extend(field)
    return data

def replay(vectors):
    lines = [(src/"order.lsrk").read_text()]
    count = 0
    for v in vectors:
        if "rows" not in v: continue
        rows, want = v["rows"],v["order"]
        size = max(1,len(rows))
        lines.extend([f'pub fn test_cli_preflight_cases_entry_{count}() -> bool:',
            f'\tvar offsets: FixedArray[u32,{size}]=fixed_new()',
            f'\tvar dst: FixedArray[u32,{size}]=fixed_new()',
            f'\tlet n=cli_preflight_cases_order(data: {literal(pack(rows))}, edit offsets: offsets.as_mut_slice(), edit dst: dst.as_mut_slice())',
            f'\tif n!={len(want)}: return false'])
        lines.extend(f'\tif dst[{i}]!={k}: return false' for i,k in enumerate(want))
        lines.append('\treturn true')
        count+=1
    (work/"replay.lsrk").write_text('\n'.join(lines)+'\n')
    result=json.loads(run(laser,"test","replay.lsrk","--json",log="replay.json"))
    assert result["ok"] and result["passed"]==count and all(e["status"]=="complete" for e in result["entries"])
    return count

def main():
    os.chdir(work)
    compiler=run(laser,"--version").strip()
    assert os.environ["K_PIN"] in compiler
    evidence=dict(compiler=compiler, exact3=os.environ["EXACT3_PIN"], host=platform.platform(),
                  rustc=run("rustc","--version").strip(), commands=commands)
    shutil.copyfile(src/"order.lsrk",work/"order.lsrk")
    report=run(laser,"verify","order.lsrk","--lean","--target=native64",log="verify.log")
    approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',report).groups())
    evidence["lean"]=dict(approved=approved,residual=total-approved)
    vectors=capture()
    evidence["three_arm_tests"]=replay(vectors)
    for command in commands:
        for key, name in ((work,"TMPDIR"),(Path(laser),"LASER"),(Path(os.environ["CARGO_TARGET_DIR"]),"CARGO_TARGET_DIR")):
            command["cmd"]=command["cmd"].replace(str(key),"$"+name)
    (src/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    print(evidence["three_arm_tests"], "three-arm comparisons")

if __name__=="__main__":
    main()
