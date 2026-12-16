import os,re,shutil,subprocess,collections,json
from pathlib import Path

def put(path,body):
    if path.is_symlink(): path.unlink()
    if not path.exists() or path.read_text()!=body: path.write_text(body)

def overlay(root,work,tree):
    adapter=root/'oracle/adapter'
    tool=work/'linked/apple/tool'
    build=tool/'src/build'
    build.mkdir(exist_ok=True,parents=True)
    reference=tree/'apple/tool/src/build'
    for directory in (tool.parents[1],tool.parent,tool,tool/'src',build):
        origin=tree/directory.relative_to(tool.parents[1])
        for entry in origin.iterdir():
            dest=directory/entry.name
            if entry.name in ('.git','target') or dest.exists() or dest.is_symlink(): continue
            dest.symlink_to(entry)
    put(tool/'src/lib.rs',(reference.parent/'lib.rs').read_text())
    put(tool/'src/build.rs',(reference.parent/'build.rs').read_text()+'\nmod origin_k;\n')
    put(build/'origin_k.rs',(adapter/'bridge.rs').read_text())
    src=(reference/'origin.rs').read_text()
    put(build/'origin.rs',src[:src.index('pub(super) fn compile_for_build_in')]+(adapter/'origin.rs').read_text())
    src=(reference/'origin_product.rs').read_text()
    test=src[src.index('#[cfg(test)]'):src.index('pub(super) fn link(')]
    put(build/'origin_product.rs',src[:src.index('/// Link the Notebook')]+(adapter/'product.rs').read_text()+'\n'+test)
    src=(reference/'account_origin.rs').read_text()
    pre=src[:src.index('/// The sign-in record an account product carries')]
    put(build/'account_origin.rs',pre+(adapter/'account.rs').read_text()+'\n'+src[src.index('#[cfg(test)]\n#[path'):])
    for path in ('account_origin_tests.rs','origin_tests.rs','origin_product_tests.rs'):
        assert (build/path).read_bytes()==(reference/path).read_bytes()
    abi=(work/'abi/group.rs').read_text()
    def trace(m):
        return m[0]+'\n    super::trace("'+m[1]+'");'
    abi=re.sub(r'^pub fn (at_\w+)\(.*?\) -> Result<.*?\{',trace,abi,flags=re.M)
    put(work/'traced.rs',abi)
    return re.findall(r'super::trace\("(at_\w+)"',abi)

def integrated(root,work,tree,env):
    entries=overlay(root,work,tree)
    results=[]
    for title,pkg,suite,filters in [
        ('library','exact-apple-tool',['--lib'],['origin']),
        ('accounts','exact-apple-tool',['--test','account_origin','--test','account_simulator'],[]),
        ('dependent','exact-cli',['--test','table'],['apple_collection_preflight_selects_the_standalone_product']),
    ]:
        trace=work/(title+'.trace')
        trace.unlink(missing_ok=True)
        cmd=['cargo','test','--offline','--locked','--config','profile.test.package.exact-apple-tool.codegen-units=253','-p',pkg,*suite,'--','--test-threads=1',*filters]
        settings=dict(env,ORIGIN_LINK='1',ORIGIN_TRACE=str(trace),RUSTC_WRAPPER=str(root/'oracle/driver.py'))
        out=work/(title+'.log')
        print(' '.join(cmd),flush=True)
        with out.open('w') as f:
            code=subprocess.call(cmd,cwd=tree,env=settings,stdout=f,stderr=subprocess.STDOUT)
        log=out.read_text()
        counts=re.findall(r'test result: \w+. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
        calls=collections.Counter(trace.read_text().splitlines()) if trace.exists() else {}
        result=dict(command=' '.join(cmd),exit=code,calls=calls,passed=sum(int(x[0]) for x in counts),
                    ignored=sum(int(x[2]) for x in counts),failed=sum(int(x[1]) for x in counts))
        if code or not counts or not calls:
            result['error']=log[-3000:].replace(str(work),'$WORK').replace(str(tree),'$TREE')
        results.append(result)
        print(result,flush=True)
        if not counts and code: break
    data=dict(suites=results,unobserved=sorted(set(entries)-set().union(*(r['calls'] for r in results))))
    (root/'integration.json').write_text(json.dumps(data,indent=2)+'\n')
    return data
