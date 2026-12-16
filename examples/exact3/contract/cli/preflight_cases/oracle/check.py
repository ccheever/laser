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

def capture(rust, prefix):
    from fixtures import normalize,read_vectors
    from suites import outcomes
    file=work/(prefix+".jsonl")
    cli = rust/"contract/cli"
    tests = cli/"tests"
    os.environ.update(EXACT_ROOT=str(rust), CARGO_MANIFEST_DIR=str(cli),
                      CAPTURE=str(file))
    log = run("cargo","test","--offline","--locked","-p","contract","--test","preflight",
              "--test","it","--no-run","--message-format=json",cwd=rust,log=prefix+"-cargo.log")
    artifacts = [json.loads(s) for s in log.splitlines() if s.startswith('{"reason":"compiler-artifact"')]
    libs = {}
    for a in artifacts:
        for f in a["filenames"]:
            if f.endswith(".rlib"):
                libs[a["target"]["name"]] = f
        if a["target"]["name"] == "contract" and a["executable"]:
            os.environ["CARGO_BIN_EXE_contract"] = a["executable"]
    flags = ["-L","dependency="+str(work)] if prefix=="adapter" else []
    for folder in sorted({str(Path(f).parent) for a in artifacts for f in a["filenames"] if f.endswith((".rlib",".so",".dylib"))}):
        flags.extend(["-L", "dependency="+folder])
    for name in ("contract","serde_json","exact_plan","sha2","libc","contract_syntax","contract_lower"):
        flags.extend(["--extern",name+"="+libs[name]])
    unit = (tests/"preflight.rs").read_text().split('#[path = "preflight/local.rs"]')[0]
    unit=unit.replace("std::fs::write(self.0.join(name), text).unwrap();",
        'if name.ends_with(".contract") { capture::lexical(text); }\n        std::fs::write(self.0.join(name), text).unwrap();')
    def module(name, path):
        body=(tests/path).read_text()
        body=re.sub(r'contract::(?:Manifest::)?(read_diagnostics|publish_plan|admit_saved_web_plan|compile|compile_warned|compile_path_all_warned|compile_path_source_all)\(',r'crate::capture::\1(',body)
        if name=="miswiring":
            # The stock test aborts at unwrap_err before the last loop.
            # Execute those additional inputs in a separate harness test.
            a=body.index("fn a_template_location_names_its_path()")
            b=body.index("    for (location, write)",a)
            c=body.index("    // No route, or text",b)
            d=body.index("\n}",c)
            body+='\n#[test]\n'+body[a:b].replace("a_template_location_names_its_path","remaining_template_inputs")+body[c:d+2]
        body=re.sub(r'include_str!\(\s*"', lambda m:f'include_str!("{(tests/path).parent}/',body)
        return f'\nmod {name} {{\n'+body+'\n}\n'
    unit = re.sub(r'include_str!\(\s*"',lambda m: f'include_str!("{tests}/', unit)
    for name,path in [("regressions","preflight/regressions.rs"),("miswiring","it/miswiring.rs"),("refusal_remedies","it/refusal_remedies.rs")]:
        unit+=module(name,path)
    site = '        assert_eq!(\n            output.status.code()'
    assert unit.count(site)==1
    unit = unit.replace(site, '        capture::command(&self.0, args, &output);\n'+site)
    unit += '\nmod capture {\n'+(src/"oracle/capture.rs").read_text().replace("fn command(", "pub(super) fn command(")+'\n}\n'
    (work/"harvest.rs").write_text(unit)
    (work/"dependencies.args").write_text("\n".join(flags)+"\n")
    run("rustc","--edition=2024","--test","harvest.rs","@dependencies.args","-o","harvest",log="link.log")
    file.write_text("")
    out = run(work/"harvest","--test-threads=1",
              cwd=cli,log=prefix+"-capture.log",allow=(101,))
    return normalize(read_vectors(file)),outcomes(out)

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
    lines = [(src/"order.lsrk").read_text(),(src/"oracle/order_bounds.lsrk").read_text()]
    count = 1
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
    assert result["ok"] and result["passed"]==count and len(result["entries"])==1
    assert result["entries"][0]["status"]=="complete"
    assert result["arms"]==["native-o3","native-asan-ubsan","pilot"]
    return count

def main():
    if sys.argv[1:]==["bench"]:
        from bench import benchmark
        benchmark()
        return
    from build import providers
    from fixtures import read_vectors
    from replays import replays
    from compare import assembled
    import hashlib
    for var in ("PF_TRACE","PF_FAULT"): os.environ.pop(var,None)
    compiler=run(laser,"--version").strip()
    assert os.environ["K_PIN"] in compiler
    evidence={"compiler":compiler, "host":platform.platform(), "commands":commands}
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    if sys.argv[1:]==["k"]:
        evidence["native"]=providers()
        replays(read_vectors(src/"oracle/vectors.jsonl"),evidence)
        return
    assert not sys.argv[1:]
    rust=Path(os.environ["RUST_TREE"]).resolve()
    evidence.update(exact3=os.environ["EXACT3_PIN"],rustc=run("rustc","--version").strip())
    import csv
    with (src/"coverage.csv").open() as f:
        rows=list(csv.DictReader(f))
    recorded={r["rust_path"]:int(r["rust_lines"]) for r in rows}
    measured={file:(rust/file).read_bytes().count(b"\n") for file in recorded}
    assert len(rows)==len(recorded) and measured==recorded
    evidence["lines"]=measured
    initial=dict(os.environ)
    vectors=assembled(evidence)
    os.environ.clear()
    os.environ.update(initial)
    replays(vectors,evidence)
    evidence["vectors"]=dict(total=len(vectors),sha256=hashlib.sha256((work/"normalized.jsonl").read_bytes()).hexdigest(),
        **{k:sum(k in row for row in vectors) for k in ("args","kind","lex","manifest","rows","publish","saved")})
    evidence["rungs"]={"1":"native and wasm Lean reports","2":"three-arm component comparisons only",
                       "3":"blocked by stock failure and Rust producers"}
    for command in commands:
        for key, name in ((work,"TMPDIR"),(Path(laser),"LASER"),(target,"CARGO_TARGET_DIR"),
                          (src,"GROUP"),(src.parents[1],"CONTRACT"),(rust,"RUST_TREE")):
            command["cmd"]=command["cmd"].replace(str(key),"$"+name)
    (work/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    print("Integration",evidence["integration"])
