"""Rebuild the unmodified oracle and replay its projections on every backend."""
from pathlib import Path
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import hashlib, json, os, platform, re, shutil, struct, subprocess, sys, tempfile
from join import src, lower, library, stage

oracle = src/'oracle'
env = os.environ
laser = env['LASER']
if not env.get('CARGO_TARGET_DIR'):
    env['CARGO_TARGET_DIR'] = tempfile.mkdtemp(prefix='lower-check.')
target = Path(env['CARGO_TARGET_DIR']).resolve()
env['CARGO_TARGET_DIR'] = str(target/'reference')
env.setdefault('LASER_CACHE_DIR', str(target/'laser-cache'))
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(prefix='collections.', dir=target))
env['TMPDIR'] = str(work)
print(work, flush=True)
mode = sys.argv[1:]
vectors = oracle/'vectors.jsonl'
commands = []

def run(*cmd, cwd=work, label=None, reject=False):
    commands.append(' '.join(map(str, cmd)).replace(str(work),'$BUILD').replace(str(target),'$CARGO_TARGET_DIR').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(str(src),'$GROUP').replace(laser,'laser'))
    if cmd[0]=='rustc' and '-L' in cmd:
        commands[-1]=commands[-1].split(' -L ')[0]+' [library paths from Cargo artifacts or generated ABI]'
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if label:
        (work/(label+'.log')).write_text(p.stdout)
    if (p.returncode != 0) != reject or (reject and 'FAIL test_cl_' not in p.stdout):
        print(p.stdout[-3000:],flush=True)
        sys.exit(f'unexpected exit {p.returncode} for {label or cmd[0]}')
    return p.stdout

def lit(s):
    if isinstance(s,int): return str(s).lower()
    if isinstance(s,list):
        s = b''.join(struct.pack('<I',w) for w in s)
    elif isinstance(s,str):
        s = s.encode()
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in (34,92) else f'\\x{x:02x}' for x in s)+'"'

def suite(rows, plans=True):
    code = (oracle/'replay.lsrk').read_text()+'\n'+(oracle/'limits.lsrk').read_text()+'\n'+(oracle/'seams.lsrk').read_text()+'\n'+(oracle/'handles.lsrk').read_text()+'\n'+(oracle/'selection.lsrk').read_text()+'\n'+(oracle/'jobs.lsrk').read_text()
    if plans:
        from plan import cases
        code+='\n'+cases((oracle/'envelopes.jsonl').read_text(),lit)
    for i,line in enumerate(rows):
        tag,*values = json.loads(line)
        labels = dict(names='text ends expected',notice='code name horizontal expected',overflow='n descriptor admission',dimension='bits expected',fixture='n expected',filter='offsets count',held='tag served kind inner expected',axis='name value horizontal id',reach='text status',port='ds a b text expect',actions='events coords table error expected',
            graphql='path ok',paths='text fields expected',write='input expected',
            slot='subject i name init',status='name slots expected',subject='reads expected',
            order='key field served ordered descending account paged result',
            bound='n words visits bound admission',set='fields key args expected')[tag].split()
        if tag in ('write','slot','subject','status','order'): values[-1]=bytes(values[-1])
        if len(labels)!=len(values):
            raise ValueError(f'vector {i} ({tag}) expects {len(labels)} fields, got {len(values)}')
        args = ', '.join(f'{k}: {lit(v)}' for k,v in zip(labels,values))
        effects = 'fuel' if tag=='names' else 'no_gc, fuel'
        code += f'\npub fn test_cl_col_{tag}_{i}() -> bool:\n  facets {effects}\n  return cl_col_test_{tag}({args})\n'
    return code

def parity(source, tests, label, reject=False):
    (work/(label+'.lsrk')).write_text(source+'\n'+tests)
    out = run(laser,'test',label+'.lsrk','--native-timeout-ms','3600000',label=label,reject=reject)
    if not reject:
        print(out,flush=True)
        n,total = map(int,re.search(r'(\d+)/(\d+) passed',out).groups())
        assert '3-arm parity' in out and n==total and n>0
        return n

