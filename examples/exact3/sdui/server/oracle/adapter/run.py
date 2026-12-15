from pathlib import Path
import os,sys,subprocess,shutil
base=Path(__file__).resolve().parent
lane=Path(os.environ["LANE_ROOT"])
abi=Path(sys.argv[1]).resolve()
copy=lane/"scratch/integration"
src=copy/"sdui/server/src"
if not copy.exists():
    shutil.copytree(lane/"rust",copy,symlinks=True)
def ref(m):
    return (lane/"rust/sdui/server/src"/(m+".rs")).read_text()
def replace(m,a,b):
    raw=ref(m)
    code=raw[:raw.index(a)]+(base/(m+".rs")).read_text()+raw[raw.index(b,raw.index(a)):]
    (src/(m+".rs")).write_text(code)
example=Path("sdui/server/examples/sdui_demo_server.rs")
raw=(lane/"rust"/example).read_text()
raw=raw[:raw.index("fn parse_query(")]+(base/"example.rs").read_text()+raw[raw.index("fn read_request("):]
raw=raw[:raw.index("fn request_host_name(headers: &BTreeMap",raw.index("fn write_response("))]+raw[raw.index("fn handle_app_client("):]
raw=raw[:raw.index("let rel = match path")]+"""
    let mut buf=vec![0;path.len()+32];
    let n=host_ffi::ss_site_file(path.as_bytes(),&mut buf).unwrap();
    let rel=std::str::from_utf8(&buf[..n as usize]).unwrap();
    """+raw[raw.index("if let Some(bytes) = ctx.site_files"):]
(copy/example).write_text(raw)
raw=ref("expr_parser")
(src/"expr_parser.rs").write_text(raw.split("#[derive(Clone, Debug, PartialEq)]")[0].replace("MAX_EXPR_DEPTH,","")+(base/"expr_parser.rs").read_text())
raw=ref("diagram")
(src/"diagram.rs").write_text(raw[raw.index("pub const MAX"):raw.index("impl DiagramKind")]+raw[raw.index("#[derive",raw.index("impl DiagramKind")):raw.index("impl DiagramLowering")]+(base/"diagram.rs").read_text())
replace("sdk","fn parse_authority_host","/// Typed Rust builder")
replace("diagnostics","/// Return true if","/// Headless verification report")
shutil.copyfile(base/"math.rs",src/"math.rs")
from lines import lines
(src/"jsonl.rs").write_text(lines(ref("jsonl"))+(base/"jsonl.rs").read_text())
from push import push
(src/"push.rs").write_text(push(ref("push")))
(src/"template.rs").write_text(ref("template").split("    /// Encode a length-prefixed")[0]+"}\n"+(base/"template.rs").read_text())
raw=ref("demo")
(src/"demo.rs").write_text(raw[:raw.index("/// Build the exact")]+(base/"demo.rs").read_text()+raw[raw.index("/// Build the raw"):raw.index("/// Self-contained interactive")])
sdk=(src/"sdk.rs").read_text()
for name in ("init","slot_delta"):
    a=sdk.index("    pub fn try_encode_"+name)
    b=sdk.index("    pub fn encode_"+name,a)
    sdk=sdk[:a]+sdk[b:]
(src/"sdk.rs").write_text(sdk+(base/"frame.rs").read_text())
os.environ["RUSTUP_TOOLCHAIN"]=subprocess.check_output(["rustup","show","active-toolchain"],text=True).split()[0]
lib=Path(os.environ["CARGO_TARGET_DIR"])/"debug/deps/libss_bindings.rlib"
lib.parent.mkdir(parents=True,exist_ok=True)
subprocess.run(["rustc","--edition=2021","--crate-name","ss_bindings","--crate-type","rlib",abi/"server.rs","-Lnative="+str(abi),"-lstatic=ss","-o",lib],check=True)
os.environ["RUSTDOCFLAGS"]="--extern ss_bindings="+str(lib)
os.environ.update(SS_BINDINGS=str(lib),RUSTC_WORKSPACE_WRAPPER=str(base/"rustc.py"))
subprocess.run(["cargo","test","--offline","--locked","-p","exact-sdui-server","--no-fail-fast"],cwd=copy,check=True)
