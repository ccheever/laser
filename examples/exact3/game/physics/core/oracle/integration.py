"""Overlay bodies in a disposable workspace. Keep generated unsafe FFI in a separate crate."""
import json,os,re,shutil,subprocess
from pathlib import Path
from adapter.math import generate
s=Path(os.environ["S"])
original=Path(os.environ["RUST_TREE"])
ws=s/"overlay"
if ws.exists():shutil.rmtree(ws)
shutil.copytree(original/"game",ws/"game",symlinks=True)
for part in ["apple","android","gpu"]:(ws/part).symlink_to(original/part,target_is_directory=True)
shutil.copy(original/"rust-toolchain.toml",ws)
src=ws/"game/physics/core/src"
(src/"math.rs").write_text(generate(False))
with (src/"lib.rs").open("a") as f:f.write("""
use pc_bridge::ffi;
fn pc_error(code:u32)->StepError{
    match code{
        1=>StepError::Invalid("nonfinite scalar"),
        2=>StepError::Invalid("quaternion"),
        3=>StepError::Invalid("joint"),
        4=>StepError::Invalid("joint coefficients"),
        5=>StepError::Invalid("inverse cell width"),
        6=>StepError::Overflow("gravity bucket"),
        7=>StepError::SubnormalEnvironment,
        _=>panic!("unexpected physics status {code}"),
    }
}
""")
shutil.copy(Path(__file__).parent/"adapter/lanes.rs",src/"lanes.rs")
shutil.copy(Path(__file__).parent/"adapter/wide.rs",src/"wide.rs")
shutil.copy(Path(__file__).parent/"adapter/geometry.rs",src/"query/geometry.rs")
shutil.copy(Path(__file__).parent/"adapter/request.rs",src/"query/request.rs")
shutil.copy(Path(__file__).parent/"adapter/batches.rs",src/"batches.rs")
p=src/"admission.rs"
from adapter.settings import overlay
code=overlay(p.read_text())
lo=code.index("let total = count")
hi=code.index("\n    }",lo)
p.write_text(code[:lo]+"""
        let mut t=[0];
        match crate::ffi::pc_limits_scratch_bytes(self.max_scratch_bytes,used,count,stride,&mut t).unwrap(){
            0=>Ok(t[0]),
            1=>Err(StepError::Overflow("scratch bytes")),
            2=>Err(StepError::Capacity{field:"max_scratch_bytes",required:t[0],limit:self.max_scratch_bytes.into()}),
            _=>unreachable!(),
        }
"""+code[hi:])
from adapter.rows import overlay as overlay_rows
overlay_rows(src)
from adapter.owed import overlay as overlay_owed
overlay_owed(src)
from adapter.tier import overlay as overlay_tier
overlay_tier(src)
from adapter.authoring import overlay as overlay_authoring
overlay_authoring(src)
from adapter.resources import overlay as overlay_resources
overlay_resources(src)
from adapter.held import overlay as overlay_held
overlay_held(src)
from adapter.turning import overlay as overlay_turning
overlay_turning(src)
for f in (ws/"game/physics").rglob("*.rs"):
    if "tests" in f.parts or f.name.endswith("_tests.rs"):
        assert f.read_bytes()==(original/f.relative_to(ws)).read_bytes()
commands=[]
def execute(*args):
    args=list(map(str,args))
    commands.append(args)
    subprocess.run(args,cwd=ws/"game",check=True)
execute("ar","rcs",s/"libpc.a",s/"pc.o")
execute("rustc","--edition=2021","--crate-type=rlib","--crate-name=pc_bridge",s/"abi/pc.rs",
        "-L",s,"-lstatic=pc","-o",s/"libpc_bridge.rlib")
# Emit only Rust constants and static type declarations at build time.
execute("rustc","--edition=2021",Path(__file__).parent/"query_constant.rs","-Ldependency="+str(s),
        "--extern","pc_bridge="+str(s/"libpc_bridge.rlib"),"-o",s/"query_constant")
