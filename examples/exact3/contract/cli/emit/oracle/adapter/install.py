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
    # Route only the unmodified test's unmapped snapshot entry through
    # kind 3. Preserve the producer, map path and all Rust tests verbatim.
    entry=dest/'lib.rs'
    text=(src/'lib.rs').read_text()
    start=text.index('pub fn compile_path_source_all(')
    end=text.index('\n}',start)
    call='    compile_path_output(path, src, mapped)'
    assert text[start:end].endswith(call)
    entry.write_text(text[:end-len(call)]+"""    if mapped {
        compile_path_output(path, src, mapped)
    } else {
        rust::driver::compile_source_all(path, src).map(|plan| (plan, None))
    }"""+text[end:])
    # Replace the private callback in the scratch consumer with a raw
    # projection. The provider keeps shape, alias and enum field lookup.
    owner=Path('symbols/types.rs')
    view=(src/owner).read_text().replace('record, Node, Noted, Table','record, Noted, Table')
    at=view.index("impl Table for Checked<'_> {")
    end=view.index("impl<'a> Resolver",at)
    (dest/owner).write_text(view[:at]+(here/'checked.rs').read_text()+'\n'+view[end:])
    (dest/'rust').mkdir(exist_ok=True)
    shutil.copyfile(here/'view.rs',dest/'rust/view.rs')
    shutil.copyfile(here/'errors.rs',dest/'rust/errors.rs')
    shutil.copyfile(here/'driver.rs',dest/'rust/driver.rs')
    shutil.copyfile(here/'project.rs',dest/'rust/project.rs')
    txt=(src/'rust.rs').read_text()
    types=txt[txt.index('/// Crate providing'):txt.index('impl ValueCrate')]+txt[txt.index('/// Codegen options'):txt.index('impl Default')]
    digest=hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()
    (dest/'rust.rs').write_text(types+(here/'rust.rs').read_text()+f'\n// {digest}\n')
    (dest/'module_rust.rs').write_text('''/// Generate native module bindings.
pub fn module_rust(p:&exact_plan::Plan)->Result<String,String>{crate::rust::emit(p,16,&[],None)}\n''')
    shutil.copyfile(here/'typescript.rs',dest/'typescript.rs')
if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR']).parent/'emit'
    tree=work/'tree'
    install(work,tree,Path(os.environ['RUST_TREE']))
    os.environ.update(CARGO_TARGET_DIR=str(tree/'target'),TMPDIR=str(work.parent/'fixtures'))
    raise SystemExit(subprocess.call(suite,cwd=tree))
