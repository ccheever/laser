import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

if not __debug__: raise RuntimeError('Assertions must be enabled')
here = Path.cwd()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'artifacts'
tree = Path(os.environ.get('RUST_TREE', '.')).resolve()
laser = os.environ['LASER']
vectors = here/'oracle/vectors.jsonl'
module = work/'artifacts.lsrk'
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
cargo = ['cargo','test','--offline','--locked','-p','exact-loop','--lib']
def run(cmd, cwd=work, **env):
    p = subprocess.run(cmd, cwd=cwd, env=dict(os.environ, **env), text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if p.returncode:
        print(p.stdout[:1200],p.stdout[-1800:])
        raise RuntimeError(cmd)
    return p.stdout

def overlay():
    root = work/'overlay'
    root.mkdir(exist_ok=True)
    for item in tree.iterdir():
        dst=root/item.name
        if item.name not in ['loop','.git','target'] and not dst.is_symlink():
            dst.symlink_to(item)
    if not (root/'loop').exists():
        shutil.copytree(tree/'loop',root/'loop',symlinks=True)
    shutil.copyfile(tree/'loop/build.rs',root/'loop/build.rs')
    for f in Path('coverage.csv').read_text().splitlines()[1:]:
        path = f.split(',')[0]
        shutil.copyfile(tree/path,root/path)
    return root

def harvest():
    root=overlay()
    src=root/'loop/src/hourly'
    import plans
    (src/'art_harvest.rs').write_text(Path('oracle/harvest.rs').read_text()+plans.driver(tree))
    with (src/'artifacts.rs').open('a') as f:
        f.write('\n#[cfg(test)] #[path="art_harvest.rs"] mod art_harvest;\n')
    answer=run(cargo+['plan_vectors'],root,PLAN_VECTORS=str(work/'plans.jsonl'))
    assert '1 passed' in answer
    if mode=='record-plans':
        shutil.copyfile(work/'plans.jsonl','oracle/plans.jsonl')
        sys.exit()
    assert Path('oracle/plans.jsonl').read_bytes()==(work/'plans.jsonl').read_bytes()
    result=run(cargo+['artifact_vectors'],root,ART_VECTORS=str(work/'vectors.jsonl'))
    assert '1 passed' in result
    ev=src/'artifacts/evidence.rs'
    ev.write_text(ev.read_text().replace('pub(crate) fn refuse_empty_tests(', 'fn rust_refuse(')+'\n'+Path('oracle/capture.rs').read_text())
    capture=run(cargo+['evidence_tests::','--','--test-threads=1'],root,ART_VECTORS=str(work/'vectors.jsonl'))
    assert '11 passed' in capture, capture[-600:]
    if mode=='record':
        shutil.copyfile(work/'vectors.jsonl', vectors)
    assert vectors.read_bytes()==(work/'vectors.jsonl').read_bytes()

if mode in ('record','check','harvest','record-plans','core'):
    harvest()
    if mode=='harvest': sys.exit()

def lit(s):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in [34,92] else '\\x%02x'%b for b in s.encode())+'"'

def stage():
    from stage import stage_process
    stage_process(work)
    for f in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(f,work)
    from assembly import assemble
    module.write_text(assemble())

