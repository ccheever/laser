from pathlib import Path
import collections, hashlib, json, os, platform, re, shutil, subprocess, sys
here=Path(__file__).resolve().parent
src=here.parent
root=Path(os.environ.get("CONTROLS_ROOT",src.parent))
sys.path.insert(0,str(root/'oracle'))
from join import joined, library, import_records
from groups import sources,vendor_deps
from parity_report import parity_report
env=os.environ
work=Path(env['CARGO_TARGET_DIR']).resolve()/'lower_controls'
work.mkdir(exist_ok=True,parents=True)
env['TMPDIR']=str(work)
laser=env['LASER']
commands=collections.defaultdict(list)
def run(key,*args,cwd=work,rung=2,refuse=False):
    print(key,flush=True)
    if key=="wasm": commands[rung].append("laser build portable.lsrk --target=wasm32 --release --lean with one --wasm-export per batch in oracle/portable.py")
    if key.startswith("omit_"): commands[rung].append("CL_OMIT_OP="+key[5:]+" $PROBES controls_probes::")
    if key.startswith("substitute_"): commands[rung].append("CL_SUBSTITUTE_OP="+key[11:]+" $PROBES controls_probes::")
    if key=="probes": commands[rung].append("$PROBES controls_probes::")
    if key not in ("wasm","probes") and not key.startswith(("omit_","substitute_")):
        commands[rung].append(' '.join(str(a).replace(str(here),'oracle').replace(str(work),'$WORK').replace(str(work.parent),'$CARGO_TARGET_DIR').replace(laser,'laser') for a in args))
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(key+'.log')).write_text(p.stdout)
    if (p.returncode!=0)!=refuse:
        print(p.stdout[-3000:])
        sys.exit(f'{key} exited {p.returncode}')
    return p.stdout

def program():
    prefix=library(syntax=True,extra=('libm/remainder',))+'\n'+'\n'.join(joined(f) for f in sources(root/'tags'))
    prefix+='\n'+'\n'.join(joined(root/'vendor'/(k+'.lsrk')).expandtabs(2) for k in vendor_deps['styles'] if k.startswith('num/'))
    prefix+='\n'+joined(root/'values/literals.lsrk').split('@export_abi')[1]
    shutil.copy(root/'types.lsrk',work)
    return import_records(prefix+'\n'+'\n'.join(joined(f).expandtabs(2) for f in sources(src))+'\n')

def adapter_program():
    return program()+'\n'+(here/'adapter/loans.lsrk').read_text()

def lit(s):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in bytes.fromhex(s))+'"'

def replay(raw):
    body=(here/'replay.lsrk').read_text()
    for i,line in enumerate(raw.splitlines()):
        s,expected,media=line.split('\t')
        if i%10==0:
            body+=f'\npub fn test_cl_controls_picker_{i}() -> bool:\n  facets no_gc, fuel\n'
        body+=f'  if not cl_controls_replay_picker(s: {lit(s)}, expected: {lit(expected)}, media: {media}): return false\n'
        if i%10==9 or i+1==len(raw.splitlines()): body+='  return true\n'
    return body

def picker(tree):
    overlay=work/'stock'
    if overlay.exists(): shutil.rmtree(overlay)
    shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    examples=overlay/'contract/lower/examples'
    examples.mkdir(exist_ok=True)
    shutil.copy(here/'picker.rs',examples)
    run('cargo','cargo','build','--release','--offline','--locked','-p','contract-lower','--example','picker',cwd=overlay)
    run('public_reference',work.parent/'release/examples/picker','--public')
    return run('picker',work.parent/'release/examples/picker')

def sha(x): return hashlib.sha256(x).hexdigest()
def benchmark():
    import resource
    examples=work/'stock/contract/lower/examples'
    shutil.copy(here/'bench.rs',examples)
    shutil.copytree(work/'abi',examples/'abi',dirs_exist_ok=True)
    run('bench_build','cargo','rustc','--release','--offline','--locked','-p','contract-lower','--example','bench','--','-L',work,'-l','static=controls',cwd=work/'stock')
    proc=subprocess.Popen([work.parent/'release/examples/bench'],stdout=subprocess.PIPE,text=True)
    data=proc.stdout.read()
    _,status,usage=os.wait4(proc.pid,0)
    proc.returncode=os.waitstatus_to_exitcode(status)
    assert proc.returncode==0
    rss=usage.ru_maxrss/(1024 if sys.platform=='darwin' else 1)
    print('sample engine(0=Rust 1=K) ns accepted')
    print(data,'combined peak KiB',rss)
    return dict(pairs=data.splitlines(),peak_KiB=rss)

def compare(extra):
    shutil.copy(here/'compare.rs',work)
    run('link','rustc','--edition=2024','-O','compare.rs','-L','.','-l','static=controls')
    print(run('compare','./compare',here/'vectors.tsv'))
    rows=collections.Counter()
    errors=collections.Counter()
    for line in extra.splitlines():
        op,packet,answer=line.split('\t')
        rows[int(op)]+=1
        if answer.startswith('ff') and len(answer)>10:
            key=bytes.fromhex(answer)[5:].split(b'\0')[0]
            if key.startswith(b'lower-'):errors[key.decode()]+=1
    assert set(rows)==set(range(1,39))
    return dict(packets_by_operation=dict(sorted(rows.items())),refusals=dict(sorted(errors.items())))

