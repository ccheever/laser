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
    # Reference bodies are visible only to the extra comparison tests.
    for rust,kname in [('derive','reference_derive'),('leaf_updates','reference_leaf')]:
        body=(original/(rust+'.rs')).read_text().split('#[cfg(test)]')[0]
        if rust=='derive':
            a=body.index('#[derive(Default)]')
            b=body.index('/// Cache only',a)
            body=body[:a]+'use crate::derive::BodyChecks;\n'+body[b:]
        (src/(kname+'.rs')).write_text(body)
    shutil.copyfile('oracle/reference.rs',src/'derives_reference.rs')
    with (src/'lib.rs').open('a') as f:
        for m in ['reference_leaf','reference_derive','derives_reference']:
            f.write('#[cfg(test)] #[allow(dead_code)] mod '+m+';\n')
    # The executable and the generated ABI must come from the same join.
    binding=(work/'combined/webjoined.rs').read_text()
    walk=Path('../active/oracle/adapter/walk.rs').read_text()
    active='use crate::{derives_k as k,plan::Plan}; use exact_plan::{Opcode,Code}; use std::collections::BTreeSet;\n'
    active+=walk[walk.index('fn pack('):walk.index('pub(crate) fn handler_codes')]
    active+=walk[walk.index('fn inputs('):walk.index('pub(crate) fn resource_inputs')]
    active+=walk[walk.index('pub(crate) fn writable'):walk.index('pub(crate) fn changing_regions')]
    active+='''
pub(crate) fn numeric(plan: &Plan, id: exact_plan::TypesId) -> bool {
    let ty=plan.type_(id);
    let elem=ty.elem.map_or(u32::MAX, |e| plan.type_(e).kind as u32);
    k::web_active_numeric(ty.kind as u32, elem).unwrap()
}
'''
    (src/'derives_active.rs').write_text(active)
    with (src/'lib.rs').open('a') as f:f.write('mod derives_active;\n')
    def observe(m):
        return m[0]+r"""
    if std::env::var_os("DERIVES_TRACE").is_some(){
        if std::env::var("DERIVES_SKIP").as_deref()==Ok("SYMBOL"){
            eprintln!("DERIVES_BYPASS SYMBOL");
            return Ok(Default::default());
        }
        eprintln!("DERIVES_CALL {} SYMBOL",std::thread::current().name().unwrap_or("-"));
    }""".replace('SYMBOL',m[1])
    (work/'observed.rs').write_text(re.sub(r'(?m)^pub fn (web_\w+)\([^\n]+\{',observe,binding))
    subprocess.run(['rustc','--edition=2021','--crate-name','derives_k','--crate-type=rlib','-O',
                    '-L','native='+str(work/'combined'),'-l','static=webjoined',work/'observed.rs',
                    '-o',work/'libderives_k.rlib'],check=True)
    leaf=(original/'leaf_updates.rs').read_text()
    leaf=leaf.replace('use crate::{active,','use crate::{derives_active as active,')
    hooks=leaf[leaf.index('const HOOKS'):leaf.index('pub(crate) fn turn')]
    hooks+='#[cfg(test)]\n'+leaf[leaf.index('const WORK'):leaf.index('fn instrument')]
    (src/'leaf_updates.rs').write_text(leaf[:leaf.index('pub(crate) fn flat_controls')]+
        (adapter/'leaf.rs').read_text()+'\n#[cfg(test)]\n'+hooks+leaf[leaf.index('#[cfg(test)]'):])
    visit=(original/'visit_writes.rs').read_text()
    visit=visit[:visit.index('fn sensitive(')]+(adapter/'visit.rs').read_text()+visit[visit.index("fn credential<'p>"):]
    visit=visit.replace('value.eq_ignore_ascii_case("password")','password(value)')
    visit=visit[:visit.index('    Ok(reached')]+'''    let mask=slots.iter().map(|&b|b as u8).collect::<Vec<_>>();
    let mut dst=vec![0;reached.len()];
    let n=crate::derives_k::web_derives_excluded_indices(reached,&mask,&mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    Ok(dst.into_iter().map(|v|v as usize).collect())
}

'''+visit[visit.index('pub(crate) type Excluded'):]
    (src/'derives_payloads.rs').write_text((adapter/'payloads.rs').read_text())
    visit=visit.replace('let fields = address_payloads::seeds(plan, sites);',
                        'let mut tables=address_payloads::Tables::new(plan); let fields=tables.seeds(sites);')
    visit=visit.replace('address_payloads::attach(&mut graph, plan)?;', 'tables.attach(&mut graph, plan)?;')
    visit=visit[:visit.index('    for (site, origins) in fields')] + '''    let mut fields=fields.as_slice();
    while !fields.is_empty() {
        let site=fields[0] as usize;
        let end=2+fields[1] as usize*2;
        let seeds=fields[2..end].chunks_exact(2).map(|p| graph.actions[p[0] as usize].params+p[1] as usize).collect::<Vec<_>>();
        fields=&fields[end..];
'''+visit[visit.index('        let marked = graph.close(&seeds);'):]
    visit=visit.replace('struct Graph {','struct Graph {\n    program:Vec<u32>, urls:Vec<u32>,')
    visit=visit.replace('edges: vec![Vec::new(); next],','''edges: vec![Vec::new(); next],
            program:vec![derives as u32,resources as u32,arms as u32,clean as u32],urls:vec![],''')
    visit=visit[:visit.index('struct Branch {')]+visit[visit.index('impl Graph {'):]
    visit=visit[:visit.index('    fn close(')]+'}\n'+(adapter/'graph.rs').read_text()+visit[visit.index('#[cfg(test)]'):]
    original_excluded=visit.index('fn excluded(',visit.index("fn credential<'p>"))
    visit=visit[:original_excluded]+visit[visit.index('#[path = "address_payloads.rs"]',original_excluded):]
    visit=visit.replace('#[path = "address_payloads.rs"]','#[path = "derives_payloads.rs"]')
    visit=visit.replace('collections::{BTreeMap, BTreeSet}', 'collections::BTreeMap')
    visit=visit.replace('let mut leaks = BTreeSet::new();','''let mut leaks=Vec::new();
    let rows=sink_rows(&graph);
    let mut order=vec![0;graph.sinks.len()];''')
    visit=visit[:visit.index('        let marked = graph.close(&seeds);')]+'''        let marked=graph.close(&seeds)?.into_iter().map(u8::from).collect::<Vec<_>>();
        let n=crate::derives_k::web_derives_sinks(&rows,&marked,&mut order).unwrap();
        for &i in &order[..usize::try_from(n).unwrap()] {
            leaks.push((site,graph.sinks[i as usize].0));
        }
    }
    Ok(leaks)
}

'''+visit[visit.index('// A vertex names'):]
    (src/'visit_writes.rs').write_text(visit.replace('RegionKind, Stdlib, StrId','RegionKind, StrId'))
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
    derive=derive.replace('    read: std::cell::','    pub(crate) read: std::cell::').replace('    candidate: std::cell::','    pub(crate) candidate: std::cell::')
    for fn in ['walk','access','writable','depends','numeric']:
        derive=derive.replace('crate::active::'+fn+'(', 'crate::derives_active::'+fn+'(')
    (src/'derive.rs').write_text(derive)
    for line in Path('coverage.csv').read_text().splitlines()[1:]:
        path,_,kind,*_=line.split(',')
        if kind=='test': assert (root/path).read_bytes()==(tree/path).read_bytes()

