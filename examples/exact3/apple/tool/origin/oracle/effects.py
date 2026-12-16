"""Compare positive linked fixture results with stock, controlling device Cargo only."""
import os,shutil,json,subprocess,collections
import dependence,fallback
from pathlib import Path
from integration import put

def effects(root,work,tree,env):
    results={}
    commands=[]
    for mode in ('stock','linked'):
        linked=mode=='linked'
        test=work/('fixtures-'+mode)
        base=work/'providers'
        source=base/'linked' if linked else work/'overlay'
        test.mkdir(exist_ok=True)
        dest=test/('linked' if linked else 'overlay')
        # Copy only the small set of physical overlay modules. All fixture
        # modifications first unlink any individual reference symlink.
        if dest.exists(): shutil.rmtree(dest)
        shutil.copytree(source,dest,symlinks=True)
        modules=dest/'apple/tool/src/build'
        if linked:
            for file in ('liborigin.a','traced.rs'): shutil.copyfile(base/file,test/file)
            entries=dependence.instrument(root,test/'traced.rs')
            inventory=fallback.inject(root,tree,modules)
            for name,extra in [('origin_product','harvest'),('origin_tests','origin_cases'),('account_origin_tests','account_cases')]:
                path=modules/(name+'.rs')
                put(path,path.read_text()+'\n#[cfg(test)]\n'+(root/'oracle'/(extra+'.rs')).read_text())
        module=modules/'origin_product.rs'
        put(module,module.read_text()+'\n#[cfg(test)]\n'+(root/'oracle/archive.rs').read_text())
        recipe=modules/'catalogue_recipe.rs'
        text=recipe.read_text()
        start=text.index('{',text.index('pub(super) fn run_recipe_command('))+1
        end=text.index('\n}',start)
        put(recipe,text[:start]+'\n'+(root/'oracle/recipe.rs').read_text()+text[end:])
        trace=test/'trace'
        trace.unlink(missing_ok=True)
        output=test/'rows.json'
        paths=[output.with_suffix(ext) for ext in ('.json','.account','.admit','.archive','.adapters')]
        for p in paths: p.unlink(missing_ok=True)
        settings=dict(env,ORIGIN_WORK=str(test),ORIGIN_TRACE=str(trace),RUSTC_WRAPPER=str(root/'oracle/driver.py'),
                      ORIGIN_RECIPE=str(work/'completion.json'),ORIGIN_VECTORS=str(output))
        settings.pop('EXACT_HOURLY_PRIVATE_TARGET',None)
        settings['EXACT_HOURLY_PRODUCTS']=str(work/'out/products')
        if linked: settings['ORIGIN_LINK']='1'
        cmd=['cargo','rustc','--offline','--locked','-p','exact-apple-tool','--lib','--profile','test','--message-format=json','--','--cfg','origin_fixture_'+mode]
        commands.append(' '.join(cmd))
        p=subprocess.run(cmd,cwd=tree,env=settings,text=True,stdout=subprocess.PIPE)
        items=[json.loads(line) for line in p.stdout.splitlines() if line.startswith('{')]
        if p.returncode:
            for obj in items:
                if obj.get('message',{}).get('level')=='error':print(obj['message']['rendered'])
            raise RuntimeError(mode)
        binary=next(m['executable'] for m in items if m.get('executable') and m['target']['name']=='exact_apple_tool')
        (test/"binary").write_text(binary)
        subprocess.run([binary,'harvest_origin_vectors','--test-threads=1'],env=settings,cwd=tree,check=True)
        results[mode]=[json.loads(p.read_text()) for p in paths]
    for i,(a,b) in enumerate(zip(*results.values())):
        assert len(a)==len(b)
        for j,(x,y) in enumerate(zip(a,b)):
            if x!=y: raise AssertionError((i,j,str(x)[:900],str(y)[:900]))
    rows=sum(results['stock'][:3],[])
    assert rows==json.loads((root/'oracle/vectors.json').read_text())
    counts=collections.Counter(trace.read_text().splitlines())
    missing=json.loads((root/'joined.json').read_text())['unobserved']
    assert not set(missing)-counts.keys(),set(missing)-counts.keys()
    data=dict(commands=commands,filter='harvest_origin_vectors --test-threads=1',rows=len(rows),
              archive=len(results['stock'][3]),calls=counts,fixture='external Cargo completion only')
    data['adapter_entries']=inventory
    data['forwarders']=sorted(fallback.forwarders)
    data['fallbacks']=fallback.check(binary,tree,settings,paths,results['stock'],counts,test)
    data['dependencies']=dependence.check(binary,tree,settings,paths,entries,results['stock'],test)
    (root/'effects.json').write_text(json.dumps(data,indent=2)+'\n')
    return data
if __name__=='__main__':
    print(effects(Path.cwd(),Path(os.environ['ORIGIN_WORK']),Path(os.environ['RUST_TREE']),dict(os.environ)))