def faults(code,raw,extra):
    from faults import mutations,families,loan_mutations
    from harvest import packets
    # Mutate each disjoint selector and the wildcard test. Keep one
    # witness per selector in this extra negative build.
    witnesses={}
    for line in extra.splitlines():
        op,packet,answer=line.split('\t')
        if answer: witnesses.setdefault(int(op),line)
    assert set(witnesses)==set(range(1,39))
    start=code.index('pub fn cl_controls_run(')
    changed=code[:start].replace('token[i]!=42','token[i]!=43')+re.sub(r'op==(\d+)',lambda m:'op=='+str(int(m[1])+100),code[start:])
    Path('fault.lsrk').write_text(changed+replay(raw)+packets('\n'.join(witnesses.values())))
    log=run('fault',laser,'test','fault.lsrk',refuse=True)
    assert 'FAIL test_cl_controls_picker_' in log
    failed={int(k) for k in re.findall(r'FAIL test_cl_controls_op_(\d+)_',log)}
    assert failed==set(witnesses),failed
    assert set(families)=={f.stem for f in sources(src) if f.parent==src}
    by_file,survivors,refreshed=mutations(families)
    documented={tuple(line.split('\t')[:4]) for line in (src/'mutation-survivors.tsv').read_text().splitlines()[1:]}
    assert set(survivors)==documented,survivors
    return dict(adapter_loans=loan_mutations(),swept_now=refreshed,reused=[k for k in families if k not in refreshed],wildcard=1,selectors=len(failed),kmutate_seed=41,
        seeded=sum(v[0] for v in by_file.values()),refused=sum(v[1] for v in by_file.values()),
        equivalent=len(survivors),history_sha256=sha((work/"mutations.json").read_bytes()),seeded_and_refused_by_file=by_file)

def snapshots():
    directories=sorted(p for p in (root.parents[1]/'base/snapshot').iterdir() if p.is_dir() and p.name.isdigit())
    selected={}
    base={Path(name+'.lsrk'):root/'vendor/base'/(name+'.lsrk')
          for name in ('fields','text','checksum','radix','cursor','number','libm/remainder')}
    for path in sources(src):
        if path.parent==src: continue
        rel=path.relative_to(src)
        if rel.parts[:2]==('vendor','base'):
            base[rel.relative_to('vendor/base')]=path
        else:
            assert path.read_bytes()==(root/rel).read_bytes(),path
    for rel,file in sorted(base.items()):
        data=file.read_bytes()
        matches=[d.name for d in directories if (d/rel).is_file() and (d/rel).read_bytes()==data]
        print(rel,'base snapshots',matches,flush=True)
        assert matches and matches[-1]==directories[-1].name,file
        selected[str(rel)]=matches[-1]
    return selected

def main():
    sys.path.insert(0,str(here/'adapter'))
    from integrate import integrate,counts
    from harvest import harvest,packets
    from portable import wasm
    from generated import generated
    from math_check import math_check
    from audit_faults import audit_faults
    base=snapshots()
    code=adapter_program()
    os.chdir(work)
    Path('controls.lsrk').write_text(code)
    verify=run('verify',laser,'verify','controls.lsrk','--lean',rung=1)
    ok,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
    run('native',laser,'build','controls.lsrk','--release','--lean','--static-lib','libcontrols.a','--emit-abi','abi',rung=1)
    vector=here/'picker.tsv'
    if 'k-only' not in sys.argv:
        tree=Path(env['RUST_TREE']).resolve()
        raw=picker(tree)
        assert vector.read_text()==raw
        samples=benchmark()
        if 'bench' in sys.argv: return
        observed,stock=harvest(tree)
        (work/'test.tsv').write_text(observed)
        assert observed==(here/'vectors.tsv').read_text(),'private harvest drift'
    raw=vector.read_text()
    extra=(here/'vectors.tsv').read_text()
    if 'k-only' not in sys.argv: stats=compare(extra)
    suite=code+replay(raw)+packets(extra)+(here/'limits.lsrk').read_text()+(here/'heading_limits.lsrk').read_text()+(here/'loan_tests.lsrk').read_text()
    Path('suite.lsrk').write_text(suite)
    output=run('parity',laser,'test','--json','suite.lsrk','--native-timeout-ms','3600000')
    names=re.findall(r'^pub fn (test_cl_controls_\w+)\(',suite,re.M)
    result=parity_report(output,'suite.lsrk',names)
    print(result,flush=True)
    batches=wasm(suite,names)
    if 'k-only' in sys.argv: return
    audit=audit_faults(code,extra)
    math=math_check()
    generated_counts=generated(tree)
    adapted=integrate(tree,work,run)
    seeded=faults(code,raw,extra)
    version=subprocess.check_output([laser,'--version'],text=True).strip()
    assert env['K_PIN'] in version
    evidence=dict(base=base,host=platform.platform(),pins=dict(exact3=env['EXACT3_PIN'],laser=version),
        rust=subprocess.check_output(['rustc','--version'],text=True).strip(),
        command='bash check.sh',source_sha256=sha(code.encode()),types_sha256=sha(Path('types.lsrk').read_bytes()),
        vectors_sha256=sha((raw+extra).encode()),bench=samples,
        rung1=dict(commands=commands[1],approved=ok,residual=total-ok),
        rung2=dict(commands=commands[2],vectors=len(raw.splitlines())+len(extra.splitlines()),picker=len(raw.splitlines()),
                   tests=len(names),wasm=len(names),wasm_batches=batches,generated=generated_counts,
                   audit_mutations=audit,motion_math=math,parity=result.strip().splitlines()[-1],mutations=seeded,
                   instrumented_reference=counts(stock),**stats),
        rung3=dict(commands=commands[3],suites=adapted))
    (work/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
if __name__=='__main__':
    sys.modules['check']=sys.modules[__name__]
    main()