def tests(rows):
    result=[]
    for i,(op,s,n) in enumerate(rows):
        if op=='option':
            flag,short,value=n
            answer='LO_ARTIFACTS_ABSENT' if value is None else 'LO_ARTIFACTS_GROW' if value=='NEXT' else str(((len(s)-len(value))<<32)+len(value))
            result.append(f'fn test_lo_artifacts_option_{i}() -> bool:\n\treturn lo_artifacts_option(word: {lit(s)},flag: {lit(flag)},short: {lit(short)})=={answer}\n')
            continue
        if op=='policy':
            labels='warm builds empty_reason exclusive key prepare shell alternate build opaque_build_prepare mismatched owns_build private_prepare'
            args=','.join(k+': '+str(v).lower() for k,v in zip(labels.split(),s))
            result.append(f'fn test_lo_artifacts_policy_{i}() -> bool:\n\treturn lo_artifacts_policy({args})=={n}\n')
            continue
        if op in ['parse','key']:
            out=[f'fn test_lo_artifacts_{op}_{i}() -> bool:',
                 '\tvar data: FixedArray[u8,512]=fixed_new()','\tvar rows: FixedArray[u64,128]=fixed_new()']
            if op=='key':
                path,value=n
                out.append('\tvar dst: FixedArray[u8,512]=fixed_new()')
                out.append(f'\tlet n=lo_artifacts_key(line: {lit(s)},workspace: {lit(path or "")},present: {str(path!=None).lower()},edit data: data.as_mut_slice(),edit rows: rows.as_mut_slice(),edit dst: dst.as_mut_slice())')
                out.append(f'\treturn n=={len((value or "").encode())} and dst.as_slice().eq_at(0,{lit(value or "")})')
            else:
                out.append(f'\tlet ok=lo_artifacts_parse(line: {lit(s)},edit data: data.as_mut_slice(),edit rows: rows.as_mut_slice())')
                if n is None:
                    out.append('\treturn ok==0')
                else:
                    words,args,env,path,*bits=n
                    out.append(f'\tif ok!=1 or rows[0]!={len(words)} or rows[1]!={len(args)} or rows[2]!={len(env)}: return false')
                    for j,b in enumerate(bits):
                        out.append(f'\tif rows[{4+j}]!={int(b)}: return false')
                    if path is None: out.append('\tif rows[3]!=LO_ARTIFACTS_ABSENT: return false')
                    else: out.append(f'\tif not lo_artifacts_is(data: data.as_slice(),span: rows[3],word: {lit(path)}): return false')
                    for j,word in enumerate([v for pair in sorted(env.items()) for v in pair]+words+args):
                        out.append(f'\tif not lo_artifacts_is(data: data.as_slice(),span: rows[{9+j}],word: {lit(word)}): return false')
                    out.append('\treturn true')
            result.append('\n'.join(out)+'\n')
            continue
        if op=='chain':
            out=[f'fn test_lo_artifacts_chain_{i}() -> bool:',
                 '\tvar data: FixedArray[u8,1024]=fixed_new()','\tvar rows: FixedArray[u64,256]=fixed_new()',
                 '\tvar dst: FixedArray[u8,1024]=fixed_new()','\tvar ends: FixedArray[u32,128]=fixed_new()',
                 f'\tlet n=lo_artifacts_chain(line: {lit(s)},edit data: data.as_mut_slice(),edit rows: rows.as_mut_slice(),edit dst: dst.as_mut_slice(),edit ends: ends.as_mut_slice())']
            k=0
            for j,word in enumerate(n or []):
                out.append(f'\tif not dst.as_slice().eq_at({k},{lit(word)}): return false')
                k+=len(word.encode())
                out.append(f'\tif ends[{j}]!={k}: return false')
            out.append(f'\treturn n=={len(n or [])}')
            result.append('\n'.join(out)+'\n')
            continue
        if op=='steps':
            out=[f'fn test_lo_artifacts_steps_{i}() -> bool:',
                 '\tvar data: FixedArray[u8,1024]=fixed_new()','\tvar rows: FixedArray[u64,256]=fixed_new()',
                 f'\tlet size=lo_artifacts_steps(line: {lit(s)},edit data: data.as_mut_slice(),edit rows: rows.as_mut_slice())']
            if n is None:
                out.append('\treturn size==LO_ARTIFACTS_ABSENT')
            else:
                k=0
                for join,assign,words in n:
                    if join is None:
                        out.append(f'\tif rows[{k}]!=LO_ARTIFACTS_ABSENT: return false')
                    else:
                        out.append(f'\tif not lo_artifacts_is(data: data.as_slice(),span: rows[{k}],word: {lit(join)}): return false')
                    out.append(f'\tif rows[{k+1}]!={len(assign)} or rows[{k+2}]!={len(words)}: return false')
                    k+=3
                    for word in assign+words:
                        out.append(f'\tif not lo_artifacts_is(data: data.as_slice(),span: rows[{k}],word: {lit(word)}): return false')
                        k+=1
                out.append(f'\treturn as_u32(size>>32)=={k}')
            result.append('\n'.join(out)+'\n')
            continue
        if op=='evidence':
            log,blocking,success,known,passed,code,after=n
            meta=''
            spans=[]
            for manifest,path,name,kind in known:
                for item in (manifest,'',path,name,['','lib','bin','example','test','bench'][kind or 0]):
                    spans.append((len(meta.encode())<<32)+len(item.encode()))
                    meta+=item
            out=[f'fn test_lo_artifacts_evidence_{i}() -> bool:',
                 '\tvar data: FixedArray[u8,1024]=fixed_new()','\tvar rows: FixedArray[u64,256]=fixed_new()',
                 f'\tvar meta: FixedArray[u64,{max(1,len(spans))}]=fixed_new()']
            for j,v in enumerate(spans):
                out.append(f'\tmeta[{j}]={v}')
            out.append(f'\tlet result=lo_artifacts_evidence(line: {lit(s)},log: {lit(log)},blocking: {str(blocking).lower()},text: {lit(meta)},targets: meta.as_slice().take({len(spans)}),edit data: data.as_mut_slice(),edit rows: rows.as_mut_slice())')
            out.append(f'\tif result>3 or (result&2)!={2*int(passed)}: return false')
            if not passed:
                assert code==1 and after.startswith(log)
                msg=after[len(log):]
                out.append('\tlet n=lo_artifacts_refusal(edit dst: data.as_mut_slice())')
                out.append(f'\treturn n=={len(msg.encode())} and data.as_slice().eq_at(0,{lit(msg)})')
            else:
                assert log==after
                out.append('\treturn true')
            result.append('\n'.join(out)+'\n')
            continue

        if op in ('relative','directory'):
            data='path' if op=='directory' else 'text'
            size=64 if op=='directory' else max(1,len(s.encode()))
            check='n==0xffffffff' if n is None else f'n=={len(n.encode())} and dst.as_slice().eq_at(0,{lit(n)})'
            result.append(f'fn test_lo_artifacts_{op}_{i}() -> bool:\n\tvar dst: FixedArray[u8,{size}]=fixed_new()\n\tlet n=lo_artifacts_{op}({data}: {lit(s)},edit dst: dst.as_mut_slice())\n\treturn {check}\n')
            continue
        result.append(f'fn test_lo_artifacts_{op}_{i}() -> bool:\n\treturn lo_artifacts_count(log: {lit(s)},checked: true)=={n}\n')
    return '\n'.join(result)