commands.append([str(s/"query_constant")])
expr,*lists,rolling=subprocess.check_output(commands[-1],text=True).splitlines()
p=src/"registration.rs"
code=p.read_text()
lo=code.index("        $declare! { shared")
hi=code.index("\n    };",lo)
code=code[:lo]+"\n".join("        "+v for v in lists)+code[hi:]
lo=code.index("exact_game_core::components!",code.index("mod rolling {"))
p.write_text(code[:lo]+rolling+code[code.index("\n",lo):])
p=src/"query/mod.rs"
code=p.read_text()
start=code.index("pub const ALL: Self = ")+len("pub const ALL: Self = ")
p.write_text(code[:start]+expr+code[code.index(";",start):])
stock_env=dict(os.environ)
os.environ["RUSTFLAGS"]="-Ldependency="+str(s)+" --extern pc_bridge="+str(s/"libpc_bridge.rlib")
os.environ["RUSTDOCFLAGS"]=os.environ["RUSTFLAGS"]
os.environ["CARGO_TARGET_DIR"]=str(s/"integrated-target")
counts={}
from profile_limits import compare_limits
limits=compare_limits(s,execute)
execute("rustc","--edition=2021","--test",Path(__file__).parent/"profile_check.rs","-Ldependency="+str(s),
        "--extern","pc_bridge="+str(s/"libpc_bridge.rlib"),"-o",s/"profile_check")
commands.append([str(s/"profile_check")])
profile=subprocess.run(commands[-1],check=True,text=True,stdout=subprocess.PIPE)
counts["profile_and_terminal"]=int(re.search(r"test result: ok. (\d+) passed",profile.stdout)[1])
for package in ["core","sources","2d","3d"]:
    args=["cargo","test","--offline","--locked","-p","exact-game-physics-"+package]
    if package in ["2d","3d"]:args+=["--lib","--test","kinematic","--test","authoring","--test","queries","--test","save_layout"]
    commands.append(args)
    r=subprocess.run(args,cwd=ws/"game",stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (s/f"{package}.log").write_text(r.stdout)
    if r.returncode:print(r.stdout[-3500:]);r.check_returncode()
    counts[package]=sum(map(int,re.findall(r"test result: ok. (\d+) passed",r.stdout)))
    assert counts[package]
from flight import generate as flight_program
path_check=src.parent/'tests/pc_flight.rs'
path_count=1000000
path_check.write_text(flight_program(original).replace('COUNT',str(path_count)))
try:
    args=['cargo','test','--offline','--locked','-p','exact-game-physics-core','--test','pc_flight']
    commands.append(args)
    result=subprocess.run(args,cwd=ws/'game',text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    assert not result.returncode and '1 passed;' in result.stdout,result.stdout[-1200:]
finally:
    path_check.unlink()
ignored={p:sum(map(int,re.findall(r"(\d+) ignored;",(s/f"{p}.log").read_text()))) for p in counts if p!="profile_and_terminal"}
from extended import compare
saved={}
for dim in ['2d','3d']:
    cmd=['cargo','test','--offline','--locked','-p','exact-game-physics-'+dim,'--test','durable_save']
    result=compare(cmd,stock_env,os.environ,dim+'-durable')
    assert result["matched"],str(result)[:500]
    saved[dim]=result
from traces import traces
stock=json.loads((s/"stock.json").read_text())
live=traces(ws)
assert stock.keys()==live.keys()
for tier in stock:
    assert len(stock[tier]["hashes"])==len(live[tier]["hashes"]),tier
    for i,(a,b) in enumerate(zip(stock[tier]["hashes"],live[tier]["hashes"])):
        assert a==b,(tier,i,a,b)
    commands.append(live[tier]["command"])
print(json.dumps(dict(passed=counts,path_inputs=path_count,profile_limits=limits,saved_comparison=saved,ignored=ignored,commands=commands,steps={k:len(v["hashes"]) for k,v in live.items()})))
