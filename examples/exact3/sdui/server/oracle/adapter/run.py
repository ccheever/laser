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
raw=ref("diagram")
(src/"diagram.rs").write_text(raw[raw.index("pub const MAX"):raw.index("impl DiagramKind")]+raw[raw.index("#[derive",raw.index("impl DiagramKind")):raw.index("impl DiagramLowering")]+(base/"diagram.rs").read_text())
replace("sdk","fn parse_authority_host","/// Typed Rust builder")
replace("diagnostics","/// Return true if","/// Headless verification report")
shutil.copyfile(base/"math.rs",src/"math.rs")
os.environ["RUSTUP_TOOLCHAIN"]=subprocess.check_output(["rustup","show","active-toolchain"],text=True).split()[0]
lib=Path(os.environ["CARGO_TARGET_DIR"])/"debug/deps/libss_bindings.rlib"
lib.parent.mkdir(parents=True,exist_ok=True)
subprocess.run(["rustc","--edition=2021","--crate-name","ss_bindings","--crate-type","rlib",abi/"server.rs","-Lnative="+str(abi),"-lstatic=ss","-o",lib],check=True)
os.environ["RUSTDOCFLAGS"]="--extern ss_bindings="+str(lib)
os.environ.update(SS_BINDINGS=str(lib),RUSTC_WORKSPACE_WRAPPER=str(base/"rustc.py"))
subprocess.run(["cargo","test","--offline","--locked","-p","exact-sdui-server","--no-fail-fast"],cwd=copy,check=True)
