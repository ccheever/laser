import json, os, re, shutil, subprocess, sys
from pathlib import Path as P
work=P(os.environ['CARGO_TARGET_DIR']).resolve()/'forma_view'
tree=work/'reference'
rust=P(os.environ['RUST_TREE']).resolve()
src=tree/'contract/cli/src'
def stage():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=lambda d,n:['target','.git'] if P(d)==rust else [])
        subprocess.run(['git','init','-q'],cwd=tree,check=True)
        subprocess.run(['git','add','-f','.'],cwd=tree,check=True)
    import design
    design.reset(tree,rust)
    for f in ('forma_answers','forma_base','forma_explain','forma_packages','main'):
        path=src/(f+'.rs')
        orig=rust/'contract/cli/src'/path.name
        if path.read_bytes()!=orig.read_bytes():shutil.copyfile(orig,path)
    for f in [src/'location_adapter.rs',src/'use_adapter.rs',src/'asset_adapter.rs',src/'tuple_adapter.rs',src/'fv.rs',src/'fv_bindings.rs',src.parent/'build.rs']:
        assert not (rust/f.relative_to(tree)).exists()
        f.unlink(missing_ok=True)
def environment():
    temp=work.parent.parent/'fvtemp'
    temp.mkdir(exist_ok=True)
    return dict(os.environ,CARGO_TARGET_DIR=str(tree/'target'),TMPDIR=str(temp),FV_LIB=str(work),
                CARGO_PROFILE_TEST_DEBUG='0',RUST_MIN_STACK='16777216')
def collect(data):
    return re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)',data,re.M)

def counts(pairs):
    return {s:sum(v==s for _,v in pairs) for s in ('ok','FAILED','ignored','aborted')}

def finish_it(data,label):
    # An abort stops libtest from starting later cases. Run each missing
    # case in its own process, including the one that aborted.
    run=re.search(r'Running tests/it/main.rs \(([^)]+)\)',data)
    assert run
    exe=tree/run.group(1)
    section=data[run.end():].split('     Running ')[0]
    seen=dict(collect(section))
    names=subprocess.check_output([exe,'--list'],text=True,cwd=src.parent,env=environment())
    names=re.findall(r'^(\S+): test$',names,re.M)
    assert names and set(seen)<=set(names)
    extra={}
    with (work/(label+'-tail.log')).open('w') as output:
        for name in names:
            if name in seen:continue
            p=subprocess.run([exe,'--exact',name,'--test-threads=1'],cwd=src.parent,env=environment(),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            output.write(p.stdout)
            extra[name]=dict(collect(p.stdout)).get(name,'aborted')
    seen.update(extra)
    print(label,'it',len(names),'retried',counts(extra.items()),flush=True)
    return dict(total=len(names),retried=counts(extra.items()),counts=counts(seen.items()),
                aborted=sorted(k for k,v in seen.items() if v=='aborted'),
                failures=sorted(k for k,v in seen.items() if v=='FAILED'))

def suite(label):
    cmd=['cargo','test','--locked','--offline','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
    log=work/(label+'.log')
    with log.open('w') as output:
        result=subprocess.run(cmd,cwd=tree,env=environment(),stdout=output,stderr=subprocess.STDOUT)
    data=log.read_text(errors='replace')
    pairs=collect(data)
    summary=counts(pairs)
    print(label,result.returncode,summary,flush=True)
    if not pairs: raise RuntimeError(data[-1500:])
    it=finish_it(data,label)
    dependent=counts(collect(data.split('out/exact_agent_mcp-',1)[1]))
    assert dependent["ok"] and not dependent["FAILED"]
    snippets=[]
    lines=data.splitlines()
    for i,line in enumerate(lines[:-1]):
        if line.startswith("thread '") and 'panicked at' in line:
            text=' '.join(lines[i:i+3]).replace(str(tree),'$TREE').replace(str(work.parent.parent),'$SCRATCH')
            snippets.append(re.sub(r'\(\d+\) panicked','panicked',text)[:360])
    return dict(command=' '.join(cmd),exit=result.returncode,counts=summary,output=snippets,
                failures=sorted(n for n,s in pairs if s=='FAILED'),it=it,dependent=dependent,
                rerun="it --list then it --exact <unreported name> --test-threads=1",
                targets=re.findall(r'to rerun pass .-p contract --test (\w+)',data),
                stack_overflow='has overflowed its stack' in data)
if __name__=='__main__':
    stage()
    (work/'stock.json').write_text(json.dumps(suite('stock')))
