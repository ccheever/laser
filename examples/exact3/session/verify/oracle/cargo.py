"""Link against precisely the libraries built for this reference invocation."""
import json
import os
import re
from pathlib import Path
import subprocess
import sys
import shutil

out = Path(sys.argv[1]).resolve()
from integrate import scene_bridge,fact_names
fact_names(out)
root_adapter=Path('oracle/adapter/lib.rs').read_text()
(out/'k_lib.rs').write_text('use crate::*;\n'+root_adapter[root_adapter.index('// Verifier decisions'):])
shutil.copyfile("oracle/adapter/served.rs",out/"k_served.rs")
shutil.copyfile("oracle/adapter/facts.rs",out/"k_facts.rs")
scene_bridge(out)
os.environ['VFY_BUILD']=str(out)
tree = Path(os.environ['RUST_TREE']).resolve()
os.environ['RUST_TREE']=str(tree)
if os.environ.get('VFY_ORACLE_TARGET_DIR'):
    os.environ['CARGO_TARGET_DIR']=os.environ['VFY_ORACLE_TARGET_DIR']
with (out/'original.rs').open('w') as f:
    for module in ['key','failure_view','seed','world']:
        path=(tree/'session/verify/src'/(module+'.rs')).resolve()
        print(f'#[allow(dead_code)] #[path={json.dumps(str(path))}] mod {module};',file=f)
# Expose private helpers inside the oracle only. The pinned file is a
# byte-identical prefix of this module, including all its own tests.
child=(tree/'session/verify/src/child.rs').read_bytes()
(out/'original_child.rs').write_bytes(child+b"""
pub fn oracle_note(at:&Path,value:&str)->Result<bool,String>{noted(at,value)}
pub fn oracle_message(value:&str)->String{message(value)}
""")
with (out/'original.rs').open('a') as f:
    print('#[allow(dead_code)] #[path="original_child.rs"] mod original_child;',file=f)
args = ['cargo' ,'build','--offline','--locked','-p','exact-session-verify',
        '--config','profile.dev.package.exact-session-verify.opt-level=3',
        '--message-format=json-render-diagnostics']
log = subprocess.check_output(args, cwd=tree, text=True)
deps = {}
paths = set()
for line in log.splitlines():
    event = json.loads(line)
    if event['reason'] != 'compiler-artifact':
        continue
    name = event['target']['name']
    for path in map(Path,event['filenames']):
        if path.suffix in ('.rlib','.so','.dylib','.dll'):
            paths.add(str(path.parent))
        if path.suffix == '.rlib':
            deps[name] = path
math = subprocess.check_output(['cargo','build','--offline','--locked','--release',
    '--manifest-path','oracle/math/Cargo.toml','--message-format=json-render-diagnostics'],text=True)
for line in math.splitlines():
    event=json.loads(line)
    if event['reason']=='compiler-artifact':
        for path in map(Path,event['filenames']):
            if path.suffix=='.rlib':
                paths.add(str(path.parent))
                deps[event['target']['name']]=path

def compile_rs(*args):
    subprocess.run(['rustc','--edition=2021','-O',*args], check=True)
link = ['-Lnative='+str(out),'-lstatic=vfy']
private=out/'private_src'
package=tree/'session/verify'
shutil.copytree(package/'src',private,dirs_exist_ok=True)
url_adapter=Path('oracle/adapter/urls.rs').read_text()
# The private probe's context carries a Rust Projection. Construct its K
# counterpart over the same plan, only in the side-by-side binary.
(out/'k_urls.rs').write_text(url_adapter.replace("let projection = context.urls;", "let projection = &Projection::new(context.plan).unwrap();"))
# Share loan types so both implementations can call the original
# dependencies. No Rust walk implementation is linked into the overlay.
walk_adapter=Path('oracle/adapter/walk.rs').read_text()
walk_adapter=walk_adapter[:walk_adapter.index('// Public loans')]+'use super::{Context,Input,Walk,Seen,SymmetryContext,Inspect};\n'+walk_adapter[walk_adapter.index('// Private job'):]
(private/'walk_laser.rs').write_text(walk_adapter.replace("pub(super) fn label","pub(crate) fn label"))
with (private/'walk.rs').open('a') as f:
    print('\n#[path="walk_laser.rs"] pub mod laser;',file=f)
with (private/'urls.rs').open('a') as f:
    print(Path('oracle/url_probe.rs').read_text(),file=f)
with (private/'served.rs').open('a') as f:
    print('\npub fn oracle_seed()->Option<crate::Seed>{seeded()}',file=f)
with (private/'requests.rs').open('a') as f:
    print('\nimpl Checks {pub fn oracle_candidates(&self)->&[Candidate]{&self.candidates}}',file=f)
