"""Compare every unmodified suite verdict by name, including after stack aborts."""
import collections, gzip, hashlib, json, os, re, runpy, subprocess
from pathlib import Path

root=Path(__file__).resolve().parents[1]
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'component'
tree=work/'tree'
original=Path(os.environ['RUST_TREE']).resolve()
helper=root.parent/'oracle/adapter'
env=dict(os.environ,CLI_WORK=str(work),EXACT_ROOT=str(tree),TMPDIR=str(work))
for var in ['CARGO_BIN_EXE_contract','CARGO_MANIFEST_DIR','COMPONENT_LOG']:
    env.pop(var,None)
command=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
recover=runpy.run_path(str(root.parent/'locations/oracle/recover.py'))['recover']

def prepare():
    subprocess.run(['python3',helper/'integrate.py','stock','component_cases'],cwd=work,env=env,check=True)
    for name in ('lib.rs','component_costs.rs'):
        (tree/'contract/cli/src'/name).touch()

def clean(text):
    return text.replace(str(tree),'$TREE').replace(str(work),'$WORK').replace(str(original),'$RUST_TREE').replace(str(work.parent),'$CARGO_TARGET_DIR').replace(str(Path.home()),'$HOME')

def suite(stage):
    for rel in (root/'coverage.csv').read_text().splitlines()[1:]:
        path=rel.split(',')[0]
        assert (tree/path).read_bytes()==(original/path).read_bytes()
    log=work/(stage+'.log')
    print(stage,' '.join(command),flush=True)
    with log.open('w') as out:
        result=subprocess.run(command,cwd=tree,env=env,stdout=out,stderr=subprocess.STDOUT)
    text=log.read_text()
    assert result.returncode in (0,101), clean(text[-1500:])
    extra=recover(text,tree,env,work/(stage+'-recovered.log'))
    parts=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',text,maxsplit=1,flags=re.M)
    assert len(parts)==2,clean(text[-2000:])
    parts[0]+='\n'+extra
    record=dict(stage=stage,command=' '.join(command),exit=result.returncode,
                log=stage+'.log',recovered=extra.count(' ... '),aborted=re.findall('^ABORT .*$',extra,re.M))
    for name,section in zip(['contract','exact-agent-mcp'],parts):
        verdicts=re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)',section,re.M)
        totals=collections.Counter(s for _,s in verdicts)
        record[name]=dict(passed=totals['ok'],ignored=totals['ignored'],failed=sorted(n for n,v in verdicts if v=='FAILED'))
        print(stage,name,totals,record['aborted'],flush=True)
        names='\n'.join(sorted(n for n,_ in verdicts)+sorted(record['aborted'] if name=='contract' else []))
        record[name]['inventory']=hashlib.sha256(names.encode()).hexdigest()
        assert totals['ok']
    assert bool(result.returncode)==bool(record['aborted'] or record['contract']['failed'] or record['exact-agent-mcp']['failed'])
    targets={name for name,_ in map(json.loads,gzip.open(root/'oracle/trace.jsonl.gz'))}
    selected={n:v for n,v in re.findall(r'^test (\S+) \.\.\. (ok|FAILED)',parts[0],re.M) if n in targets}
    record['assigned']=dict(passed=sum(v=='ok' for v in selected.values()),failed=sorted(n for n,v in selected.items() if v=='FAILED'))
    assert selected.keys()==targets,targets-selected.keys()
    if 'fatal runtime error' in text:
        record['crash']=re.findall(r'^.*(?:overflowed its stack|fatal runtime error).*$',text,re.M)
    # Keep the complete output in scratch, and the reported failure excerpts for review.
    excerpts=re.findall(r'---- [^\n]+ stdout ----.*?(?=\nfailures:|\n---- )',text+'\n'+extra,re.S)
    record['output']=[clean(s)[:520] for s in excerpts]
    (work/(stage+'.json')).write_text(json.dumps(record,indent=2))
    return record

def compare():
    prepare()
    return adapted_comparison(suite('stock'))

def adapted_comparison(stock):
    from probe import probe
    stock['corpus']=probe('stock',root,work,tree,original,env)
    install=subprocess.check_output(['python3',root/'oracle/adapter/install.py'],cwd=work,env=env,text=True)
    env.update(RUSTC_WRAPPER=str(helper/'compiler.py'),
               RUSTDOCFLAGS='-L dependency='+str(work)+' --extern cli_k='+str(work/'libcli_k.rlib'))
    adapted=suite('adapted')
    adapted['corpus']=probe('adapted',root,work,tree,original,env)
    adapted['controls']=probe('controls',root,work,tree,original,env)
    a,n=map(int,re.search(r'LEAN (\d+)/(\d+)',install).groups())
    adapted.update(install='python3 oracle/adapter/install.py',costs_approved=a,costs_residual=n-a)
    return [stock,adapted]

if __name__=='__main__':
    results=compare()
    (work/'integration.json').write_text(json.dumps(results,indent=2))
