"""Generate Rust observations in scratch, compare the pinned replay and audit K."""
from pathlib import Path
import collections, hashlib, json, os, platform, re, shutil, subprocess, sys
if not __debug__: sys.exit("Python assertions required")
here=Path(__file__).resolve().parent
src=here.parent
root=src.parent
sys.path.insert(0,str(root/'oracle'))
import join
from adapter.install import project,install,probes
from deps import prefix
from adapter.integrate import observe,integrate
env=os.environ
mode=sys.argv[1:]
if mode and mode not in (['harvest'],['replay'],['audit-edits'],['probe'],['bench'],['k-only']) and mode[0]!='sweep':
    sys.exit('usage: check.sh [harvest | replay | audit-edits | probe | bench | k-only | sweep [FILE ...]]')
work=Path(env['CARGO_TARGET_DIR']).resolve()/'lower_attributes_check'/('bench' if mode==['bench'] else 'group')
work.mkdir(exist_ok=True,parents=True)
env['TMPDIR']=str(work)
env['CL_ATTR_CASES']=str(work/'geometry.bin')
env.pop('CL_ATTR_SKIP',None)
laser=env['LASER']
commands=collections.defaultdict(list)
def run(key,*args,cwd=work,rung=2,negative=False):
    print(key,flush=True)
    commands[rung].append(' '.join(str(x).replace(str(work),'$WORK').replace(str(src),'.').replace(laser,'laser') for x in args))
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(key+'.log')).write_text(p.stdout)
    if bool(p.returncode)!=negative:
        sys.exit(f'{key} exited {p.returncode}\n'+p.stdout[-3200:])
    return p.stdout

import inputs
pin=inputs.compiler(run('compiler',laser,'--version',rung=1),env['K_PIN'])
snapshots=inputs.snapshots(root)
if not mode:
    # Cargo can supply a bare executable name on Darwin.
    wrapper=here/'adapter/wrapper.py'
    assert run('path_lookup',wrapper,'rustc','--version',rung=1)==run('direct_rust','rustc','--version',rung=1)
    inventory=inputs.coverage(src,Path(env['RUST_TREE']))
