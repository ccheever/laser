from pathlib import Path
import subprocess,os,shutil,hashlib
here=Path(__file__).resolve().parent
wrapper=here.parents[2]/'oracle/adapter/compiler.py'
config=sum((['--config','profile.test.package.'+p+'.opt-level=1'] for p in ('contract','contract-syntax','contract-analyze','contract-lower')),[])
suite=['cargo','test','--offline','--locked',*config,'--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']

def install(work,tree,source):
    subprocess.run(['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',
        'abi/emit.rs','-L','native=.','-lstatic=emit','-o','libcli_k.rlib'],cwd=work,check=True)
    os.environ.update(RUSTDOCFLAGS=f'-L dependency={work} --extern cli_k={work}/libcli_k.rlib',
                      RUSTC_WRAPPER=str(wrapper),CLI_WORK=str(work))
    src=source/'contract/cli/src'
    dest=tree/'contract/cli/src'
    (dest/'rust').mkdir(exist_ok=True)
    shutil.copyfile(here/'view.rs',dest/'rust/view.rs')
    shutil.copyfile(here/'errors.rs',dest/'rust/errors.rs')
    txt=(src/'rust.rs').read_text()
    types=txt[txt.index('/// Crate providing'):txt.index('impl ValueCrate')]+txt[txt.index('/// Codegen options'):txt.index('impl Default')]
    digest=hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()
    (dest/'rust.rs').write_text(types+(here/'rust.rs').read_text()+f'\n// {digest}\n')
    (dest/'module_rust.rs').write_text('''/// Generate native module bindings.
pub fn module_rust(p:&exact_plan::Plan)->Result<String,String>{crate::rust::emit(p,16,&[],None)}\n''')
    ts=(src/'typescript.rs').read_text()
    # The symbols lane still supplies a generic Table. Its private Rust
    # functions remain isolated from the K plan writer.
    helpers=ts[ts.index('/// A type as [`inline`]'):ts.index('fn string_type(')]
    helpers+=ts[ts.index('fn string_union('):ts.index("/// A parameter's name")]
    helpers+=ts[ts.index('/// A property name,'):]
    (dest/'typescript.rs').write_text((here/'typescript.rs').read_text()+helpers)
if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR']).parent/'emit'
    tree=work/'tree'
    install(work,tree,Path(os.environ['RUST_TREE']))
    os.environ.update(CARGO_TARGET_DIR=str(tree/'target'),TMPDIR=str(work.parent/'fixtures'))
    raise SystemExit(subprocess.call(suite,cwd=tree))
