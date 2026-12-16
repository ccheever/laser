"""Stage one self-contained mutation root, including committed vector replays."""
from check import work,src,replay,oracle
from join import shared,read,parts
import csv,os,re,shutil,subprocess,sys
root=work/'mutations'
root.mkdir(exist_ok=True)
os.environ["TMPDIR"]=str(root)
inputs=[x for x in parts if '/' not in x]
# Compile all tests that depend on the selected file, with their full
# transitive K dependencies. Keep the entire changed file in that join.
def declarations(s):
    blocks={}
    for block in re.split(r'(?m)^(?=(?:pub )?(?:fn|const|record|sum) )',s):
        m=re.match(r'(?:pub )?(?:fn|const|record|sum) (\w+)',block)
        if m:
            assert m[1] not in blocks
            blocks[m[1]]=block.replace('@export_abi\n','')
    return blocks

vectors=replay((oracle/'vectors.tsv').read_text())[0]
blocks=declarations('\n'.join(read(x) for x in shared+parts)+vectors)
refs={k:set(re.findall(r'\b\w+\b',b))&blocks.keys() for k,b in blocks.items()}
def closure(keys):
    result=set()
    while keys:
        result.update(keys)
        keys=set().union(*(refs[k] for k in keys))-result
    return result

tests={k:closure({k}) for k in refs if k.startswith("test_cl_")}
def stage(x):
    own=set(declarations(read(x)))
    needed=closure({k for k,v in tests.items() if v&own})
    assert own<=needed,own-needed
    shutil.copy(src/x,root/x)
    before=[]
    after=[]
    dest=before
    for name,body in blocks.items():
        if name in own: dest=after
        elif name in needed:
            if name in tests: body='@export_abi\n'+body
            dest.append(body)
    (root/'prefix').write_text('\n'.join(before)+'\n')
    (root/'tests').write_text('\n'+'\n'.join(after))
    return ('if test -n "$ASSET_SHELL_ENV"; then . "$ASSET_SHELL_ENV"; fi; '
            'cat prefix '+x+' tests | grep -v "^from " > fault.lsrk && "$LASER" test fault.lsrk')

os.environ['TMPDIR']=str(work)
def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

allowed={(x['file'],x['line'],x['fault']) for x in rows(src/'mutation-survivors.tsv')}
failures=[]
for x in sys.argv[1:] or inputs:
    assert x in inputs
    command=stage(x)
    result=work/(x+'.tsv')
    result.unlink(missing_ok=True)
    cmd=['kmutate',x,'--root','.', '--jobs',os.getenv('ASSET_JOBS','1'),'--max',os.getenv('ASSET_MUTATIONS','6'),'--seed',os.getenv('ASSET_SEED','2'),'--out',str(work/(x+'.tsv')),'--run',command]
    p=subprocess.run(cmd,cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(x+'.log')).write_text(p.stdout)
    print(x,p.returncode,p.stdout[-480:],flush=True)
    if p.returncode not in [0,1] or not result.is_file():
        sys.exit('mutation check failed')
    trials=rows(result)
    assert len(trials)==int(os.getenv('ASSET_MUTATIONS','6'))
    for trial in trials:
        fault=trial['was']+' to '+trial['became']
        if trial['result']=='refused': continue
        if trial['result']=='SURVIVED' and (x,trial['line'],fault) in allowed: continue
        failures.append((x,trial['line'],fault,trial['result']))
if failures: sys.exit(str(failures))