def base_versions():
    snapshots = lower.parents[1]/'base/snapshot'
    versions = sorted(s for s in snapshots.glob('[0-9][0-9][0-9]') if s.is_dir())
    files = sorted((lower/'vendor/base').rglob('*.lsrk'))
    if not versions or not files:
        sys.exit('missing shared base or published snapshots')
    matches = {}
    for file in files:
        name = file.relative_to(lower/'vendor/base')
        data = file.read_bytes()
        match = next((v.name for v in reversed(versions)
                      if (v/name).is_file() and (v/name).read_bytes()==data), None)
        print('base',match or 'unpublished',name,flush=True)
        if match != versions[-1].name:
            sys.exit(f'stale or unpublished base file {name}')
        matches[str(name)] = match
    return matches

base = base_versions()
stage(work)
source = library()
names = re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',source)
duplicates=[name for name,n in Counter(names).items() if n>1]
if duplicates: sys.exit(f'duplicate declarations: {duplicates}')
pin=Path(env['KPORT'])/'compiler-pin' if 'KPORT' in env else None
def compiler():
    if pin and pin.is_file() and pin.read_text().strip()!=env['K_PIN']: sys.exit('refresh the compiler environment')
    return (env['K_PIN'],
            hashlib.sha256(Path(laser).read_bytes()).hexdigest())
if not mode: started=compiler()
def subset(module,raw):
    tags=dict(envelope=[],job=[],reports=[],assembly=[],metrics=[],selection=[],field_facts=[],document_view=[],loans=[],arguments=[],margin=[],session=[],bodies=[],symbols=['names'],refusals=['notice'],port=['port'],work=['bound','fixture','filter','overflow'],actions=['actions','held','status','slot','subject'],
        writes=['write','set'],origin=['order'],served=['graphql','paths'],flow=['axis','reach','dimension'])
    return suite([r for r in raw.splitlines() if json.loads(r)[0] in tags[module]],plans=module=='envelope')

from focus import focus, plan_focus
if mode in (['fast'],['probe']):
    if env['CL_MODULE'] in ('assembly','session','bodies'):
        (work/'collections.lsrk').write_text(source)
        plan_focus(work)
    module=env['CL_MODULE']
    selected=focus(source,subset(module,vectors.read_text()),module)
    if mode==['fast']:
        # Run the same focused K tests once natively. Return the first
        # failing test's index, leaving traps and entry errors fatal.
        names=re.findall(r'(?m)^pub fn (test_cl_\w+)\(',selected)
        assert names
        calls=''.join(f'  if not {name}(): return {i}\n' for i,name in enumerate(names,1))
        (work/'fast.lsrk').write_text(selected+'\npub fn main() -> u32:\n  facets fuel\n'+calls+'  return 0\n')
        result=int(run(laser,'run','fast.lsrk',label='fast').strip())
        if result: sys.exit('FAIL '+names[result-1])
        print(len(names),'native tests passed')
    else:
        parity(selected,'','parity')
    sys.exit(0)
if mode==['replay']:
    parity(source,suite(vectors.read_text().splitlines()),'parity')
    sys.exit(0)

if mode not in (['kernels'],['build']):
    tree = Path(env.get('RUST_TREE') or env.get('EXACT3_BASE') or '').resolve()
    manifest = tree/'contract/lower'
    if not (manifest/'Cargo.toml').is_file():
        sys.exit('Set RUST_TREE or EXACT3_BASE to the pinned reference tree')
    env['RUST_TREE'] = str(tree)
    env['CARGO_MANIFEST_DIR']=str(manifest)