def run(name,package,*args,stock=False):
    home=root if stock else tree
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,*args]
    print(name,*cmd,flush=True)
    run_env = dict(env)
    if name in ['focused','fixtures','dependent']:
        run_env['DERIVES_TRACE']='1'
        if name!='dependent':run_env['RUST_TEST_THREADS']='1'
    if name=='stock-routes':
        run_env['CARGO_TARGET_DIR']=str(Path(env['CARGO_TARGET_DIR'])/'control')
    with (work/(name+'.log')).open('w') as f:
        r=subprocess.run(cmd,cwd=home,stdout=f,stderr=subprocess.STDOUT,env=run_env)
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
               'derive::tests::','leaf_updates::tests::','visit_writes::tests::','derives_reference::')

def suite():
    results={'focused':focused()}
    if not results['focused']['exit']:
        results['fixtures']=run('fixtures','exact-static-web','--test','modal_derive','--test','state_inputs','--','--include-ignored','--nocapture')
        results['dependent']=run('dependent','exact-web-routes-check','--','--nocapture')
        results['library']=run('library','exact-static-web','--lib')
    (work/'results.json').write_text(json.dumps(results,indent=2,sort_keys=True)+'\n')
    return results


def control():
    global tree
    linked=tree
    tree=work/'stock'
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (tree/'target').mkdir(exist_ok=True)
    try:
        result=run('stock-routes','exact-web-routes-check')
        (work/'stock.json').write_text(json.dumps(result,indent=2)+'\n')
        return result
    finally:
        tree=linked


def full_web():
    # Group targets so the largest transient is a handful of binaries.
    manifest=tree/'Cargo.toml'
    info=json.loads(subprocess.check_output(['cargo','metadata','--offline','--locked',
        '--no-deps','--format-version=1','--manifest-path',manifest]))
    web=next(p for p in info['packages'] if p['name']=='exact-static-web')
    targets=sorted(t['name'] for t in web['targets'] if 'test' in t['kind'] and t['test'])
    results={}
    for at in range(0,len(targets),6):
        name=f'web{at:02d}'
        args=[a for target in targets[at:at+6] for a in ('--test',target)]
        results[name]=run(name,'exact-static-web',*args)
        (work/'full.json').write_text(json.dumps(results,indent=2)+'\n')
        log=(work/(name+'.log')).read_text()
        for match in re.finditer(r'(?m)^ +Running tests/[^\n]+\.rs \(([^\n]+)\)$',log):
            exe=(tree/match[1]).resolve()
            if exe.is_relative_to(Path(env['CARGO_TARGET_DIR']).resolve()) and 'exact-static-web' in exe.parts and exe.is_file() and os.access(exe,os.X_OK):
                exe.unlink()
    results['doc']=run('doc','exact-static-web','--doc')
    (work/'full.json').write_text(json.dumps(results,indent=2)+'\n')
    return results
