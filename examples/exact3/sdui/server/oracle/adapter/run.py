from pathlib import Path
import fcntl,os,sys,subprocess,shutil,re,json,collections
base=Path(__file__).resolve().parent
reference=Path(os.environ["RUST_TREE"]).resolve()
abi=Path(sys.argv[1]).resolve()
copy=Path(os.environ["TMPDIR"])/"integration"
# Two checks can share Cargo artifacts. Serialize changes to the
# disposable Rust workspace, including both the stock and overlay runs.
workspace_lock=(copy.parent/"integration.lock").open("a")
fcntl.flock(workspace_lock,fcntl.LOCK_EX)
release_target=os.environ["CARGO_TARGET_DIR"]
integration_target=os.environ.get("SS_INTEGRATION_TARGET",release_target)
src=copy/"sdui/server/src"
# All crate inputs are copied from the pinned reference. Avoid a
# recursive copy when Cargo builds in the reference workspace.
def ignore(directory,names):
    return {name for name in names if (Path(directory)/name).resolve()in {Path(release_target).resolve(),Path(integration_target).resolve()} or name==".git"}
if not copy.exists():
    shutil.copytree(reference,copy,symlinks=True,ignore=ignore)
else:
    for sub in ("src","examples","tests"):
        shutil.copytree(reference/"sdui/server"/sub,copy/"sdui/server"/sub,dirs_exist_ok=True)
# Negative control. Before swapping any body, the same Cargo tests can
# obtain every answer directly from Rust. They must fail the K entry gate.
required=set((base/"observed.txt").read_text().splitlines())
def missing(lines):
    return required-{line.split()[1] for line in lines}
trace=abi/"calls"
trace.write_text("")
os.environ["SS_CALL_TRACE"]=str(trace)
cargo=["cargo","test","--target-dir",integration_target,"--offline","--locked","-p","exact-sdui-server","--no-fail-fast"]
# Isolate the probes from both the original case counts and one another.
# Returning a Rust answer from just one of the two parser APIs must fail.
probe_file=src.parent/"tests/ss_adapter_probe.rs"
probe_file.unlink(missing_ok=True)
probes={row.split()[0]:set(row.split()[1:]) for row in (base/"probes.tsv").read_text().splitlines()}
def probe(reference_run):
    log=abi/("probe.control" if reference_run else "probe.actual")
    log.write_text("")
    shutil.copyfile(base/"probe.rs",probe_file)
    try:
        p=subprocess.run(cargo+["--test","ss_adapter_probe","--","--nocapture","--test-threads=1"],
                         cwd=copy,env=dict(os.environ,SS_CALL_TRACE=str(log)),capture_output=True,text=True)
    finally:
        probe_file.unlink()
    if p.returncode:
        raise RuntimeError(p.stdout[-1000:]+p.stderr[-2000:])
    results=re.findall(r"PROBE (.*)",p.stdout)
    assert results and f"{len(probes)} passed" in p.stdout,p.stdout[-400:]
    seen=collections.defaultdict(collections.Counter)
    for line in log.read_text().splitlines():
        test,entry=line.split()
        seen[test][entry]+=1
    for test,names in probes.items():
        missing_names=names-set(seen[test])
        if reference_run:
            assert missing_names==names and names,test
        else:
            assert not missing_names,(test,sorted(missing_names))
            if test=="public_results":
                for entry in ("ss_allowed_fields_for_op","ss_url_message","ss_error_code","ss_preview_scan"):
                    assert seen[test][entry]>=2,(test,entry,seen[test][entry])
    return results,seen

control=subprocess.run(cargo,cwd=copy,capture_output=True,text=True)
if control.returncode:
    raise RuntimeError(control.stdout[-1200:]+control.stderr[-1200:])
