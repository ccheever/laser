"""Preserve Swift file order, Rust source edits and the original process assertions."""
import json, os, re, subprocess, sys, hashlib
from pathlib import Path

def extract(tests, work):
    parts=[]
    script=[]
    for name in ("multiline","recycled_label"):
        s=(tests/"typography"/(name+".rs")).read_text()
        code=s[s.index("const HARNESS:" if name=="multiline" else "const RECYCLED_LABEL_HARNESS:"):]
        cases=re.findall(r'#\[ignore = .*?\]\nfn (\w+)\(',code)
        head,body=code.split("#[test]",1)
        body="#[test]"+body
        body=re.sub(r'#\[test\]\n#\[ignore = [^\n]*\]\n','',body)
        body=body.replace(".replacen(", ".first(").replace(".replace(", ".seeded(")
        if name=="multiline":
            shim='fn compile_swift(f:&[&Path],o:&Path){stage(f,&["TYPOGRAPHY","NATIVE_HINTS"],o)}'
            sequence=re.findall(r'(?:contains\(|^\s*)"(MULTILINE_LINE_HEIGHT_MEASURE_PASSED|SELECTION_BOUNDS_PASSED|FAIL: [^"]+|bad (?:selection bounds|custom break|projected selection))"',body,re.M)
            for msg in sequence:
                if msg=="FAIL: height mismatch":msg="exit status: 2 "+msg
                script.append((msg.endswith("_PASSED"),msg))
                if msg=="bad projected selection":script.append((False,msg))
        else:
            shim='use super::stage as compile_swift;'
            for msg in re.findall(r'\.contains\("([^"]+)"\)',body[body.index("let stdout = run"):]):
                script.append((msg.endswith("_PASSED"),msg))
        parts.append("mod "+name+" { use super::*;\n"+shim+"\n"+head+body+
                     "\npub fn collect(){"+''.join(c+"();" for c in cases)+"}}\n")
    rust='const SCRIPT:&[(bool,&str)]=&['+','.join('('+str(ok).lower()+','+json.dumps(msg)+')' for ok,msg in script)+'];\n'
    (work/"probes.inc").write_text(rust+"\n".join(parts))
    (work/"probes.rs").write_bytes(Path("oracle/probes.rs").read_bytes())

def capture(tests, work, args, run):
    extract(tests,work)
    run(args+["probes.rs","-o","probes"])
    rows=[json.loads(s) for s in run(["./probes"]).splitlines()]
    builds=[r for r in rows if r[0]=="build"]
    changes={r[1]:r for r in rows if r[0]=="change"}
    markers=[r for r in rows if r[0]=="marker"]
    assert len(builds)==len(markers)==len(changes)+3
    for _,i,names,defines,binary in builds:
        assert markers[i][3]==binary
        files=[(work/f"swift/{i}"/name).read_bytes() for name in names]
        if i in changes: assert changes[i][-1].encode() in files
        yield ["build",i,names,defines,binary,[hashlib.sha256(src).hexdigest() for src in files]]
        if i in changes: yield changes[i]
        yield markers[i]

def compile_swift(work, rows):
    if sys.platform!="darwin": return dict(skipped="iOS Simulator SDK requires macOS")
    sdk=subprocess.check_output(["xcrun","--no-cache","--sdk","iphonesimulator","--show-sdk-path"],text=True).strip()
    arch=os.uname().machine
    env=dict(os.environ, HOME=str(work/"swift"),CLANG_MODULE_CACHE_PATH=str(work/"swift/cache"),
             SWIFT_MODULECACHE_PATH=str(work/"swift/cache"))
    results=[]
    for kind,i,names,defines,binary,*_ in [r for r in rows if r[0]=="build"]:
        wd=work/f"swift/{i}"
        args=["xcrun","--no-cache","swiftc","-j","1","-parse-as-library","-sdk",sdk,
              "-target",arch+"-apple-ios16.0-simulator","-swift-version","5",
              *[word for d in defines for word in ("-D",d)],*names,"-o",binary]
        p=subprocess.run(args,capture_output=True,text=True,cwd=wd,env=env)
        result=dict(index=i,binary=binary,exit=p.returncode)
        if p.returncode:
            result["output"]=(p.stdout+p.stderr)[-1600:].replace(str(work),"$WORK")
        print(result,flush=True)
        results.append(result)
    return dict(sdk=Path(sdk).name,command="xcrun swiftc -j 1 -parse-as-library -sdk SDK -target ARCH-apple-ios16.0-simulator -swift-version 5 [defines] [files] -o BINARY",results=results)

if __name__=="__main__":
    from check import work,tests,libraries,run
    rows=list(capture(tests,work,libraries(),run))
    (work/"probes.jsonl").write_text(''.join(json.dumps(r,ensure_ascii=False)+"\n" for r in rows))
    print(len(rows),"probe vectors",flush=True)
    result=compile_swift(work,rows)
    (Path(os.environ["TYPO_OUT"])/"swift.json").write_text(json.dumps(result,indent=2)+"\n")
    assert all(r["exit"]==0 for r in result.get("results",[]))