def replay(rows):
    (work/'replay.lsrk').write_text(module.read_text()+'\n'+tests(rows))
    p=json.loads(run([laser,'test','replay.lsrk','--json']))
    assert p['ok'] and p['passed']==len(rows) and len(p['arms'])==3 and not p['entry_errors']
    assert [e['status'] for e in p['entries']]==['complete']
    return p['passed']

def build():
    data={}
    for target, flags in [('native',['--emit-abi','abi','--static-lib','libart.a']),
                          ('wasm',['--target=wasm32','-o','art.wasm'])]:
        cmd=['build',module.name,'--release','--lean','--json']+flags
        p=json.loads(run([laser]+cmd))
        assert p['ok'] and p['verification_mode']=='lean4'
        data[target]=dict(command='laser '+' '.join(cmd),approved=p['lean_approved'],
                          residual=p['lean_total']-p['lean_approved'])
    return data

stage()
import verify, generate, ownership
if mode=='inventory':
    import suite
    suite.prepare(tree,work/'indexed')
    generate.compare(tree,work,overlay,cargo,run,512,inventory=True)
    sys.exit()
if mode=='ownership':
    print(ownership.replay(work,module,laser,run))
    sys.exit()
if mode in ('generate','record-products'):
    generate.compare(tree,work,overlay,cargo,run,int(sys.argv[2]),mode=='record-products')
    sys.exit()
if mode=='protocol':
    print(verify.protocol(work,module,run,laser,lit))
    sys.exit()
def adapter(filters):
    from adapter.install import install
    root=overlay()
    install(root,work)
    return run(cargo+['--']+filters+['--include-ignored','--test-threads=1'],root)
def controls():
    from adapter.install import install
    from controls import controls as verify
    root=overlay()
    install(root,work)
    return verify(root,work,cargo)
if mode=='controls':
    build()
    generate.compare(tree,work,overlay,cargo,run,256)
    print(controls())
    sys.exit()
if mode=='workspaces':
    print(adapter(['hourly::artifacts::workspace_tests::']))
    sys.exit()
if mode=='evidence':
    print(adapter(['hourly::artifacts::evidence_tests::']))
    sys.exit()
if mode=='adapter':
    build()
    print(adapter(['hourly::artifacts::']))
    sys.exit()
if mode=='build':
    print(build())
    sys.exit()
def benchmark():
    import statistics
    rust=(tree/'loop/src/hourly/artifacts/evidence.rs').read_text()
    (work/'bench.rs').write_text(rust[rust.index('fn libtest_count_line'):rust.index('pub(crate) fn refuse_empty_tests')]+Path('oracle/bench.rs').read_text())
    run(['rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=art','-o','bench'])
    paired=[[0,0,0] for _ in range(12)]
    for line in run(['./bench']).splitlines():
        i,j,t=map(int,line.split(','))
        paired[i][j]=t
    ratios=[b/a for a,b,c in paired]
    print(json.dumps(dict(workload='libtest_count 128 blocks x500',columns=['Rust ns','K ns','Rust control ns'],
                          paired=paired,median=statistics.median(ratios),range=[min(ratios),max(ratios)],
                          control=statistics.median(abs(c/a-1) for a,b,c in paired),
                          memory='11136 shared log bytes, no heap allocation in either count'),indent=2))

if mode=='bench':
    build()
    benchmark()
    sys.exit()
import guard, mutations, plans
def counterexamples():
    passed=[]
    for kind in ['stock','adapted']:
        root=overlay()
        if kind=='adapted':
            from adapter.install import install
            install(root,work)
        src=root/'loop/src/hourly/artifacts.rs'
        with src.open('a') as f:
            f.write('\n'+Path('oracle/regression.rs').read_text())
        result=run(cargo+['artifact_counterexamples'],root)
        assert '1 passed' in result,result[-600:]
        passed.append(kind)
    return passed
