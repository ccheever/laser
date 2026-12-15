from pathlib import Path as P
import shutil,subprocess,os,runpy

def build(work):
    root=P('oracle/adapter/vendor/cli')
    scratch=work/'cli'
    scratch.mkdir(exist_ok=True)
    for part in [root/'shared.lsrk',*(root/'paths').glob('*.lsrk'),*(root/'agent').glob('*.lsrk'),*P('vendor/base').glob('*.lsrk')]:
        shutil.copy(part,scratch)
    vendor=scratch/'source'
    if not vendor.exists():shutil.copytree(root,vendor)
    (vendor/'vendor/base').mkdir(exist_ok=True)
    shutil.copy('vendor/base/text.lsrk',vendor/'vendor/base')
    subprocess.run(['python3','-B',vendor/'agent/oracle/scans.py'],cwd=scratch,check=True)
    for name in ['values','faces','web','mcp','routes','agent_manifest']:
        subprocess.run([os.environ['LASER'],'build',name+'.lsrk','--symbol-prefix','cli_agent_','--release','--lean','--emit-abi','abi','--static-lib','lib'+name+'.a'],cwd=scratch,check=True)

def install_cli(tree,rust,work):
    root=P('oracle/adapter/vendor/cli/agent/oracle/adapter')
    runpy.run_path(str(root/'install.py'))['install'](tree,rust,'K manifest dependency')
    cli=work/'cli'
    package=tree/'contract/cli/cli-k'
    package.mkdir(exist_ok=True)
    # Cargo caches build script paths across copies of a workspace.
    import hashlib
    version='0.0.'+str(int(hashlib.sha256(str(package.resolve()).encode()).hexdigest()[:12],16))
    (package/'Cargo.toml').write_text('[package]\nname="cli-k"\nversion="'+version+'"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    shutil.copytree(cli/'abi',package/'abi',dirs_exist_ok=True)
    (package/'lib.rs').write_text((root/'link.rs').read_text()+'\n#[path="abi/values.rs"] mod values; pub use values::cli_canonical;\n')
    with (package/'build.rs').open('w') as f:
        print('fn main(){println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());',file=f)
        for lib in sorted(cli.glob('lib*.a')):
            shutil.copy(lib,package)
            print('println!("cargo:rustc-link-lib=static='+lib.stem[3:]+'");',file=f)
        print('}',file=f)
    manifest=tree/'contract/cli/Cargo.toml'
    manifest.write_text((rust/'contract/cli/Cargo.toml').read_text().replace('[dependencies]','[dependencies]\ncli-k={path="cli-k"}'))
    lock=tree/'Cargo.lock'
    s=lock.read_text()
    i=s.index('dependencies = [',s.index('name = "contract"'))+len('dependencies = [')
    lock.write_text(s[:i]+'\n "cli-k",'+s[i:]+'\n[[package]]\nname = "cli-k"\nversion = "'+version+'"\n')
    module=tree/'contract/cli/src/agent_manifest.rs'
    with module.open('a') as f:
        f.write("""
/// Serialize the public agent manifest in canonical field order.
pub fn web_bytes(m:&AgentManifest)->Vec<u8>{
    let (rows,buf)=pack(&m.to_json());
    let mut stack=vec![0;rows.len()];
    let mut tmp=vec![0;rows.len()];
    let mut order=vec![0;rows.len()];
    let mut dst=vec![0;256];
    loop {
        let n=cli_k::cli_canonical(false,&rows,&buf,&mut stack,&mut order,&mut tmp,&mut dst).unwrap();
        if n==-1{dst.resize(dst.len()*2,0);continue}
        dst.truncate(usize::try_from(n).unwrap());
        return dst;
    }
}
""")
    web=tree/'web/src/agent_manifest.rs'
    s=web.read_text()
    web.write_text(s[:s.index('    let bytes = serde_json')]+'    let bytes=contract::agent_manifest::web_bytes(&public);\n'+s[s.index('    let (names,ends)'):])

if __name__=='__main__':
    build(P(os.environ['CARGO_TARGET_DIR'])/'web-output')