tests = ['origin_lowering','origin_row_kinds','origin_set','served_lowering']
cases_seen=set()
def harness():
    output=run('cargo','test','--offline','--locked','-p','contract-lower','--no-run',
               '--test','origin_lowering','--message-format=json',cwd=tree,label='cargo')
    deps={}
    paths=set()
    for row in map(json.loads,filter(lambda line:line.startswith('{'),output.splitlines())):
        for f in row.get('filenames',[]):
            paths.add(Path(f).parent)
            if f.endswith('.rlib'):
                deps[row['target']['name']]=f
    args = ['rustc','--edition=2021','--test','harvest.rs','-o','harvest']
    for d in sorted(paths):
        args.extend(['-L',f'dependency={d}'])
    for name in ['serde_json','sha2','exact_kernel_style','exact_plan','contract_syntax','contract_types','contract_analyze','contract_lower']:
        args.extend(['--extern',f'{name}={deps[name]}'])
    root=(oracle/'harvest.rs').read_text()
    for t in tests:
        f=manifest/'tests'/(t+'.rs')
        code=f.read_text().replace('contract_syntax::parse(', 'crate::parse(').replace('contract_syntax::fmt::format(', 'crate::format(')
        code=code.replace('"../../', '"'+str(f.parent)+'/../../')
        (work/f.name).write_text(code)
        root+=f'\nmod {t};\n'
    (work/'harvest.rs').write_text(root)
    run(*args,label='compile_harvest')
    res=run('./harvest','--test-threads=1',label='harvest')
    inputs=(work/'inputs').read_text().splitlines()
    cases={json.loads(row)[0] for row in inputs}
    cases_seen.update(cases)
    assert int(re.search(r'(\d+) passed',res)[1])==len(cases)
    original=(manifest/'src/origin/work.rs').read_text()
    def section(a,b):
        i=original.index(a)
        return original[i:original.index(b,i)]
    (work/'work.rs').write_text('use std::fmt::Write; use exact_plan::collection::CollectionPlan;\n'+section('#[derive','fn visits')+section('fn seeded_filter_visits','#[test]')+section('fn within_descriptor_bound','#[test]')+
        section('fn within_admission_bound','#[test]')+(oracle/'probes.rs').read_text())
    shutil.copyfile(oracle/'adapter/actions.rs',work/'actions.rs')
    (work/'vectors.rs').write_text((oracle/'vectors.rs').read_text().replace(
        'fn main() {','fn main() { live_collection();')+'\nuse contract_lower as lower;\n'+
        (oracle/'adapter/live.rs').read_text())
    run('rustc','--edition=2021','vectors.rs','-o','vectors',*args[6:],label='compile_vectors')
    raw=run('./vectors',label='vectors')
    counts=dict(cases=len(cases),calls=len(inputs),distinct=len(set(json.loads(row)[1] for row in inputs)))
    print(counts,flush=True)
    run('rustc','--edition=2021',oracle/'envelopes.rs','-o','envelopes',*args[6:],label='compile_envelopes')
    envelopes=run('./envelopes',label='envelopes')
    if envelopes!=(oracle/'envelopes.jsonl').read_text(): sys.exit('envelope fixture drift')
    counts['envelopes']=len(envelopes.splitlines())
    return raw,counts,args[6:]

if mode not in ([],['record'],['bench'],['kernels'],['build']): sys.exit('usage: ./check.sh [bench|replay|record|kernels|build|fast|probe]')
if mode in (['kernels'],['build']):
    raw=vectors.read_text()
elif mode!=['bench']:
    raw,counts,reference_args=harness()
    if mode==['record']:
        (work/'vectors.jsonl').write_text(raw)
        sys.exit(0)
    if vectors.read_text()!=raw: sys.exit('reference drift, inspect vectors.log')

# Native consumers import the live shared records from a staged sibling.
# Differential tests keep the same complete single-file join as the Wasm suite.
shutil.copyfile(lower/'types.lsrk',work/'types.lsrk')
native=source
(work/'collections.lsrk').write_text(native)
(work/'joined.lsrk').write_text(source)
verify=run(laser,'verify','collections.lsrk','--lean',label='verify')
approved,sites=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
run(laser,'build','collections.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libcollections.a',label='native')
if mode==['build']:
    print('Lean',approved,'of',sites,'native sites approved')
    sys.exit(0)
from adapter.bypass import instrument,verify as verify_bypass
if not mode: instrument(work/'abi/collections.rs')
abi=['rustc','--edition=2021','--crate-name','cl_ffi','--crate-type=rlib','abi/collections.rs','-O','-L','.','-l','static=collections','-o','libcl_ffi.rlib']
run(*abi,label='ffi')
if mode==['bench']:
    # Standalone rustc needs linkable objects from Cargo on macOS.
    env['CARGO_PROFILE_RELEASE_LTO']='false'
    artifacts=run('cargo','test','--offline','--locked','--release','--test','origin_lowering','--no-run','--message-format=json','-p','contract-lower',cwd=tree,label='reference')
    flags=[]
    for row in map(json.loads,filter(lambda line:line.startswith('{'),artifacts.splitlines())):
        for f in row.get('filenames',[]):
            flags.extend(["-L",f"dependency={Path(f).parent}"])
            if f.endswith('.rlib'):
                flags.extend(['-L',f'dependency={Path(f).parent}'])
                name=row['target']['name']
                if name in ('contract_lower','contract_syntax'):
                    flags.extend(['--extern',f'{name}={f}'])
    run('rustc','--edition=2021','-O','-C','panic=abort',oracle/'bench.rs','-o','bench','--extern','cl_ffi=libcl_ffi.rlib',*flags,label='bench_compile')
    print(run(sys.executable,'-B',oracle/'measure.py',label='bench'))
    sys.exit(0)