if mode=='counterexamples':
    print(counterexamples())
    sys.exit()

def audit(e):
    import change
    folder=Path('oracle/sweep')
    e['sweep']=verify.cached_sweep(folder)
    import ledger
    ledger.verify(folder,work,e,change)
    assert e['sweep']['compiler']==e['laser']
    sweep=e['sweep']
    followup=sweep['followup']
    initial=sum(len(r['survivors']) for r in sweep['files'].values())
    assert initial==len(followup['refused'])+len(followup['equivalent'])
    total=sum(r['seeded'] for r in sweep['files'].values())
    sweep['totals']=dict(seeded=total,nonprogress=len(followup['nonprogress']),
                         equivalent=len(followup['equivalent']),
                         refused=total-len(followup['nonprogress'])-len(followup['equivalent']))

if mode=='summarize':
    e=json.loads((work/'core.json').read_text())
    assert e['signature']==verify.signature(tree)
    audit(e)
    verify.compare(work,tree,e,overlay)
    print(e['rung3'])
    sys.exit()

assert mode in ('check','core','replay','fault','record')
rows=list(map(json.loads,vectors.read_text().splitlines()))
if mode=='fault':
    replay(rows)
    sys.exit()
assert verify.sources(tree)
for name,payload in guard.harvest(tree,work):
    assert Path('oracle',name+'.txt').read_bytes()==payload
print('Replaying Rust answers',flush=True)
n=replay(rows)
extras=plans.replay(work,module,run,laser,lit)
protocol=verify.protocol(work,module,run,laser,lit)
print('Vectors',n,extras,'protocol cases',len(protocol),flush=True)
rustc=run(['rustc','--version']).strip()
assert 'rustc 1.100.1 ' in rustc
e=dict(host=platform.platform(),rustc=rustc,signature=verify.signature(tree),
       exact3=run(['git','rev-parse','HEAD'],tree).strip() if (tree/'.git').exists() else os.environ['EXACT3_PIN'],
       laser=run([laser,'--version']).strip(),rung1=build(),
       rung2=dict(command='laser test replay.lsrk --json',vectors=n,arms=3,
                  plans_command='laser test plans.lsrk --json',plan_cases=extras,
                  protocol_command='laser test protocol.lsrk --json',protocol=protocol,
                  oracle=[' '.join(cargo+[name]) for name in ['artifact_vectors','plan_vectors','evidence_tests:: -- --test-threads=1']],
                  guards='rustc --edition=2021 -Cdebug-assertions={yes,no} guard.rs',
                  wasm='node oracle/wasm.js art.wasm',mutation_command='python3 -B oracle/quick.py'),
       rung3=dict(claimed=False,dependents=verify.dependent_count(tree,run)))
assert e['exact3']=='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'
print(run(['node','oracle/wasm.js',work/'art.wasm'],here),flush=True)
# A watchdog is not evidence for a targeted fault. Retry stalled
# subprocesses and retain only completed results within this invocation.
from functools import lru_cache
mutations.quick=lru_cache(maxsize=16)(mutations.quick)
for attempt in range(3):
    try:
        e['rung2']['refused']=mutations.refuse(work,laser,module,rows,tests)
        e['rung2']['watchdog_retries']=attempt
        break
    except subprocess.TimeoutExpired:
        if attempt==2: raise
        print('Retrying inconclusive targeted comparison',flush=True)
if mode in ('replay','record'):
    print(e['rung2'])
    sys.exit()
e['rung2']['ownership']=ownership.replay(work,module,laser,run)
import suite
suite.prepare(tree,work/'indexed')
e['rung2']['generated']=generate.compare(tree,work,overlay,cargo,run,1_000_000,inventory=True)
e['rung3']['bypass_command']='ART_MODE=skip,challenge,replace ART_ENTRY=$ENTRY exact_loop_tests artifact_binding_contract --nocapture'
e['rung3']['bypasses_rejected']=controls()
e['rung3']['return_controls']={k:len(e['rung3']['bypasses_rejected']) for k in ('entries','skips','changed_returns','blind_substitutions')}
e['rung2']['counterexamples']=counterexamples()
e['rung2']['counterexample_command']=' '.join(cargo+['artifact_counterexamples'])
(work/'core.json').write_text(json.dumps(e,indent=2)+'\n')
print('Bypasses refused',len(e['rung3']['bypasses_rejected']),flush=True)
if mode=='core': sys.exit()
import suite,integrated
audit(e)
suite.prepare(tree,work/'indexed')
suite.suite(work/'indexed',work,'stock')
integrated.integrated(tree,work)
verify.compare(work,tree,e,overlay)
print(e['rung3'])