overlay=work/'tree'
lower=overlay/'contract/lower/src'
def prepare():
    if overlay.exists(): shutil.rmtree(overlay)
    shutil.copytree(Path(env['RUST_TREE']).resolve(),overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    with (lower/'lib.rs').open('a') as f: f.write('\n#[cfg(test)] mod attribute_cases;\n')
    (lower/'attribute_cases.rs').write_text('\n'.join(p.read_text() for p in [here/'cases.rs',*sorted(here.glob('*_cases.rs'))]))
    project(lower)
    probes(lower)

cargo=['cargo','test','--offline','--locked','-p','contract-lower']
def harvest():
    prepare()
    log=run('reference',*cargo,'--lib','attribute_cases::','--','--nocapture','--test-threads=1',cwd=overlay)
    assert int(re.search(r'^ATTR_GEOMETRY (\d+)',log,re.M).group(1))>=1_000_000
    rows=re.findall(r'^ATTR_VECTOR (.*)$',log,re.M)
    assert rows and 'test result: ok.' in log
    return ''.join(x+'\n' for x in rows)

vectors=here/'vectors.txt'
if mode==['harvest']:
    (work/'vectors.txt').write_text(harvest())
    sys.exit(0)
if not mode:
    assert harvest()==vectors.read_text(),'Rust observations changed'
parts=(src/'sources.txt').read_text().splitlines()
vendor=[src/p for p in parts if p.startswith('vendor/')]
parts=[p for p in parts if not p.startswith('vendor/')]
body='\n'.join(join.joined(src/p) for p in parts)
shutil.copy(root/'types.lsrk',work/'types.lsrk')
deps=prefix(root,body+(here/'tests.lsrk').read_text(),join,vendor)
def library(body):
    return join.import_records(deps+'\n'+body)
source=library(body)
(work/'attributes.lsrk').write_text(source)
def build():
    run('native',laser,'build','attributes.lsrk','--release','--lean','--static-lib','libattributes.a','--emit-abi','abi',rung=1)
    if mode==['k-only']: return []
    entries=[]
    if mode==['bench']:
        shutil.copy(work/'abi/attributes.rs',work/'observed.rs')
    else:
        entries=observe(work,body)
    run('ffi','rustc','--crate-name','cl_ffi','--crate-type=rlib','--edition=2024','-O','observed.rs','-L','.','-l','static=attributes','-o','libcl_ffi.rlib',rung=1)
    return entries
if mode==['probe']:
    prepare()
    print(integrate(work,overlay,lower,run,build(),vectors.read_text(),probe_only=True))
    sys.exit(0)
if mode==['bench']:
    from bench import measure
    build()
    measure(run,work,here)
    sys.exit(0)
groups=collections.defaultdict(list)
for row in vectors.read_text().splitlines():
    group,expr=row.split(' ',1)
    groups[group].append(expr)
tests=(here/"tests.lsrk").read_text()
for path in sorted((src/'repro').glob('*.lsrk')):
    tests+='\n'+path.read_text()
for group,rows in groups.items():
    for i in range(0,len(rows),8):
        tests+=f'\npub fn test_cl_attributes_{group}_{i}() -> bool:\n  facets fuel\n'
        tests+=''.join(f'  if not ({expr}): return false\n' for expr in rows[i:i+8])
        tests+='  return true\n'
(work/'suite.lsrk').write_text(source+tests)
from audit import record
from mutate import regressions
if mode==['audit-edits']:
    regressions(work,run,deps,body,tests)
    sys.exit(0)
if mode[:1]==['sweep']:
    record(work,deps,tests,parts,mode[1:])
    sys.exit(0)
parity=run('parity',laser,'test','suite.lsrk','--native-timeout-ms','3600000')
print(parity[-250:],flush=True)
passed,total=map(int,re.search(r'(\d+)/(\d+) passed',parity).groups())
assert passed==total>0 and '3-arm parity' in parity
if mode==['replay']: sys.exit(0)
verify=run('verify',laser,'verify','attributes.lsrk','--lean',rung=1)
approved,sites=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
publication_faults=[
    ('revision:lease.revision,cond:,','revision:lease.revision,cond:root,','guard_names'),
    ('result[0]=resolved.kind','result[0]=CL_NONE','scope_0'),
    ('as_u64(choice.action)<<32','as_u64(0)<<32','targets'),
    ('  return r\n\npub fn cl_handlers_lookup', '  return 0\n\npub fn cl_handlers_lookup', 'handler_0'),
    ('id_string:tag==3)','id_string:tag==4)','path_loans'),
    ('loan[0]!=generation or row!=loan[1]','loan[0]==0 or row!=loan[1]','guard_replies'),
    ('heap[2+3*i]=part.input','heap[2+3*i]=part.length','expanded'),
    ('return (as_u64(value.offset)<<32)','return (as_u64(pool.len)<<32)','intern'),
    ('row[1]=published.action','row[1]=0','event_rows'),
    ('labels.at(0)+as_u64(start)','labels.at(0)+as_u64(0)','drag_bytes'),
    ('offset:base+item.expr.offset','offset:item.expr.offset','ordinary'),
    ('result[4]=job.first','result[4]=job.second','region_publication'),
    ('op==84: return plan_asm_bool(state:,edit dst:,value:true)','op==84: return plan_asm_bool(state:,edit dst:,value:false)','pattern'),
    ('ledger[k+2]=length','ledger[k+2]=0','ancestors'),
    ('dst:bytes,value:21','dst:bytes,value:20','path_bytes'),
]
faults=[
    ('rows[pos+1]=facts[pair+1]','rows[pos+1]=0','arg_types'),
    ('if tag==7 and inner==4','if tag==7 and inner==3','param_types'),
    ('rows[3]=lo','rows[3]=0','argument'),
    ('return selected+1','return 0','targets'),
    ('kind:,id:ids[i]','kind:,id:0','ordinary'),
    ('input.tail(split+1)','input.tail(split)','message_origin'),
    ('(text or key) and tag==3','(text or key) and tag==4','conversion'),
    ('id_string:tag==3','id_string:tag==0','path_ops'),
    ('if not present: return cl_attributes_diag','if parent.len==0: return cl_attributes_diag','parent'),
    ("rows[4*i]==12","rows[4*i]==11","type_text"),
    ('b"_exact_reuse"','b"_exact_auto"','rewrite'),
    ('schedule[used+1]=j','schedule[used+1]=0','ancestors'),
    ("table[size+slot]=ids[i]","table[size+slot]=0","lookup"),
    ('b"MBNLEnC]eJ"','b"MBNLEnC]eE"','drag'),
    ('b"inset("','b"INSET("','geometry'),
    ('rows[p+4]=order','rows[p+4]=0','chain'),
    ('result[start+1]=source.tag','result[start+1]=2','resolution'),
    ('if matches: size=2','if matches: size=0','reads'),
    ('rows[used]=rows[i]','rows[used]=rows[0]','queries'),
    ('part:b"="','part:b"!"','redirect'),
    ('fallback:320','fallback:321','settings'),
    ('word:b"tablist"','word:b"tabs"','tabs'),
    ('if n==0: n=cl_attributes_placeholder','if n!=0: n=cl_attributes_placeholder','control'),
    ('id:schema[field]','id:0','batch'),
    ('b"DataTransfer"','b"DataTransferX"','transfer'),
    ('if flags!=0: active=true','if flags!=0: active=false','meta'),
    ('b"stack"','b"stacks"','stack'),
    ('left==1 and right==2','left==1 and right==1','routearm'),
    ('request[1]=given','request[1]=count','arity'),
    ('b"lower-handler-arity','b"lower-wrong-arity','aritymsg'),
    ('if inferred==1:','if inferred!=1:','subject'),
    ('b"P!?D!1aFb"','b"P!?D!1aTb"','pattern'),
    ('b"~U5e-Zf"','b"~U5e-Ff"','binding'),
    ('b"row"','b"roW"','div'),
    ('if not explicit: shrink=true','if not explicit: shrink=false','scroll'),
    ('b"caption"','b"cap"','tag'),
    ('n<=65534.0','n<65534.0','content'),
    ('if not found: return 0','if found: return 0','body'),
    ('name:b"pancancel"','name:b"nocancel"','explicit'),
    ('b"popover"','b"popovers"','toggle'),
    ('n!=404.0','n!=403.0','guard'),
    ('row[at+1]=length','row[at+1]=offset','publish'),
    ('b"submit"','b"send"','handler'),
    ('b"reorderdrop"','b"reorder"','payload'),
    ('b"placeholder"','b"missing"','nav'),
    ('if leaves[p]!=1: return 2','if leaves[p]!=1: return 1','id'),
    ('word:b"cached"','word:b"cache"','policy'),
    ('return 2046','return 2047','defaults'),
    ('form!=1 and form!=2','form!=1 and form!=0','action'),
]
# Keep the new Plan faults separate from earlier changes affecting
# the same observations. Each run needs a distinct failure per edit.
for key,path,sample in [('seeded','fault.lsrk',faults),('publication','publication_fault.lsrk',publication_faults)]:
    mutant=body
    assert len({g for _,_,g in sample})==len(sample)
    for old,new,group in sample:
        assert old in mutant,old
        mutant=mutant.replace(old,new,1)
    (work/path).write_text(library(mutant)+tests)
    failed=run(key,laser,'test',path,'--native-timeout-ms','3600000',negative=True)
    for old,new,group in sample:
        assert 'FAIL test_cl_attributes_'+group in failed,(group,failed[-1500:])
audit_edits=regressions(work,run,deps,body,tests)
entries=build()
portable=source+tests.replace('pub fn test_cl_attributes_', '@export_abi\npub fn test_cl_attributes_')
(work/'portable.lsrk').write_text(portable)
wasm=[laser,'build','portable.lsrk','--target=wasm32','--release','--lean']
for name in re.findall(r'^pub fn (test_cl_attributes_\w+)',tests,re.M):
    wasm+=['--wasm-export','laser_'+name]
run('wasm',*wasm)
print(run('wasm_run','node',here/'wasm.js',str(total)))
audit,pins,changed=record(work,deps,tests,parts)
if mode==['k-only']: sys.exit(0)
results=integrate(work,overlay,lower,run,entries,vectors.read_text())
commands[2].append('python3 -B oracle/check.py sweep (only changed inputs)')
commands[3].append('attribute_cases:: --nocapture --test-threads=1 (control and one bypass per export)')
results['probe_entries']=entries
results['probe_vectors']=sum(map(len,groups.values()))
def digest(b): return hashlib.sha256(b).hexdigest()
result=dict(host=platform.platform(),rust=run('rust','rustc','--version',rung=1).strip(),
    pins=dict(exact3=env['EXACT3_PIN'],compiler=pin),base=snapshots,coverage=inventory,laser_sha256=digest(Path(shutil.which(laser)).read_bytes()),
    types_sha256=digest((work/"types.lsrk").read_bytes()),
    source_sha256=digest(source.encode()),tests_sha256=digest(tests.encode()),vectors_sha256=digest(vectors.read_bytes()),
    rung1=dict(commands=commands[1],approved=approved,residual=sites-approved),
    rung2=dict(commands=commands[2],audit_edits=audit_edits,tests=passed,vectors={g:len(v) for g,v in groups.items()},refused=len(faults)+len(publication_faults),wasm=total,
        kmutate=dict(seed=1153,maximum=40,jobs=2,compiler=pins,swept=changed,
            audit_sha256=digest((work/'audit.tsv').read_bytes()),inputs_sha256=digest((work/'mutation-pins.json').read_bytes()),
            samples=dict(collections.Counter(r['file'] for r in audit)),
            refused=dict(collections.Counter(r['file'] for r in audit if r['result']=='refused')))),
    rung3=dict(commands=commands[3],results=results))
report=json.dumps(result,indent=2)+'\n'
(work/'evidence.json').write_text(report)
# The parent runs in a private stage with the original report removed.
# Never replace a report in a source checkout.
if not (src/'evidence.json').exists():
    with (src/'evidence.json').open('x') as f: f.write(report)
print('fresh evidence',work/'evidence.json')