if not mode:
    from theme import compare
    compare(work,tree,bypass=True)
    from generated import reference
    reference(manifest,work)
    shutil.copyfile(oracle/'generate.rs',work/'generate.rs')
    shutil.copyfile(oracle/'index.rs',work/'index.rs')
    run('rustc','--edition=2021','-O','generate.rs','-o','generate','--extern',
        'cl_ffi=libcl_ffi.rlib',*reference_args,label='compile_generator')
    comparison=run('./generate',label='generator')
    print(comparison,flush=True)
    generated=dict(v.split('=') for v in comparison.split())
    seed=generated.pop('seed')
    assert set(generated)=={'attributes','fields','coercions','keys','lookups','instructions','bodies','modes','symbols','refusals','reports','reach','graphql','fetch','paths','port','draft','subject'}
    draft_ns={n:int(ns) for n,ns in (line.split() for line in (work/'index-times').read_text().splitlines())}
    generated={name:int(n) for name,n in generated.items()}
    assert min(generated.values())>=1_000_000
    # Cargo has two workers. Run one K check alongside the hosted tests.
    executor=ThreadPoolExecutor(max_workers=1)
    hosted=executor.submit(run,sys.executable,'-B',oracle/'adapter/run.py',label='adapter')
replay=suite(raw.splitlines())
total=parity(source,replay,'parity')
mutations=[('port','if decls[0]!=0 or decls[6]!=0','if decls[0]!=0 and decls[6]!=0'),
           ('port','at=7','at=1'),('port','if row.len<9: return 2','if row.len<9: return 5')]