refused=missing(trace.read_text().splitlines())
assert refused==required and refused
baseline=sum(int(n) for n in re.findall(r"test result: ok. (\d+) passed",control.stdout))
assert baseline>0
expected,_=probe(True)
# Exercise the example's actual directory traversal and policy publication
# without a network listener or a web build. Only the disposable copy
# gets this extra, separately counted libtest.
def site_probe(control):
    target=copy/"sdui/server/examples/sdui_demo_server.rs"
    raw=target.read_text()
    extra=r'''
#[test]
fn ss_directory_probe() {
    let dir=tempfile::tempdir().unwrap();
    let out_dir=dir.path();
    std::fs::create_dir(out_dir.join("nested")).unwrap();
    std::fs::write(out_dir.join("nested/index.html"),b"<head></head></head>").unwrap();
    std::fs::write(out_dir.join("a"),b"\xff</head>").unwrap();
    std::fs::write(out_dir.join("b"),b"</head>").unwrap();
    std::fs::write(out_dir.join("sdui-csp.json"),br#"{"policies":{"nested/index.html":"x","a":"y","b":false,"no-file":"z"}}"#).unwrap();
    let demo_js_sri="sha256-test".to_owned();
'''
    if control:
        extra+=raw[raw.index("    let mut site_files ="):raw.index("    let demo_css =")]
        extra+=raw[raw.index("    let csp_json:"):raw.index("    let artifact_html = Arc::new")]
        policy="csp_policies.get(k).map(String::as_bytes)"
    else:
        extra+="""
    let mut site_files=SiteTable::new();
    let mut csp_policies=SiteTable::new();
    collect_files(&out_dir,&out_dir,&mut site_files);
    policy_table(&mut site_files,&demo_js_sri,&mut csp_policies).unwrap();
"""
        policy="csp_policies.get(k)"
    extra+="""
    for k in ["nested/index.html","a","b","no-file","missing"] {
        println!("SITE {:?} {:?}",site_files.get(k),"""+policy+""");
    }
}
"""
    log=abi/("site.control" if control else "site.actual")
    log.write_text("")
    try:
        target.write_text(raw+extra)
        p=subprocess.run(cargo+["--example","sdui_demo_server","--","--nocapture","--test-threads=1"],
                         cwd=copy,env=dict(os.environ,SS_CALL_TRACE=str(log)),capture_output=True,text=True)
    finally:
        target.write_text(raw)
    if p.returncode:
        raise RuntimeError(p.stdout[-1000:]+p.stderr[-2400:])
    result=re.findall(r"SITE (.*)",p.stdout)
    assert len(result)==5
    calls=collections.Counter(line.split()[1] for line in log.read_text().splitlines())
    if control:
        assert not calls
    else:
        assert calls["ss_site_store"]==4 and calls["ss_site_lookup"]==11,calls
        assert calls["ss_site_policies"]==calls["ss_site_apply"]==1,calls
    return result,calls
site_expected,_=site_probe(True)

def ref(m):
    return (reference/"sdui/server/src"/(m+".rs")).read_text()
def replace(m,a,b):
    raw=ref(m)
    code=raw[:raw.index(a)]+(base/(m+".rs")).read_text()+raw[raw.index(b,raw.index(a)):]
    (src/(m+".rs")).write_text(code)
example=Path("sdui/server/examples/sdui_demo_server.rs")
raw=(reference/example).read_text()
raw=raw[:raw.index("fn parse_query(")]+(base/"example.rs").read_text()+raw[raw.index("fn read_request("):]
raw=raw[:raw.index("fn request_host_name(headers: &BTreeMap",raw.index("fn write_response("))]+raw[raw.index("fn handle_app_client("):]
raw=raw[:raw.index("let rel = match path")]+"""
    let mut buf=vec![0;path.len()+32];
    let n=host_ffi::ss_site_file(path.as_bytes(),&mut buf).unwrap();
    let rel=std::str::from_utf8(&buf[..n as usize]).unwrap();
    """+raw[raw.index("if let Some(bytes) = ctx.site_files"):]
