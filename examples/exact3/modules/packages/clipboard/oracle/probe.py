"""Skip every call of one generated entry at a time, only in a disposable second build."""
import collections
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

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
#[test]
fn exact_html_loan() {
    let buf=sanitize_html_bytes(b"hi").unwrap();
    assert_eq!(buf,b"hi");
    assert_eq!(buf.capacity(),2);
}
#[test]
fn checksum() {
    assert_eq!(crate::crc32_ieee(b"123456789"),0xcbf43926);
}
'''
extras = {"ffi":extra, "apple_writer":r'''
#[test]
fn both_targets() {
    assert_eq!(apple_target(false),Target::Ios);
    assert_eq!(apple_target(true),Target::Macos);
}
''', "writer":r'''
thread_local! {
    static CLOSED: std::cell::Cell<Option<[u64;6]>>=const { std::cell::Cell::new(None) };
}
#[test]
fn closing_cancels_pending() {
    let mut w=ClipboardWriter::open(1,2,Target::Ios,true).unwrap();
    let id=w.begin("hello",true).unwrap();
    w.close();
    assert_eq!((w.0[2],w.0[4]),(0,0));
    assert!(!w.finish(id,true));
    assert_eq!(w.begin("later",true),None);
    let mut active=ClipboardWriter::open(1,2,Target::Ios,true).unwrap();
    active.begin("pending",true).unwrap();
    drop(active);
    let saved=CLOSED.with(|v|v.take()).unwrap();
    assert_eq!((saved[2],saved[4]),(0,0));
}
''', "native":r'''
#[test]
fn generated_session() {
    let e=RealClipboardEdge::new(std::env::temp_dir());
    let suffix=e.tag.strip_prefix(&format!("{}-",std::process::id())).unwrap();
    assert_eq!(suffix.len(),16);
    assert!(suffix.bytes().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
}
#[test]
fn retained_results() {
    let mut h=ClipboardNativeHost::new_real(std::env::temp_dir());
    h.retain_resumed(vec![(42,Ok(Json::Bool(true))),(19,Ok(Json::Null))]);
    h.retain_wake((11,LeaseId(23)));
    assert_eq!(h.take_unclaimed_wakes(),vec![(11,LeaseId(23))]);
    assert_eq!(h.take_resumed().into_iter().map(|(id,_)|id).collect::<Vec<_>>(),vec![42,19]);
    assert!(h.take_resumed().is_empty() && h.take_unclaimed_wakes().is_empty());
}
#[test]
fn projected_text() {
    let mut e=RealClipboardEdge::new(std::env::temp_dir());
    e.write_html("<p>a&amp;b</p><br>c").unwrap();
    assert_eq!(e.read_text().as_deref(),Some("a&b\n\nc"));
}
''', "lib":r'''
#[test]
fn tracker_retention() {
    let mut t=ClipboardTempTracker::default();
    for n in (0..4096).rev() {
        t.track(format!("x\0/{n:05}").into(), n);
    }
    assert_eq!(t.paths().len(),4096);
    assert!(t.rows[t.rows[0] as usize + 3] <= 17);
    assert_eq!(t.sweep_expired(2047),2048);
    assert_eq!(t.paths()[0],Path::new("x\0/02048"));
    assert_eq!(t.destroy(),2048);
}
'''}

# Two negative controls reproduce both auditors' call-and-ignore adapters.
# Only the disposable test build includes this stock module.
controls_rs = r'''
pub fn crc32_ieee(data:&[u8])->u32 {
    let answer=checked_crc(data);
    if std::env::var("CLIP_FALLBACK").as_deref()==Ok("clip_crc") {
        return reference::crc32_ieee(data);
    }
    answer
}
pub(crate) fn plain_text(text:&str)->String {
    let answer=checked_plain(text);
    if std::env::var("CLIP_FALLBACK").as_deref()==Ok("clip_plain") {
        return reference::plain_text(text);
    }
    answer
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
    if std::env::var("CLIP_SKIP").ok().as_deref()==Some("'''+name+'''") {
        eprintln!("BYPASS '''+name+'''");
        '''+skip+'''
    }
'''+m[0][start:].replace("    Ok(out_ret)",'    eprintln!("COMPLETED '+name+'");\n    Ok(out_ret)')
    return re.sub(r"^pub fn (clip_\w+)\([^\n]*\{.*?^}",rewrite,text,flags=re.M|re.S)

def audit(crate, tree, work, env, stage):
    names=set()
    kernel=crate/"src/kernel.rs"
    original=kernel.read_text()
    saved={name:(crate/"src"/(name+".rs")).read_text() for name in [*extras,"sanitize"]}
    try:
        kernel.write_text(instrument(original,names))
        additional=[]
        for name,snippet in extras.items():
            src=saved[name]
            if name=="writer":
                src=src.replace("self.close();","self.close(); CLOSED.with(|v|v.set(Some(self.0)));")
            (crate/"src"/(name+".rs")).write_text(src+snippet)
            additional.extend(("" if name=="lib" else name+"::")+case
                              for case in re.findall(r"^fn (\w+)\(",snippet,re.M))
        ref=Path(env["RUST_TREE"])/"modules/packages/clipboard/src/sanitize.rs"
        shim=saved["sanitize"].replace("fn crc32_ieee(","fn checked_crc(").replace("fn plain_text(","fn checked_plain(")
        (crate/"src/sanitize.rs").write_text(shim+f'\n#[allow(dead_code)] #[path={json.dumps(str(ref))}] mod reference;\n'+controls_rs)
        assert names==set(re.findall(r"^pub fn (clip_\w+)\(",original,re.M)) and names
        cmd=["cargo","test","--offline","--locked","-p","exact-pkg-clipboard",
             "--lib","--features","jni","--no-run","--message-format=json"]
        stage["commands"].append(" ".join(cmd))
        built=subprocess.run(cmd,cwd=tree,env=env,text=True,capture_output=True)
        if built.returncode:
            raise SystemExit(built.stderr+''.join(json.loads(s).get("message",{}).get("rendered","") for s in built.stdout.splitlines()))
        exe,=[e["executable"] for e in map(json.loads,built.stdout.splitlines())
              if e.get("executable") and e["target"]["name"]=="exact_pkg_clipboard"]
        def execute(case,skip="",fallback=""):
            with tempfile.TemporaryDirectory(dir=work) as tmp:
                r=subprocess.run([exe,case,"--exact","--nocapture","--test-threads=1"],
                                 cwd=crate,env=dict(env,TMPDIR=tmp,CLIP_SKIP=skip,CLIP_FALLBACK=fallback),
                                 text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=90)
            assert r.returncode in (0,101), (case,skip,r.returncode,r.stdout[-500:])
            assert "running 1 test" in r.stdout and (not skip or "BYPASS "+skip in r.stdout)
            if r.returncode:
                assert "test result: FAILED. 0 passed; 1 failed" in r.stdout,(case,r.stdout[-800:])
            else:
                assert "test result: ok. 1 passed; 0 failed" in r.stdout,(case,r.stdout[-800:])
            entered=collections.Counter(re.findall(r"ENTER (clip_\w+)",r.stdout))
            hits=collections.Counter(re.findall(r"COMPLETED (clip_\w+)",r.stdout))
            return r.returncode, hits, entered
        cases=stage["cases"]+additional
        baseline={}
        for case in cases:
            code, hits, entered=execute(case)
            assert code==0 and entered==hits,(case,code,entered,hits)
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
        negative={}
        def rejected(code):
            # A passing test is always an accepted bypass. Trace counts
            # establish the path taken and cannot establish dependence.
            return code==101
        for name in sorted(names):
            options=[c for c,h in baseline.items() if h[name]]
            # Exercise both call-and-ignore controls on the very same inputs.
            preferred={"clip_crc":"ffi::checksum","clip_plain":"native::projected_text",
                       "clip_transfer":"native::retained_results","clip_paths":"tracker_retention",
                       "clip_tracker":"tracker_retention","clip_reserve":"ffi::exact_html_loan",
                       "clip_session":"native::generated_session","clip_close_writer":"writer::closing_cancels_pending",
                       "clip_apple_target":"apple_writer::both_targets"}
            if name in preferred:
                assert preferred[name] in options,(name,options)
                options=[preferred[name]]
            for case in sorted(options,key=lambda c: ("c_abi" in c or "apple_writer" in c,
                                         "seeded" in c, "at_the_cap" in c, sum(baseline[c].values()))):
                code,hits,entered=execute(case,name)
                assert entered[name]>0 and hits[name]==0,(case,name)
                if rejected(code):
                    refused[name]=dict(case=case,reason="test failure",exit=code)
                    break
            assert name in refused,("accepted bypass",name,options)
            if name in ("clip_crc","clip_plain"):
                code,hits,entered=execute(case,name,name)
                assert not rejected(code) and entered[name] and not hits[name]
                negative[name]=dict(case=case,exit=code,accepted_bypass=True)
        stage["skip_audit"]=dict(command="python3 -B oracle/boundary.py",refused=refused,
           rust_fallback_controls=negative,scope="every invocation",
           original_cases_calling_k=[c for c in stage["cases"] if baseline[c]],
           completed_by_case={case:dict(sorted(hits.items())) for case,hits in baseline.items()},
           original_controls_without_calls=controls, markup_inputs_replayed=len(inputs),
           additional_probes=cases[len(stage["cases"]):])
        print(len(refused),"adapter bypasses refused",flush=True)
    finally:
        kernel.write_text(original)
        for name,source in saved.items():
            (crate/"src"/(name+".rs")).write_text(source)