mutations.extend([
    ('envelope','failure.x>failure.y','failure.x>=failure.y'),
    ('envelope','ends.len<4 or writes.len%7','ends.len<=4 or writes.len%7'),
    ('reports','if result==2: name=8','if result==2: name=1'),
    ('reports','rows.at(index).origin+1','rows.at(index).origin'),
    ('assembly','at>pool.len or n==0 or n>pool.len-at','n==0 or n>pool.len-%at'),
    ('flow','if value<0.0: return 1','if value<=0.0: return 1'),
    ('session','if id==CL_NONE: return CL_NONE\n    if cl_col_is_margin','if id!=CL_NONE: return CL_NONE\n    if cl_col_is_margin'),
    ('session','inline>names.len or index.len<3','inline>names.len or index.len<=3'),
    ('bodies','if at>pool.len or size==0 or size>pool.len-at','if false'),
    ('assembly','bind=true','bind=false'),
    ('assembly','label: fixups[2*i+1]','label: 0'),
    ('assembly','value: ty','value: 0'),
    ('metrics','if column==4: return 2','if column==4: return 1'),
    ('metrics','if result.status!=0 or result.tag!=1','if result.status!=0 or result.tag==1'),
    ('bodies','receipt[5]=admitted.offset','receipt[5]=pool.len'),
    ('session','row[3]=value.expr.len','row[3]=value.expr.offset'),
    ('arguments','return code+1','return 1'),
    ('field_facts','dst[at]=as_u32(hit>>32)','dst[at]=0'),
    ('field_facts','return 5+ty.aux','return 5'),
    ('loans','dst[1]=found.ref_id','dst[1]=0'),
    ('loans','if ty.tag==3: return 3','if ty.tag==3: return 4'),
    ('document_view','sign=sign^0x8000000000000000','sign=0'),
    ('document_view','return visits.at(id).node+1','return 0'),
    ('bodies','receipt[6]=state.job.pending\n  return bodies.at(0).type_id','receipt[6]=0\n  return bodies.at(0).type_id'),
    ('arguments','dst[i*2]=visit.node','dst[i*2]=0'),
    ('arguments','fragment: true, rows: row','fragment: false, rows: row'),
    ('margin','spans[6]<=spans[2]','spans[6]<spans[2]'),
    ('session','if i<paired: shared=i','if i>paired: shared=i'),
    ('session','dst[at+1]=as_u32(count!=0)','dst[at+1]=as_u32(count==0)'),
    ('session','if handle==0: return 0','if handle==0: return 1'),
    ('bodies','receipt[3]=result.length','receipt[3]=0'),
    ('symbols','if ticket==next: next+=1','if ticket!=next: next+=1'),
    ('symbols','pair[1]=statuses[p+1]','pair[1]=statuses[p]'),
    ('refusals','if code==19:', 'if code==18:'),
    ('served','count>127','count>=127'),
    ('actions','table[p+3]<at[3]', 'at[3]<table[p+3]'),
    ('actions','0..<4:\n    if table[(lo*6)+i]', '0..<3:\n    if table[(lo*6)+i]'),
    ('flow','if (bits&0x7ff0000000000000)==0x7ff0000000000000: return 16','if false: return 16'),
    ('writes','0..<numbers.len:\n    if numbers[i]!=cache[p+i]', '1..<numbers.len:\n    if numbers[i]!=cache[p+i]'),
    ('flow','if outer>=depth:', 'if outer>depth:'),
    ('flow','if not math_done and depth<8:', 'if not math_done and depth<=8:'),
    ('flow','if depth>=8: return 0','if depth>8: return 0'),
    ('flow','if not compact and bits==0x80000000:', 'if false:'),
    ('flow','count>2: return 3','count>1: return 3'),
    ('flow','if value>0.0:', 'if value<0.0:'),
    ('flow','allowed=v==17','allowed=v!=17'),
    ('flow','if state[0]!=kind or state[1]!=value:', 'if state[0]!=kind and state[1]!=value:'),
    ('flow','if dialog: return 3','if dialog: return 2'),
    ('flow','if depth<=outer:', 'if depth<outer:'),
    ('flow','if not height and not maximum and not row:', 'if true:'),
    ('flow','side>=4 or claimed>15','side>=4 or claimed>=15'),
    ('actions','if top==0 or stack[top-3]!=1:', 'if false:'),
    ('actions','stack.len-top<3','stack.len-top<=3'),
    ('actions','state[0]=region', 'state[0]=0'),
    ('actions','if reads.len%4!=0 or at.len!=4:', 'if false:'),
    ('actions','if t==2 or t==6:', 'if t==2:'),
    ('actions','if count==8:', 'if count==7:'),
    ('actions','if call!=CL_NONE: slots[0]=call','if false: slots[0]=call'),
    ('served','if map[index+1]==CL_NONE:', 'if true:'),
    ('actions','if failure: code[7]=1','if failure: code[7]=0'),
    ('writes','if op==3: return 3','if op==3: return 2'),
    ('actions','code[6]=22','code[6]=21'),
    ('actions','b"#collection:pending:"','b"#collection:current:"'),
    ('work','op==2: return cl_put','op==1: return cl_put'),
    ('work','if offsets[prior]==key:', 'if false:'),
    ('work','next=4+job[4]', 'next=4'),
    ('work','if names[j]==i:', 'if names[j]!=i:'),
    ('work','work[3]!=','work[3]=='),
    ('work','as_u64(visits)<=','as_u64(visits)<'),
    ('writes','if dst.len<1: return CL_NONE','if dst.len<=1: return CL_NONE'),
    ('writes','if p==used or n>used-p-1:', 'if false:'),
    ('writes','if cache.len==0 or numbers.len==0:', 'if false:'),
    ('served','if keys.len<n or keys.len-n<text.len:', 'if false:'),
    ('writes','dst[1]=n','dst[1]=0'),
    ('writes','site[2]=5-op','site[2]=op'),
    ('writes','return as_u64(cache[found+1])','return as_u64(next)'),
    ('served','count>127','count>1'),
    ('served','or path[0]!=47','or path[0]==47'),
    ('served','if argc!=0: return 1','if argc!=0: return 3'),
    ('selection','if not last: break','if last: break'),
    ('selection','position=i+1','position=i'),
    ('origin','serial!=job[2]','serial==job[2]'),
    ('origin','if descending: dst[7]=1','if descending: dst[7]=0'),
])
# Two identical guards each have two disjunctions. Keep the affected
# operation and the precise connective in the saved fault.
for name in ('finish','header'):
    text=(src/'job.lsrk').read_text()
    start=text.index('pub fn cl_col_job_'+name+'(')
    guard=text[start:text.index('return 0',start)]
    assert guard.count(' or ')==2
    for part in ('or state[7]', 'or state[1]'):
        mutations.append(('job',guard,guard.replace(part,part.replace('or ','and '))))