from transport import route
(copy/example).write_text(route(raw,base))
sys.path.append(str(base.parent))
from http_checks import exercise
http=abi/"http"
http.mkdir(exist_ok=True)
exercise(http)
shutil.copyfile(http/"http.json",base.parent/"transport.json")
raw=ref("expr_parser")
(src/"expr_parser.rs").write_text(raw.split("#[derive(Clone, Debug, PartialEq)]")[0].replace("MAX_EXPR_DEPTH,","")+(base/"expr_parser.rs").read_text())
raw=ref("diagram")
(src/"diagram.rs").write_text(raw[raw.index("pub const MAX"):raw.index("impl DiagramKind")]+raw[raw.index("#[derive",raw.index("impl DiagramKind")):raw.index("impl DiagramLowering")]+(base/"diagram.rs").read_text())
replace("sdk","fn parse_authority_host","/// Typed Rust builder")
replace("diagnostics","impl fmt::Display for JsonlDiagnostic","/// Headless verification report")
shutil.copyfile(base/"math.rs",src/"math.rs")
d=(src/"diagnostics.rs").read_text()
d=d[:d.index("pub fn allowed_fields_for_op")]+d[d.index("/// Structured machine-readable diagnostic"):]
(src/"diagnostics.rs").write_text(d[:d.index("pub fn dry_run_widget")]+(base/"preview.rs").read_text()+(base/"messages.rs").read_text())
(src/"jsonl.rs").write_text("use crate::diagnostics::{JsonlDiagnostic,diag_to_wire_error};\nuse exact_sdui_wire::WireError;\n"+ref("jsonl").split("#[derive(Clone)]")[0].split("const MAX_TABLE_COLS: usize = 8;")[1]+(base/"jsonl.rs").read_text())
(src/"push.rs").write_text((base/"push.rs").read_text()+(base/"channel.rs").read_text()+(base/"hub.rs").read_text())
raw=ref("template")
raw=raw[:raw.index("impl fmt::Display for TemplateError")]+raw[raw.index("impl std::error::Error for TemplateError"):]
raw=raw[:raw.index("impl From<StylePreset>")] + (base/"style.rs").read_text() + raw[raw.rindex("#[derive",0,raw.index("pub enum ScreenNode")):]
raw=raw[:raw.index("pub struct NodeScope")]+(base/"scope.rs").read_text()+raw[raw.index("/// Top-level declarative"):]
raw=raw.replace("roots: Vec<ScreenNode>","roots: Forest").replace("roots: Vec::new()","roots: Forest::default()").replace("roots: vec![root]","roots: {let mut f=Forest::default(); f.push(root); f}")
definition=raw[raw.index("/// Sealed, fingerprinted"):raw.index("impl CompiledScreen")]
definition=definition.replace("    initial_values: BTreeMap<u16, ScalarValue>,","    pub(crate) seed: (Vec<u8>, Vec<u64>),")
(src/"template.rs").write_text(raw[:raw.index("    /// Lower the nested tree")]+ "}\n"+definition+
    "".join((base/(file+".rs")).read_text() for file in ("template","constants","tree","lower")))
raw=ref("contract_screen")
(src/"contract_screen.rs").write_text(raw[:raw.index("/// Lower a compiled")]+(base/"plan.rs").read_text()+(base/"contract_screen.rs").read_text())
raw=ref("demo")
(src/"demo.rs").write_text(raw[:raw.index("/// Capability manifest")]+(base/"demo_screen.rs").read_text()+(base/"demo.rs").read_text()+(base/"demo_payload.rs").read_text())
sdk=(src/"sdk.rs").read_text()
sdk=sdk[:sdk.index("impl EnvelopeManifest")]+(base/"caps.rs").read_text()+(base/"from_plan.rs").read_text()+sdk[sdk.index("pub fn validate_first_party_url"):]
sdk+=(base/"pack.rs").read_text()+(base/"manifest.rs").read_text()
sdk=sdk[:sdk.index("    pub fn new(",sdk.index("impl ScreenBuilder"))]+sdk[sdk.index("    pub fn try_encode_init("):]
sdk+=(base/"formula_tape.rs").read_text()+(base/"builder.rs").read_text()
for name in ("init","slot_delta","skeleton"):
    a=sdk.index("    pub fn try_encode_"+name)
    b=sdk.index("    pub fn encode_"+name,a)
    sdk=sdk[:a]+sdk[b:]
