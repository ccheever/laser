"""Keep the reference bodies and the linked K calls in a single Rust process."""
from pathlib import Path
import os, subprocess, sys, shutil
import pack
w=Path(os.environ["TMPDIR"])
source=Path(os.environ["RUST_TREE"])/"apple/tool/src/build"

def between(s,a,b):
    i=s.index(a)
    return s[i:s.index(b,i)]

def generate(count, which='graph'):
    s=(source/'prebuilt.rs').read_text()
    parts=['''
use std::{path::Path,collections::{BTreeSet,BTreeMap}};
mod k {include!("abi/prebuilt.rs");}
struct Sha256(Vec<u8>);
impl Sha256 {
    fn new()->Self{Self(Vec::new())}
    fn update(&mut self,v:impl AsRef<[u8]>){self.0.extend_from_slice(v.as_ref())}
}
fn reference(raw:&str,workspace:&Path,names:&[&str])->Result<(Vec<String>,Vec<u8>),String>{
    let metadata:serde_json::Value=serde_json::from_str(raw).map_err(|e|e.to_string())?;
''',between(s,'    let packages = metadata','    let mut args = strings(&['),
    between(s,'    let mut hash = Sha256::new();\n    hash.update((membership','    let files = run("git"'),
    '''Ok((roots.into_iter().map(|p|p.display().to_string()).collect(),hash.0))}''',
    Path('oracle/adapter/metadata.rs').read_text(),Path('oracle/generated.rs').read_text()]
    def function(s,name):
        return between(s,'fn '+name+'(', '\n}')+'\n}'
    parts.extend([
        'mod catalogue{pub(super) '+function((source/'catalogue_recipe.rs').read_text(),'declared_build_environment')+'}',
        function(s,'prebuilt_build_environment'),
        between((source.parent/'build.rs').read_text(),'const SWIFT_OPTIMIZATION:', '\n'),
        function(s,'swift_flag_selection'),
        'mod reference_files { use super::*;type Result<T>=std::result::Result<T,String>;pub(super) '+function(s,'hash_files')+'}',
        between(Path("oracle/adapter/environment.rs").read_text(),'type EnvRows','fn k_home('),
    ])
    local=(source/'prebuilt_local.rs').read_text()
    (w/'inspect.rs').write_text(between(local,'impl BuilderIdentity {','    fn work_path(')+'}')
    parts.extend(['#[derive(Debug,PartialEq)]',between(local,'#[derive(serde::Serialize','impl BuilderIdentity'),
        Path('oracle/adapter/holder.rs').read_text(),Path('oracle/holder_cases.rs').read_text()])
    serde=max(Path(os.environ["CARGO_TARGET_DIR"]).glob("debug/**/libserde-*.rlib"),key=lambda p:p.stat().st_mtime)
    dev=(source/'dev_host.rs').read_text()
    (w/'sdk_reference.rs').write_text(between(Path('oracle/sdk.rs').read_text(),'struct SdkMetadata','fn strings')+
        between(dev,'fn detect_sdk_metadata','fn validate_commit')+function(dev,'validate_commit')+
        'pub fn reference_commit(s:&str)->Result<String>{validate_commit(s)}')
    (w/'observe.rs').write_text('pub(super) '+function(s,'status_observation'))
    parts.append(Path('oracle/pack_cases.rs').read_text())
    (w/'generated.rs').write_text('\n'.join(parts))
    subprocess.run(pack.compile_cmd("generated")+['--extern','serde='+str(serde),'-O','-L.','-lstatic=prebuilt'],cwd=w,check=True)
    out=subprocess.check_output(['./generated',str(count),which],cwd=w,text=True)
    print(out,flush=True)
    counts={name:int(n) for name,n in (r.split() for r in out.splitlines())}
    assert counts and all(n>=count for n in counts.values())
    return dict(seed=17,command='python3 -B oracle/generate.py '+str(count)+' '+which,counts=counts)

if __name__=='__main__':
    generate(int(sys.argv[1]),sys.argv[2] if len(sys.argv)>2 else 'graph')