# Keep the complete Plan siblings in both production builds. Only the
# repeated single-fault tests select their reachable declarations.
plan_files=[work/name for name in ('builder.lsrk','tables.lsrk')]
original_plan=[path.read_bytes() for path in plan_files]
plan_focus(work)
for i,(module,before,after) in enumerate(mutations):
    print(i,module,before,flush=True)
    piece=(src/(module+'.lsrk')).read_text()
    assert piece.count(before)==1
    selected=focus(source,subset(module,raw),module)
    if selected.count(before)!=1:
        selected=focus(source.replace(piece,piece.replace(before,after)),subset(module,raw),module)
    else:
        selected=selected.replace(before,after)
    parity(selected,'',f'mut{i}',True)
for path,data in zip(plan_files,original_plan):
    path.write_bytes(data)
wasm=replay.replace('pub fn test_cl_', '@export_abi\npub fn test_cl_')
names=re.findall('pub fn (test_cl_\\w+)\\(',wasm)
assert len(names)==total
(work/'suite.lsrk').write_text(source+'\n'+wasm)
wasm_build=run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',
    *[x for name in names for x in ('--wasm-export','laser_'+name)],label='wasm')
wa,wt=map(int,re.search(r'LEAN (\d+)/(\d+)',wasm_build).groups())
print(run('node',oracle/'wasm.js',str(total),label='wasm_run'),flush=True)
if mode==['kernels']: sys.exit(0)
print(hosted.result(),flush=True)
executor.shutdown()
from adapter.audit import audit
if audit(work)!=(oracle/'reach.tsv').read_text():
    sys.exit('per-case K call coverage changed, inspect the traces in '+str(work/'reach'))
skips=verify_bypass(work)
replaced=verify_bypass(work,replace=True)
print('adapter bypasses rejected',len(skips),'replacements rejected',len(replaced),flush=True)
assert started==compiler(), "compiler changed during this run"
integrated=json.loads((work/'integration.json').read_text())
for name,item in integrated.items():
    assert item['passed'] and not item['failed'] and {'bound','select','encode','flow','write'}<=set(item['observed']), (name,item)
counts['by_case_file']=dict(sorted(Counter(case.split('::')[0] for case in cases_seen).items()))
counts['by_operation']=dict(Counter(json.loads(line)[0] for line in raw.splitlines()))
exact=run('git','rev-parse','HEAD',cwd=tree).strip() if (tree/'.git').exists() else env['EXACT3_PIN']
info=dict(exact3=exact,laser=started[0],base=base,
          compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
          rust=run('rustc','--version').strip(),host=platform.platform(),
          native_sha256=hashlib.sha256(native.encode()).hexdigest(),
          source_sha256=hashlib.sha256(source.encode()).hexdigest(),vectors_sha256=hashlib.sha256(raw.encode()).hexdigest(),
          envelopes_sha256=hashlib.sha256((oracle/'envelopes.jsonl').read_bytes()).hexdigest(),
          rung1=dict(approved=approved,residual=sites-approved),rung2=dict(harvest=counts,generated=generated,seed=seed,vectors=len(raw.splitlines()),tests=total,wasm=total,wasm_approved=wa,wasm_residual=wt-wa,mutations=len(mutations)),
          integration=integrated,bypasses=skips,replacements=replaced,draft_insert_ns=draft_ns,commands=[cmd.replace(sys.executable, 'python3') for cmd in commands])
destination=work/'evidence.json'
destination.write_text(json.dumps(info,indent=2)+'\n')
# The lead stages each group without evidence.json. Supply the file on
# request in that staging tree, never overwrite a checked-in file.
if not (src/'evidence.json').exists():
    shutil.copyfile(destination,src/'evidence.json')
print('Evidence',destination,flush=True)