with (private/'results.rs').open('a') as f:
    print('\npub fn oracle_packet<C>(plan:&Plan,w:&Work<C>,earlier:bool)->Reply{packet(plan,w,earlier)}',file=f)
with (private/'properties.rs').open('a') as f:
    print("""
pub fn oracle_written(s:&str)->(u32,u64,String){
    match parse_written(s){
        Val::Num(n)=>(1,n.to_bits(),String::new()), Val::Str(s)=>(4,0,s),
        Val::Bool(b)=>(2+b as u32,0,String::new()), Val::None=>(5,0,String::new())
    }
}
pub fn oracle_debug(s:&str)->String{format!("{:?}",parse_written(s))}
""",file=f)
with (private/'lib.rs').open('a') as f:
    probes=json.dumps(str(Path('oracle/private.rs').resolve()))
    print(f'\n#[path={probes}] mod probes; fn main() {{ probes::run() }}',file=f)
# Share the reference Reached type at the private Journal boundary.
adapter=Path('oracle/adapter/replay.rs').read_text()
a=adapter.index('#[derive(Clone)]')
b=adapter.index("/// The session's directory")
(out/'k_replay.rs').write_text(adapter[:a]+"pub use crate::replay::Reached;\n"+adapter[b:])
manifest=(package/'Cargo.toml').read_text().split('[dependencies]')[1].split('[dev-dependencies]')[0]
for name in ['exact_session_verify']+[n.replace('-','_') for n in re.findall(r'^([a-z0-9_-]+) = ',manifest,re.M)]:
    link.extend(['--extern',f'{name}={deps[name]}'])
link.extend(['-Ldependency='+p for p in sorted(paths)])
bindings = (out/'abi/verifier.rs').read_text()
def skip(match):
    name = match.group(1)
    return match.group(0) + f'\n    if std::env::var("VFY_SKIP").as_deref()==Ok("{name}") {{ eprintln!("K bypass {name}"); return Ok(Default::default()); }}'
# Only the negative control bindings can change a successful native result.
challenge=bindings.index('    Ok(out_ret)',bindings.index('pub fn vfy_canonical('))
probe=bindings[:challenge]+"""
    if let Ok(field)=std::env::var("VFY_CORRUPT") {
        match field.as_str() {
            "digest"=>digest[0]^=1,
            "bytes"=>bytes[0]^=1,
            _=>unreachable!()
        }
        eprintln!("changed K {field}");
    }
"""+bindings[challenge:]
for suffix in ['', '_skip']:
    src = out/('bindings'+suffix+'.rs')
    src.write_text(re.sub(r'pub fn (vfy_\w+)\([^\n]+\) -> Result<[^\n]+> \{',skip,probe) if suffix else bindings)
    rlib = out/('libvfy'+suffix+'.rlib')
    compile_rs('--crate-type=rlib','--crate-name=vfy',src,'-o',rlib)
    for name in ['reference','extended']:
        compile_rs(f'oracle/{name}.rs','--extern','vfy='+str(rlib),*link,'-o',out/(name+suffix))
    compile_rs(private/'lib.rs','--crate-name=vfy_private','--extern','math_control='+str(deps['verifier_math_control']),'--extern','vfy='+str(rlib),*link,'-o',out/('private'+suffix))

# Seed the audit fault separately, keeping the actual adapter unchanged.
fault = (out/'reference_discard.rs')
project=json.dumps(str(Path('oracle/adapter/project.rs').resolve()))
bench=json.dumps(str(Path('oracle/bench.rs').resolve()))
fault.write_text(Path('oracle/reference.rs').read_text()
    .replace('mod bench;', f'#[path={bench}] mod bench;')
    .replace('#[path = "adapter/project.rs"]\nmod adapter;', f'#[path={project}] mod actual;'+"""
mod adapter {
    pub(crate) use super::actual::paged;
    pub fn projected(bytes:Vec<u8>,key:Option<&[u8]>,force:bool)->(Vec<u8>,[u8;32]){
        let _ = super::actual::projected(bytes.clone(),key,force);
        super::rust(bytes,key,force)
    }
}
"""))
assert 'mod actual;' in fault.read_text()
compile_rs(fault,'--extern','vfy='+str(out/'libvfy_skip.rlib'),*link,'-o',out/'reference_discard')

from integrate import adapters
dst=out/'overlay'
adapters(dst)
integrated=out/'libvfy_overlay.rlib'
compile_rs(dst/'lib.rs','--crate-name=vfy_overlay','--crate-type=rlib',
           '--extern','vfy='+str(out/'libvfy.rlib'),*link,'-o',integrated)
compile_rs('oracle/integrated.rs','--extern','vfy_overlay='+str(integrated),
           '-Ldependency='+str(out),*link,'-o',out/'integrated')
