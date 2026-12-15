from pathlib import Path
import os,sys,subprocess,shutil,re,json,collections
base=Path(__file__).resolve().parent
reference=Path(os.environ["RUST_TREE"]).resolve()
abi=Path(sys.argv[1]).resolve()
copy=Path(os.environ["TMPDIR"])/"integration"
src=copy/"sdui/server/src"
# All crate inputs are copied from the pinned reference. Avoid a
# recursive copy when Cargo builds in the reference workspace.
def ignore(directory,names):
    return {name for name in names if (Path(directory)/name).resolve()==Path(os.environ["CARGO_TARGET_DIR"]).resolve() or name==".git"}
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
cargo=["cargo","test","--offline","--locked","-p","exact-sdui-server","--no-fail-fast"]
control=subprocess.run(cargo,cwd=copy,capture_output=True,text=True)
if control.returncode:
    raise RuntimeError(control.stdout[-1200:]+control.stderr[-1200:])
refused=missing(trace.read_text().splitlines())
assert refused==required and refused
baseline=sum(int(n) for n in re.findall(r"test result: ok. (\d+) passed",control.stdout))
assert baseline>0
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
raw=raw[:raw.index("impl From<StylePreset>")] + (base/"style.rs").read_text() + raw[raw.rindex("#[derive",0,raw.index("pub enum ScreenNode")):]
raw=raw[:raw.index("pub struct NodeScope")]+(base/"scope.rs").read_text()+raw[raw.index("/// Top-level declarative"):]
raw=raw.replace("roots: Vec<ScreenNode>","roots: Forest").replace("roots: Vec::new()","roots: Forest::default()").replace("roots: vec![root]","roots: {let mut f=Forest::default(); f.push(root); f}")
definition=raw[raw.index("/// Sealed, fingerprinted"):raw.index("impl CompiledScreen")]
definition=definition.replace("    initial_values:","    pub(crate) initial_values:")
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
fn ss_log_call(f:&str) {
    use std::io::Write;
    if let (Some(name),Some(path))=(std::thread::current().name(),std::env::var_os("SS_CALL_TRACE")){
        let line=format!("{name} {f}\\n");
        std::fs::OpenOptions::new().append(true).open(path).unwrap().write_all(line.as_bytes()).unwrap();
    }
}
""")
(abi/"observed.rs").write_text(code)
subprocess.run(["rustc","--edition=2021","--crate-name","ss_bindings","--crate-type","rlib",abi/"observed.rs","-Lnative="+str(abi),"-lstatic=ss","-Lnative="+str(http),"-lstatic=transport","-o",lib],check=True)
os.environ["RUSTDOCFLAGS"]="--extern ss_bindings="+str(lib)+" -Ldependency="+str(lib.parent)
os.environ.update(SS_BINDINGS=str(lib),RUSTC_WORKSPACE_WRAPPER=str(base/"rustc.py"))
subprocess.run(cargo,cwd=copy,check=True)
absent=missing(trace.read_text().splitlines())
assert not absent,sorted(absent)
(abi/"bypass.json").write_text(json.dumps(dict(reference_tests=baseline,missing_calls=sorted(refused),rejected=True)))

calls=collections.defaultdict(collections.Counter)
for line in trace.read_text().splitlines():
    test,function=line.split()
    calls[test][function]+=1
(abi/"calls.json").write_text(json.dumps(calls,sort_keys=True))