(src/"sdk.rs").write_text(sdk+(base/"frame.rs").read_text())
os.environ["RUSTUP_TOOLCHAIN"]=subprocess.check_output(["rustup","show","active-toolchain"],text=True).split()[0]
lib=abi/"libss_bindings.rlib"
lib.parent.mkdir(parents=True,exist_ok=True)
# Observe entries to the generated ABI in each named libtest thread.
trace=abi/"calls"
trace.write_text("")
os.environ["SS_CALL_TRACE"]=str(trace)
code=(abi/"server.rs").read_text()+"\npub mod routes {\n"+(http/"transport.rs").read_text()+"\n}\n"
# Observe the call only after the emitted native entry returned. An
# adapter that returns the Rust value without entering K cannot log it.
code=re.sub(r'(?m)^(    let st = unsafe \{ laser_(ss_\w+)\(.*)$',lambda m:m[0]+f'\n    ss_log_call("{m[2]}");',code)
code=code.replace("pub mod ffi {", """pub mod ffi {
use std::sync::atomic::{AtomicUsize, Ordering};
static PARSES: AtomicUsize=AtomicUsize::new(0);
static ERRORS: AtomicUsize=AtomicUsize::new(0);
pub fn parser_calls() -> (usize,usize) {
    (PARSES.load(Ordering::Relaxed), ERRORS.load(Ordering::Relaxed))
}
fn ss_log_call(f:&'static str) {
    LAST.set((f,LAST.get().1+1));
    if f=="ss_parse_formula" { PARSES.fetch_add(1,Ordering::Relaxed); }
    if f=="ss_formula_error" { ERRORS.fetch_add(1,Ordering::Relaxed); }
    use std::io::Write;
    if let (Some(name),Some(path))=(std::thread::current().name(),std::env::var_os("SS_CALL_TRACE")){
        let line=format!("{name} {f}\\n");
        std::fs::OpenOptions::new().append(true).open(path).unwrap().write_all(line.as_bytes()).unwrap();
    }
}
""")
# Project exact bytes to the public static lifetimes. The bindings have
# no operation or status keys, and no mutable state. Every call must
# supply K's complete result.
def static_views():
    def literals(module,name):
        body=(base.parent.parent/(module+".lsrk")).read_text().split("fn "+name+"(",1)[1].split("\n\n",1)[0]
        return re.findall(r'b"([^"]*)"',body)
    fields=literals("diagnostics","ss_fields")
    text=set(literals("sdk","ss_url_message"))
    for table in literals("template","ss_error_code"):
        text.update(filter(None,table.split("|")))
    assert fields and text
    cases="".join(f'b"{s}"=>"{s}",' for s in sorted(text))
    lists="".join(f'b"{s}"=>&{json.dumps(s.rstrip("|").split("|"))},' for s in fields)
    return """
pub fn static_text(bytes:&[u8])->&'static str {
    match bytes { """+cases+""" _=>panic!("unrecognized K string") }
}
pub fn static_fields(bytes:&[u8])->&'static [&'static str] {
    match bytes { b""=>&[], """+lists+""" _=>panic!("unrecognized K field list") }
}
"""
from challenge import instrument
code=instrument(code,base,abi)
code+=static_views()+(base/"capacity.rs").read_text()
(abi/"observed.rs").write_text(code)
subprocess.run(["rustc","--edition=2021","--crate-name","ss_bindings","--crate-type","rlib",abi/"observed.rs","-Lnative="+str(abi),"-lstatic=ss","-Lnative="+str(http),"-lstatic=transport","-o",lib],check=True)
os.environ["RUSTDOCFLAGS"]="--extern ss_bindings="+str(lib)+" -Ldependency="+str(lib.parent)
os.environ.update(SS_BINDINGS=str(lib),RUSTC_WORKSPACE_WRAPPER=str(base/"rustc.py"))
subprocess.run(cargo,cwd=copy,check=True)
absent=missing(trace.read_text().splitlines())
assert not absent,sorted(absent)
site_actual,site_calls=site_probe(False)
assert site_actual==site_expected,(site_actual,site_expected)
actual,probe_calls=probe(False)
assert actual==expected,[(a[:240],b[:240]) for a,b in zip(actual,expected) if a!=b][:3]
(abi/"bypass.json").write_text(json.dumps(dict(reference_tests=baseline,missing_calls=sorted(refused),
    site_calls=site_calls,site_comparisons=len(site_actual),probes=probe_calls,comparisons=len(actual),rejected=True),sort_keys=True))

calls=collections.defaultdict(collections.Counter)
for line in trace.read_text().splitlines():
    test,function=line.split()
    calls[test][function]+=1
(abi/"calls.json").write_text(json.dumps(calls,sort_keys=True))
