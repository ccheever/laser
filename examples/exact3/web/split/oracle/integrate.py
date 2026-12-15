import re, os, shutil, subprocess, json
from prepare import tree, root, work, regions, prepare
from pathlib import Path

adapter=Path('oracle/adapter').resolve()

def install():
    prepare()
    shutil.copyfile(root/'web/src/regions.rs',tree/'web/src/regions.rs')
    with (tree/'web/src/regions.rs').open('a') as f:
        f.write('\n'+(adapter/'bridge.rs').read_text())
    for file,name in [('data_library','semantic'),('data_arms','selector')]:
        with (regions/(file+'.rs')).open('a') as out:
            out.write('\n'+(adapter/(name+'.rs')).read_text())
    with (regions/'data_library.rs').open('a') as out:
        out.write('\n'+(adapter/'move.rs').read_text())
    a=regions/'data_arms.rs'
    a.write_text(a.read_text().replace('fn parses(', 'pub(super) fn parses('))
    parts=re.split(r'^// (\w+) (\w+)$',(adapter/'entries.rs').read_text(),flags=re.M)
    for file,name,body in zip(parts[1::3],parts[2::3],parts[3::3]):
        path=regions/(file+'.rs')
        s=path.read_text()
        m=re.search(r'\bfn '+name+r"(?:<'.>)?\(",s)
        i=s.index('{',m.end())+1
        j=s.index('\n}',i)
        path.write_text(s[:i]+body+s[j:])
    doc=regions/'data_split.rs'
    s=doc.read_text()
    a=s.index('    let mut routes: BTreeMap')
    b=s.index('    let mut placed',a)
    s=s[:a]+'    let mut candidates=Vec::new();\n'+s[b:]
    for start,end,source in [('        let (shared, agrees)', '    let library = match', 'group'),
                             ('    let armed: BTreeSet','    if outcome.scripted.is_empty()', 'publish')]:
        a=s.index(start)
        b=s.index(end,a)
        s=s[:a]+(adapter/(source+'.rs')).read_text()+s[b:]
    doc.write_text(s)
    (work/'safe.rs').write_text((work/'websplit.rs').read_text())
    subprocess.run(['rustc','--edition=2021','--crate-name=split_k','--crate-type=rlib',work/'safe.rs',
                    '-O','-L',work,'-lstatic=websplit','-o',work/'libsplit_k.rlib'],check=True)

def suite(label,args):
    cmd=['cargo','test','--offline','--locked','--no-fail-fast',*args]
    path=work/(label+'.log')
    with path.open('w') as fp:
        proc=subprocess.run(cmd,cwd=tree,env=dict(os.environ,RUST_TEST_THREADS='2',SPLIT_LIB=str(work),
            RUSTC_WRAPPER=str(adapter/'wrapper.py'),RUSTDOCFLAGS=f'-L dependency={work} --extern split_k={work}/libsplit_k.rlib'),stdout=fp,stderr=subprocess.STDOUT)
    log=path.read_text()
    matches=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    result=dict(command=' '.join(cmd),code=proc.returncode,suites=len(matches),
        **{k:sum(int(x[i]) for x in matches) for i,k in enumerate(['passed','failed','ignored'])})
    if proc.returncode:
        result['errors']=re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)
        result['output']=log[-1800:].replace(str(work),'$TMPDIR')
    print(label,result,flush=True)
    return result

if __name__=='__main__':
    install()
    suite('adapted',['-p','exact-static-web','--lib','data_split'])

def integrated():
    install()
    results={}
    for key,args in [
        ('adapted',['-p','exact-static-web','--lib','data_split']),
        ('scroll',['-p','exact-static-web','--test','delivery-cold-scroll']),
        ('dependent',['-p','exact-session-web']),
        ('web',['-p','exact-static-web'])
    ]:
        results[key]=suite(key,args)
        (work/'integration.json').write_text(json.dumps(results,indent=2)+'\n')
    return results
