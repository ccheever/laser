from pathlib import Path
import os,shutil,sys,re
from .workspace import prepare
from . import engine

# Observe successful K calls separately from the stock assertion result.
def observe(text):
    def hook(match):
        f=match[1]
        before=f'''
    static FIRST: std::sync::Once=std::sync::Once::new();
    static SKIP: std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| std::env::var_os("RC_SKIP").as_deref()==Some(std::ffi::OsStr::new("{f}"))) {{
        return Err(LaserError::ContractViolation);
    }}
'''
        after=f'''
    FIRST.call_once(|| {{
        if let Some(dir)=std::env::var_os("RC_HITS"){{
            std::fs::write(std::path::PathBuf::from(dir).join("{f}"),b"").unwrap();
        }}
    }});
'''
        return match[0].replace('    let st = unsafe {',before+'    let st = unsafe {').replace(
            '    LaserError::from_status(st)?;', '    LaserError::from_status(st)?;'+after)
    return re.sub(r'(?ms)^pub fn (\w+)\([^\n]*\) -> Result<[^\n]* \{\n.*?^\}',hook,text)

def write_store(dest):
    store=Path('../projection/oracle/adapter/store.rs').read_text()
    (dest/'store.rs').write_text(store.replace('id as u32','u32::try_from(id).unwrap()'))

def install(work,run):
    tree=Path(os.environ['RUST_TREE']).resolve()
    root=work/'tree'
    prepare(tree,root)
    src=root/'contract/cli/src'
    # Use the same aliases as the published syntax and CLI adapters.
    for lib, name in [('preorder','runtime_preorder'),('engine','runtime_engine'),('lookup','runtime_lookup'),('driver','runtime_driver'),('syntax','syntax_ffi'),('cycles','cycles'),('projection','projection'),('proof','cli_proof_k')]:
        f=work/'abi'/(lib+'.rs')
        source=observe(f.read_text())
        flags=['-lstatic='+lib]
        if lib=='proof':
            source+='\npub mod queries;\n'
            (work/'queries.rs').write_text(observe((work/'abi/queries.rs').read_text()))
            flags.append('-lstatic=queries')
        (work/(name+'.rs')).write_text(source)
        run('link_'+lib,['rustc','--edition=2024','--crate-name',name,'--crate-type=rlib',
                         '-O',name+'.rs','-Lnative=.',*flags])
    engine.install(root)
    p=root/'kernel/style/src/style_tree.rs'
    body=p.read_text()
    at=body.index('    pub fn find_by_test_id(')
    p.write_text(body[:at]+Path('oracle/adapter/lookup.rs').read_text()+body[body.index('\n    }',at)+6:])
    syn=Path('../../syntax').resolve()
    for group in ['steps/oracle/adapter','oracle/adapter']:
        temp=work/('steps-install' if group.startswith('steps') else 'lex-install')
        temp.mkdir(exist_ok=True)
        run(temp.name,['python3','-B',syn/group/'install.py'],cwd=temp,env=dict(os.environ,TMPDIR=str(work)))
    dest=root/'contract/syntax/src'
    shutil.copytree(work/'lex-install/work/contract/syntax/src',dest,dirs_exist_ok=True)
    step=work/'steps-install/work/contract/syntax/src'
    shutil.copy(step/'parser.rs',dest)
    shutil.copytree(step/'parser',dest/'parser',dirs_exist_ok=True)
    p=dest/'parser/steps.rs'
    bridge=syn/'steps/oracle/adapter'
    code=(bridge/'bridge.rs').read_text()+(bridge/'convert.rs').read_text()
    p.write_text(code.replace('steps_ffi::','syntax_ffi::'))
    parser=dest/'parser.rs'
    parser.write_text(parser.read_text().split('#[cfg(steps_trace)]')[0])


    p=root/'contract/types/src/checks.rs'
    s=p.read_text()
    graph=(Path('../../types/checks/oracle/graph_input.rs').read_text().split('    pub fn shapes(')[0]
           .replace('Shapes, Ty, ','').replace('Span, TypeExpr','Span')+'}\n')
    graph=re.sub(r'([a-z]+(?:\.len\(\))?) as u32',r'u32::try_from(\1).unwrap()',graph)
    p.write_text(s[:s.index('/// Reject recursive functions')]+
                 'mod runtime_graph {\n'+graph+'}\n'+Path('oracle/adapter/cycles.rs').read_text()+
                 s[s.index('pub(super) use super::enums::accepts_expr;'):])
    p=src/'lib.rs'
    s=p.read_text()
    at=s.index('pub fn compile(src: &str)')
    start=s.index('    if let Some(u) = file.uses.first()',at)
    end=s.index('    compile_file(file, None)',start)
    p.write_text(s[:at]+Path('oracle/adapter/compile.rs').read_text()+
                 '\nfn runtime_check_use(file: &File) -> Result<(),CompileError> {\n'+
                 s[start:end]+'    Ok(())'+s[end+len('    compile_file(file, None)'):])
    proj=Path('../projection/oracle/adapter')
    write_store(src)
    (src/'tests_json.rs').write_text((proj/'tests_json.rs').read_text().replace('crate::resolved_use::ffi','projection::ffi'))
    proof=Path('../proof/oracle/adapter')
    shutil.copy(proof/'lean.rs',src)
    for file in ('document.rs','packet.rs','ty.rs'): shutil.copy(proof/file,src/'lean')
    shutil.copy(work/'locations/libloc.a',work)
    shutil.copy(work/'locations/abi/loc.rs',work/'abi')
    run('install_loc',['python3','-B',Path('../locations/oracle/adapter/install.py').resolve()])
    for f in (tree/'contract/cli/tests').rglob('*.rs'):
        assert f.read_bytes()==(root/f.relative_to(tree)).read_bytes(),f

def options(work):
    flags=['-L','dependency='+str(work)]
    for lib in ['runtime_driver','projection','cli_proof_k','cli_k']:
        flags.extend(['--extern',lib+'='+str(work/('lib'+lib+'.rlib'))])
    return dict(os.environ,RUSTC_WRAPPER=str(Path('oracle/adapter/compiler.py').resolve()),
                RUNTIME_WORK=str(work), CARGO_ENCODED_RUSTDOCFLAGS='\x1f'.join(flags))
