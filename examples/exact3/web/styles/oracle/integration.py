"""Install forwarding functions in a disposable copy. Test sources stay untouched."""
from pathlib import Path as P
import shutil, os, re, subprocess, sys, json, hashlib
from collections import Counter

def link(work,tree,run):
    web=tree/'web'
    ffi=work/'libwebstyles_k.rlib'
    run('rustc','--edition=2021','-O','--crate-name','webstyles_k','--crate-type=rlib',
        work/'webstyles.rs','-L',work,'-lstatic=webstyles','-o',ffi)
    original=(P(os.environ['RUST_TREE'])/'web/build.rs').read_text()
    (web/'build.rs').write_text(original.replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("STYLE_LIB"));
    println!("cargo:rerun-if-changed={}/libwebstyles_k.rlib", env!("STYLE_LIB"));'''))
    with (web/'src/lib.rs').open('a') as f:
        f.write('\nextern crate webstyles_k;\n')

def prepare(work,run):
    root=P(os.environ['RUST_TREE'])
    tree=work/'reference'
    web=tree/'web'
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    for name in ['lib.rs','projection.rs','styles.rs','option_color.rs','keyframes.rs','css_sheet.rs']:
        shutil.copy2(root/'web/src'/name,web/'src'/name)
    (tree/'target').mkdir(exist_ok=True)
    link(work,tree,run)
    shutil.copyfile('oracle/adapter/option_color.rs',web/'src/option_color.rs')
    shutil.copyfile('oracle/adapter/keyframes.rs',web/'src/keyframes.rs')
    run('rustc','--edition=2021','-Awarnings','-O','oracle/constants.rs','-L',work,'-lstatic=webstyles','-o',work/'constants',
        env=dict(os.environ,BINDINGS=str(work/'webstyles.rs')))
    constants=run(work/'constants')
    (web/'src/styles.rs').write_text(install_styles()+constants)
    # Scope the alias to the existing const fn only. All other calls use
    # the runtime entry. No test or consumer algorithm changes.
    sheet=web/'src/css_sheet.rs'
    code=sheet.read_text()
    start='const fn edges(ids: [StyleId; 4]) -> Edges {'
    assert code.count(start)==1
    sheet.write_text(code.replace(start,start+'\n        use crate::projection::styles::constants as styles;'))
    return tree

def install_styles():
    s=(P(os.environ['RUST_TREE'])/'web/src/styles.rs').read_text()
    # Preserve only the caller-facing Rust type shells and literal constants.
    return ''.join([s[s.index('use exact_kernel_style::{Dimension'):s.index('pub(crate) fn html_css')],
        s[s.index('pub(crate) const ROOT_CHAIN'):s.index('pub(crate) fn root_value')],
        s[s.index('/// How a printed row'):s.index('const UNUSED:')],
        *(P('oracle/adapter',name+'.rs').read_text() for name in ('escape','styles','requests'))])

def suite(work,stage,tree,label,package,args):
    env=dict(os.environ,TMPDIR=str(work),STYLE_LIB=str(work),EXACT_STYLES_CASES=str(work/'cases.json'),
             NODE_OPTIONS='--require="'+str(P('../oracle/tempdir.cjs').resolve())+'"',
             CARGO_NET_OFFLINE='true')
    batches=[args]
    targets=[]
    if package==label=='exact-static-web':
        metadata=['cargo','metadata','--offline','--locked','--format-version','1','--no-deps']
        stage['commands'].append(' '.join(metadata))
        manifest=json.loads(subprocess.check_output(metadata,cwd=tree,env=env))
        unit=next(p for p in manifest['packages'] if p['name']==package)
        targets=[t['name'] for t in unit['targets'] if t['kind']==['test'] and t['test']]
        assert len(targets)==86
        assert {tuple(t['kind']) for t in unit['targets']}=={('lib',),('test',),('custom-build',)}
        # Keep the 86 large integration executables in bounded batches.
        # Only unlink test programs newly produced inside the dedicated cache.
        batches=[['--lib']]+[sum((['--test',t] for t in targets[i:i+3]),[]) for i in range(0,len(targets),3)]+[['--doc']]
    log=work/(label+'.log')
    status=0
    with log.open('w') as stream:
        for index,batch in enumerate(batches):
            cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,*batch]
            if sys.platform.startswith('linux'):
                cmd=[sys.executable,'-B',str(P('../oracle/offline.py').resolve()),*cmd]
            stage['commands'].append(' '.join(cmd).replace(str(P('..').resolve()),'$WEB').replace(sys.executable,'python3'))
            if targets:
                print(package,index+1,'of',len(batches),*batch,flush=True)
            r=subprocess.run(cmd,cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            stream.write(r.stdout)
            stream.flush()
            status=status or r.returncode
            if targets and batch[0]=='--test':
                for binary in re.findall(r'(?m)^ +Running tests/[^\n]+?\.rs \((.+)\)$',r.stdout):
                    path=(tree/binary).resolve()
                    if (path.is_file() and P(env['CARGO_TARGET_DIR']).resolve() in path.parents
                        and path.name.rpartition('-')[0] in [t.replace('-','_') for t in batch[1::2]]
                        and re.fullmatch('[a-f0-9]{16}',path.name.rpartition('-')[2])):
                        path.unlink()
    output=log.read_text()
    totals=Counter()
    executed=0
    for part in re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',output)[1:]:
        found=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',part)
        if found:
            executed+=1
            totals.update(dict(zip(('passed','failed','ignored'),map(int,found[-1]))))
    if targets and executed!=len(targets)+2: status=status or 1
    stage[label]=dict(totals,exit=status,targets=executed)
    if status:
        dest=P('oracle/failures')/(label+'.txt')
        output=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',output)
        for directory,key in [(str(work),'$WORK'),(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR'),(env['LANE_ROOT'] if 'LANE_ROOT' in env else env['HOME'],'$LANE'),(env['HOME'],'$HOME')]:
            output=output.replace(directory,key).replace(str(P(directory).resolve()),key)
        dest.write_text('\n'.join(line.rstrip() for line in output.rstrip().splitlines())+'\n')
        stage[label]['log']=str(dest)
    print(label,stage[label],flush=True)
    return status==0 and totals['passed']>0

def integrate(work,stage,run,scope=False):
    tree=prepare(work,run)
    return exercise(work,stage,tree,scope)

def exercise(work,stage,tree,scope):
    ok=suite(work,stage,tree,'styles-tests','exact-static-web',['--lib','styles_tests::','--','--include-ignored'])
    if ok:
        data=(work/'cases.json').read_bytes()
        rows=json.loads(data)
        digest=hashlib.sha256(data).hexdigest()
        match=digest==P('oracle/stock-cases.sha256').read_text().strip()
        stage['browser_fixture']=dict(sha256=digest,stock_match=match,
            cases=len(rows['cases']),seeds=len(rows['seeds']),unprinted=len(rows['unprinted']))
        ok=ok and match
    ok=suite(work,stage,tree,'scoped','exact-static-web',['--test','dimensions','--test','inherited_dials','--test','value_projections']) and ok
    def hashes(path):
        return sorted(re.findall(r'(?m)^  left: (\{.*\})$',path.read_text()))
    observed=hashes(work/'scoped.log')
    stage['stock_dimension_maps_equal']=len(observed)==2 and observed==hashes(P('oracle/failures/stock.txt'))
    if not scope:
        for package in ['exact-web-routes-check','exact-static-web']:
            ok=suite(work,stage,tree,package,package,[]) and ok
    return ok
