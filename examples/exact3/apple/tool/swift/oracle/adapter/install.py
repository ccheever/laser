from pathlib import Path
import re,shutil
from interface import shared
from harvest import reset
base=Path('oracle/adapter')

def closing(src,left):
    depth=0
    token=r'//[^\n]*|r#".*?"#|"(?:[^"\\]|\\.)*"|[{}]'
    for m in re.finditer(token,src[left:],re.S):
        if m[0]=='{': depth+=1
        if m[0]=='}':
            depth-=1
            if depth==0:return left+m.start()
    raise AssertionError('unclosed function')

def replace(src,name,body):
    header=re.search(r'^( *)(?:pub(?:\(\w+\))? )?fn '+name+r'\(',src,re.M)
    assert header,name
    left=src.index('{',header.end())
    right=closing(src,left)
    return src[:left+1]+'\n'+body+'\n'+header[1]+src[right:]

def install(tree,work,tool,run):
    reset(tree,tool)
    for name in ('at_edges','at_swift'):
        (tool/'examples'/(name+'.rs')).unlink(missing_ok=True)
    run('rustc','--edition=2021','-O','-L','.','-lstatic=swiftk','constants.rs')
    run('./constants')
    src=tool/'src'
    root=src/'build'
    for file in ['swift.rs']+[f'header{i}' for i in range(8)]:
        shutil.copyfile(work/('abi/'+file if file=='swift.rs' else file),src/file)
    shutil.copyfile(base/'io.rs',src/'swift_k.rs')
    with (src/'lib.rs').open('a') as f:f.write('\nmod swift_k;\n')
    assert not (tool/'build.rs').exists()
    (tool/'build.rs').write_text('''fn main(){
    let d=std::env::var("SWIFT_LIB").unwrap();
    println!("cargo:rustc-link-search=native={d}");
    println!("cargo:rustc-link-lib=static=swiftk");
    println!("cargo:rerun-if-changed={d}/libswiftk.a");
}
''')
    for filename,script in [('swift_hooks','swift'),('row_raster','row'),('sdui','sdui')]:
        file=root/(filename+'.rs')
        text=file.read_text()
        for entry in (base/(script+'.in')).read_text().strip('\n').split('\n\n'):
            name,body=entry.split('\n',1)
            text=replace(text,name,body)
        for i,name in enumerate(('IBEX_CARRIER_C_HEADER','TIER2_TEXT_C_HEADER','TIER2_STRESS_LAB_C_HEADER',
                                 'WORKER_ENGINE_C_HEADER','WORKER_ENGINE_HOOKS','ROW_RASTER_HOOKS',
                                 'DELIVERY_HOOKS','ORIGIN_DELIVERY_HOOKS')):
            marker='const '+name+': &str = '
            if marker in text:
                start=text.index(marker)+len(marker)
                stop=text.index('";',start)+1
                text=text[:start]+f'include_str!("../header{i}")'+text[stop:]
        if script=='swift':
            for name in ('emit_acceptance_hooks','emit_feature_hooks','emit_row_recycle_hooks'):
                at=text.index('    fn '+name+'(')
                end=closing(text,text.index('{',at))+1
                text=text[:at]+text[end:]
            text=text.replace('use std::fmt::Write;','')
            text+='\n'+shared(root,False)+'\n'+(base/'emit.rs').read_text()
        if script=='sdui':text+='\n'+(base/'command.rs').read_text()
        file.write_text('use crate::swift_k as k;\n'+text)

def remove(tree,tool):
    reset(tree,tool)
    (tool/'build.rs').unlink(missing_ok=True)
    for name in ('swift.rs','swift_k.rs',*[f'header{i}' for i in range(8)]):
        (tool/'src'/name).unlink(missing_ok=True)
