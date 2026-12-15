"""Install K bindings in a private copy, leaving the Rust tests byte-identical."""
import ast
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from collections import Counter,defaultdict

adapter=Path('oracle/adapter')
work=Path(os.environ['TMPDIR'])
tree=work/'linked'
root=Path(os.environ['RUST_TREE'])
original=root/'web/src'
src=tree/'web/src'
env=dict(os.environ,DERIVES_LIB=str(work),RUST_TEST_THREADS='2')
env['NODE_OPTIONS']='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"'

def install():
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (tree/'target').mkdir(exist_ok=True)
    build=(original.parent/'build.rs').read_text()
    (src.parent/'build.rs').write_text(build.replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("DERIVES_LIB"));
    println!("cargo:rerun-if-changed={}/libderives_k.rlib",env!("DERIVES_LIB"));'''))
    (src/'lib.rs').write_text((original/'lib.rs').read_text()+'\nextern crate derives_k;\n')
    binding=(work/'webderives.rs').read_text()
    def observe(m):
        return m[0]+'\n    if std::env::var_os("DERIVES_TRACE").is_some(){eprintln!("DERIVES_CALL {} '+m[1]+'",std::thread::current().name().unwrap_or("-"));}'
    (work/'observed.rs').write_text(re.sub(r'(?m)^pub fn (web_\w+)\([^\n]+\{',observe,binding))
    subprocess.run(['rustc','--edition=2021','--crate-name','derives_k','--crate-type=rlib','-O',
                    '-L','native='+str(work),'-l','static=webderives',work/'observed.rs',
                    '-o',work/'libderives_k.rlib'],check=True)
    leaf=(original/'leaf_updates.rs').read_text()
    hooks=leaf[leaf.index('const HOOKS'):leaf.index('pub(crate) fn turn')]
    hooks+='#[cfg(test)]\n'+leaf[leaf.index('const WORK'):leaf.index('fn instrument')]
    (src/'leaf_updates.rs').write_text(leaf[:leaf.index('pub(crate) fn flat_controls')]+
        (adapter/'leaf.rs').read_text()+'\n#[cfg(test)]\n'+hooks+leaf[leaf.index('#[cfg(test)]'):])
    visit=(original/'visit_writes.rs').read_text()
    visit=visit[:visit.index('fn autofill(')]+(adapter/'visit.rs').read_text()+visit[visit.index("fn credential<'p>"):]
    visit=visit.replace('value.eq_ignore_ascii_case("password")','password(value)')
    visit=visit[:visit.index('    Ok(reached')]+'''    let mask=slots.iter().map(|&b|b as u8).collect::<Vec<_>>();
    let mut dst=vec![0;reached.len()];
    let n=crate::derives_k::web_derives_excluded_indices(reached,&mask,&mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    Ok(dst.into_iter().map(|v|v as usize).collect())
}

'''+visit[visit.index('pub(crate) type Excluded'):]
    visit=visit.replace('struct Graph {','struct Graph {\n    program:Vec<u32>, urls:Vec<u32>,')
    visit=visit.replace('edges: vec![Vec::new(); next],','''edges: vec![Vec::new(); next],
            program:vec![derives as u32,resources as u32,arms as u32,clean as u32],urls:vec![],''')
    visit=visit[:visit.index('struct Branch {')]+visit[visit.index('impl Graph {'):]
    visit=visit[:visit.index('    fn close(')]+(adapter/'graph.rs').read_text()+visit[visit.index('#[cfg(test)]'):]
    visit=visit.replace('graph.close(&[secret]);','graph.close(&[secret])?;').replace('graph.close(&seeds);','graph.close(&seeds)?;')
    (src/'visit_writes.rs').write_text(visit)
    derive=(original/'derive.rs').read_text()
    runtime=ast.literal_eval(next(l.split('=',1)[1] for l in Path('runtime.lsrk').read_text().splitlines() if l.startswith('const WEB_DERIVES_RUNTIME:')))
    assert runtime==(original/'derive.js').read_bytes()
    (src/'derive.js').write_bytes(runtime)
    derive=derive[:derive.index('    let runtime = if journal')]+'''    let mut dst=vec![0;512];
    let n=crate::derives_k::web_derive_emit(scoped as u8,journal as u8,&mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    Ok(String::from_utf8(dst).unwrap())
}

'''+derive[derive.index('fn field_view'):]
    if (adapter/'derive.py').exists():
        import runpy
        derive=runpy.run_path(str(adapter/'derive.py'))['patch'](derive)
    (src/'derive.rs').write_text(derive)
    for line in Path('coverage.csv').read_text().splitlines()[1:]:
        path,_,kind,*_=line.split(',')
        if kind=='test': assert (root/path).read_bytes()==(tree/path).read_bytes()

def run(name,package,*args,stock=False):
    home=root if stock else tree
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,*args]
    print(name,*cmd,flush=True)
    with (work/(name+'.log')).open('w') as f:
        r=subprocess.run(cmd,cwd=home,stdout=f,stderr=subprocess.STDOUT,env=dict(env,DERIVES_TRACE='1') if name in ['focused','fixtures','dependent'] else env)
    output=(work/(name+'.log')).read_text()
    counts=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',output)
    entry=dict(command=' '.join(cmd),exit=r.returncode,passed=sum(int(c[0]) for c in counts),failed=sum(int(c[1]) for c in counts),ignored=sum(int(c[2]) for c in counts))
    trace=defaultdict(Counter)
    for test,fn in re.findall(r'DERIVES_CALL (\S+) (web_\w+)',output):trace[test][fn]+=1
    if trace:entry['calls']=trace
    print(name,entry['passed'],entry['failed'],r.returncode,flush=True)
    if r.returncode:
        failed='\n'.join(line for line in output.splitlines() if 'DERIVES_CALL' not in line and not line.endswith(' ... ok'))
        for k in ('TMPDIR','RUST_TREE','CARGO_TARGET_DIR','HOME'):failed=failed.replace(env[k],'$'+k)
        path=Path('oracle')/(name+'-failure.txt')
        path.write_text(failed.rstrip()+'\n')
        entry['failure']=str(path)
        print(failed[-1800:],flush=True)
    return entry

if __name__=='__main__':install()

def focused():
    return run('focused','exact-static-web','--lib','--','--include-ignored','--nocapture',
               'derive::tests::','leaf_updates::tests::','visit_writes::tests::')
