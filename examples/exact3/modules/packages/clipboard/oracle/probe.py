"""Seed one early return per generated entry, only in a disposable second build."""
import collections
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

# Returning a successful default can be indistinguishable on the public
# surface (Drop, an empty result or the same target). Check the number of
# successful K completions for that test as well as its Rust assertions.
# Keep outputs well-formed across non-unwinding C calls.
returns = {
    "clip_code": 'dst[..2].copy_from_slice(b"OK"); return Ok(2);',
    "clip_bridge": "return Ok(3u64<<32);",
    "clip_reserve": "return Ok(8192);",
    "clip_utf8_window": "return Ok(-1);",
}
extra = r'''
#[test]
fn bridge_requests() {
    assert_eq!(exception_class(),"java/lang/IllegalArgumentException");
    let (action,bytes)=dispatch(b"<b>x",true,false);
    assert_eq!(action,5u64<<32);
    assert_eq!(bytes.unwrap(),b"<b>x</b>");
    let (action,bytes)=dispatch(b"bad",true,true);
    assert_eq!(action,(6u64<<32)|2);
    assert!(bytes.is_none());
}
#[test]
fn oversized_number_precedence() {
    let mut v = vec![serde_json::Value::from(255); 65537];
    assert_eq!(crate::oversized_numbers(1u64 << 32, &v), 5);
    *v.last_mut().unwrap() = serde_json::Value::from(256);
    assert_eq!(crate::oversized_numbers(1u64 << 32, &v), 6);
}
#[test]
fn invalid_utf8_precedes_the_cap() {
    let mut v=vec![b'x';crate::MAX_CLIPBOARD_BYTES+1];
    assert_eq!(sanitize_html_bytes(&v),Err(ExactClipboardStatus::PayloadTooLarge));
    *v.last_mut().unwrap()=255;
    assert_eq!(sanitize_html_bytes(&v),Err(ExactClipboardStatus::InvalidUtf8));
}
'''

def instrument(text, names):
    def rewrite(m):
        name=m[1]
        names.add(name)
        skip=returns.get(name,"return Ok(Default::default());")
        start=m[0].index("{")+1
        return m[0][:start]+'''
    eprintln!("ENTER '''+name+'''");
    static FIRST:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(true);
    if std::env::var("CLIP_SKIP").ok().as_deref()==Some("'''+name+'''") &&
       FIRST.swap(false,std::sync::atomic::Ordering::SeqCst) {
        eprintln!("BYPASS '''+name+'''");
        '''+skip+'''
    }
'''+m[0][start:].replace("    Ok(out_ret)",'    eprintln!("COMPLETED '+name+'");\n    Ok(out_ret)')
    return re.sub(r"^pub fn (clip_\w+)\([^\n]*\{.*?^}",rewrite,text,flags=re.M|re.S)

def audit(crate, tree, work, env, stage):
    names=set()
    kernel=crate/"src/kernel.rs"
    ffi=crate/"src/ffi.rs"
    original=kernel.read_text()
    shim=ffi.read_text()
    try:
        kernel.write_text(instrument(original,names))
        ffi.write_text(shim+extra)
        assert names==set(re.findall(r"^pub fn (clip_\w+)\(",original,re.M)) and names
        cmd=["cargo","test","--offline","--locked","-p","exact-pkg-clipboard",
             "--lib","--features","jni","--no-run","--message-format=json"]
        stage["commands"].append(" ".join(cmd))
        built=subprocess.run(cmd,cwd=tree,env=env,text=True,capture_output=True)
        if built.returncode:
            raise SystemExit(built.stderr+''.join(json.loads(s).get("message",{}).get("rendered","") for s in built.stdout.splitlines()))
        exe,=[e["executable"] for e in map(json.loads,built.stdout.splitlines())
              if e.get("executable") and e["target"]["name"]=="exact_pkg_clipboard"]
        def execute(case,skip=""):
            with tempfile.TemporaryDirectory(dir=work) as tmp:
                r=subprocess.run([exe,case,"--exact","--nocapture","--test-threads=1"],
                                 cwd=crate,env=dict(env,TMPDIR=tmp,CLIP_SKIP=skip),
                                 text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=90)
            assert r.returncode in (0,101), (case,skip,r.returncode,r.stdout[-500:])
            assert "running 1 test" in r.stdout and (not skip or "BYPASS "+skip in r.stdout)
            entered=collections.Counter(re.findall(r"ENTER (clip_\w+)",r.stdout))
            hits=collections.Counter(re.findall(r"COMPLETED (clip_\w+)",r.stdout))
            return r.returncode, hits, entered
        cases=stage["cases"]+["ffi::bridge_requests","ffi::invalid_utf8_precedes_the_cap","ffi::oversized_number_precedence"]
        baseline={}
        for case in cases:
            code, hits, entered=execute(case)
            assert code==0 and entered==hits,case
            baseline[case]=hits
        controls=[c for c in stage["cases"] if not baseline[c]]
        assert controls==["tests::seeded_unsafe_markup_is_refused_by_the_markup_check"],controls
        source=(crate/"src/tests.rs").read_text()
        samples=re.search(r"for leaked in (\[.*?\]) \{",source,re.S)[1]
        inputs=json.loads(re.sub(r",\s*\]$","]",samples))
        corpus=[json.loads(row) for row in Path("oracle/vectors.jsonl").read_text().splitlines()]
        assert inputs and set(inputs)<={row[1] for row in corpus if row[0]=="html"}
        reached=set().union(*(hits.keys() for hits in baseline.values()))
        assert reached==names,("missing runtime calls",names-reached)
        refused={}
        for name in sorted(names):
            # Prefer a non-FFI case whenever there is one.
            options=[c for c,h in baseline.items() if h[name]]
            case=min(options,key=lambda c: ("c_abi" in c or "apple_writer" in c,
                                             "seeded" in c, "at_the_cap" in c, sum(baseline[c].values())))
            code,hits,entered=execute(case,name)
            assert code or hits[name]<entered[name],(name,case,hits[name],entered[name])
            refused[name]=dict(case=case,reason="assertion" if code else "missing completion")
        stage["skip_audit"]=dict(command="python3 -B oracle/boundary.py",refused=refused,
           original_cases_calling_k=[c for c in stage["cases"] if baseline[c]],
           completed_by_case={case:dict(sorted(hits.items())) for case,hits in baseline.items()},
           original_controls_without_calls=controls, markup_inputs_replayed=len(inputs),
           additional_probes=cases[len(stage["cases"]):])
        print(len(refused),"adapter bypasses refused",flush=True)
    finally:
        kernel.write_text(original)
        ffi.write_text(shim)
