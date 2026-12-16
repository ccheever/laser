"""Run each targeted fault and its unchanged witness in the same three-arm test."""
import json, os, re, subprocess
from pathlib import Path as P

cfg=json.loads(P('oracle/config.json').read_text())
work=P(os.environ['CARGO_TARGET_DIR']).resolve()/('probe-'+cfg['name'])
work.mkdir(exist_ok=True,parents=True)
prefix=''.join(P(f+'.lsrk').read_text().expandtabs(2)+'\n' for f in cfg['pre'])
source=P('port.lsrk').read_text().expandtabs(2)
checks='\n'.join(P('oracle/'+f+'.lsrk').read_text().expandtabs(2) for f in ['checks','vectors'])
def functions(text):
    pattern=r'^(?:pub )?fn (\w+)\([^\n]*\n(?:[ \t]+[^\n]*\n)+'
    return {m[1]:m[0].replace('pub fn ','fn ',1) for m in re.finditer(pattern,text+'\n',re.M)}
original=functions(source+'\n'+checks)
def isolate(mapping,name,tag):
    needed={name}
    while True:
        calls={n for f in needed for n in re.findall(r'\b(\w+)\(',mapping[f]) if n in mapping}
        if calls<=needed:break
        needed.update(calls)
    text='\n'.join(v for k,v in mapping.items() if k in needed)
    return re.sub(r'\b('+'|'.join(sorted(needed))+r')\(',lambda m:tag+m[0],text)
program=[prefix]
seeds=[]
for line in P('oracle/seeds.tsv').read_text().splitlines():
    name,old,new=line.split('\t')
    if source.count(old)!=1: raise ValueError(old)
    tag='mut'+str(len(seeds))+'_'
    altered=functions(source.replace(old,new)+'\n'+checks)
    program.append(isolate(original,name,'ok'+tag))
    program.append(isolate(altered,name,tag))
    program.append(f'pub fn test_{tag}witness() -> bool:\n  facets fuel\n  return ok{tag}{name}() and not {tag}{name}()\n')
    seeds.append([name,old,new])
(work/'faults.lsrk').write_text('\n'.join(program))
cmd=[os.environ['LASER'],'test','faults.lsrk','--json']
p=subprocess.run(cmd,cwd=work,capture_output=True,text=True)
if p.returncode:
    raise SystemExit((p.stdout+p.stderr)[-2000:])
result=json.loads(p.stdout)
assert result['passed']==len(seeds) and result['ok'] and len(result['arms'])==3
data=dict(compiler=os.environ['K_PIN'],exact3=os.environ['EXACT3_PIN'],command='laser test faults.lsrk --json',
          refused=result['passed'],arms=result['arms'],faults=seeds)
P('mutations.json').write_text(json.dumps(data,indent=2)+'\n')
print(cfg['name'],result['passed'],'targeted refusals')
