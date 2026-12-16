from pathlib import Path
import re,os,sys,hashlib,platform,subprocess,json,shlex,shutil
root=Path.cwd()
from join import join
from native import native
from private import private
d=Path(os.environ["TMPDIR"])
laser=os.environ["LASER"]
mode = sys.argv[1:] or ["full"]
if mode not in (["full"], ["k"], ["bench"]):
    raise SystemExit("usage: check.sh [full|k|bench]")
only_k = mode == ["k"]
if not only_k and not os.environ.get("RUST_TREE"):
    raise SystemExit("Set RUST_TREE to the pinned reference root or run check.sh k")
def capture(*args):
    return subprocess.check_output(args,text=True).strip()
compiler_root=os.environ.get('LASER_SOURCE', Path(shutil.which(laser) or laser).resolve().parent)
version=os.environ.get('K_PIN') or os.environ.get('LASER_PIN') or capture("git","-C",compiler_root,"rev-parse","HEAD")
report=dict(compiler=version,rust=os.environ.get('EXACT3_PIN'),host=platform.platform(),
            rustc=capture('rustc','--version') if not only_k else None,
            mode=mode[0], rungs={k:dict(commands=[]) for k in [1,2,3]})
def portable(s):
    for path, label in [(str(root),"CRATE"), (str(d),"TMPDIR"), (laser,"LASER"),
                        (os.environ.get('RUST_TREE'),"RUST_TREE"),
                        (os.environ.get('CARGO_TARGET_DIR'),"CARGO_TARGET_DIR")]:
        if path: s=s.replace(path, "$"+label)
    return s
def save():
    (d/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
def run(rung,*args,cwd=d,log=None,refuse=False):
    args=list(map(str,args))
    print(shlex.join(args),flush=True)
    result=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    s=result.stdout.decode(errors='replace')
    error=result.stderr.decode(errors='replace')
    entry=dict(cmd=portable(shlex.join(args)),cwd=portable(str(cwd)),status=result.returncode)
    report['rungs'][rung]['commands'].append(entry)
    if log:
        (d/log).write_text(s+error)
    if (result.returncode!=0)!=refuse:
        entry['failure']=(s+error)[-2000:]
        print((s+error)[:1500],entry['failure'])
        save()
        raise SystemExit(1)
    if refuse:entry['refused']=(s+error).strip().splitlines()[-1]
    return s
from snapshot import verify
report['base_snapshot']=verify(root/'vendor/base',root/'../../base/snapshot')
src=join()
(d/'ca.lsrk').write_text(src)
report['source']=hashlib.sha256(src.encode()).hexdigest()
one,two,three=report['rungs'].values()
committed=(root/'oracle/vectors').read_text()
cycles=(root/'oracle/cycles.vec').read_text()
assert len(cycles.splitlines())==4
witnesses=(root/'oracle/witnesses.vec').read_text()
assert len(witnesses.splitlines())==8
if only_k:
    vectors=committed
else:
    run(2,'rustc','--edition=2021','--test',root/'oracle/growth.rs','-o','growth')
    assert '1 passed' in run(2,d/'growth')
    run(2,'rustc','--edition=2021',root/'oracle/unicode.rs','-o','unicode')
    with (d/'characters').open('wb') as out:
        subprocess.run([d/'unicode'],check=True,stdout=out)
    run(2,'python3','-B',root/'oracle/characters.py',d/'characters',cwd=root)
    two['unicode_scalars']=1112064
    run(2,'python3',root/'oracle/setup.py','stock')
    cargo=['--offline','--locked']
    stock=run(2,'cargo','test',*cargo,'-p','contract-analyze',cwd=d/'stock',log='stock.log')
    two['stock']=sum(map(int,re.findall(r'test result: ok. (\d+) passed',stock)))
    vectors=run(2,'cargo','run',*cargo,'-p','ca-oracle',cwd=d/'stock',log='oracle.log')
    assert cycles==run(2,'cargo','run',*cargo,'-p','ca-oracle','--','--cycles',cwd=d/'stock')
    assert witnesses==run(2,'cargo','run',*cargo,'-p','ca-oracle','--','--witnesses',cwd=d/'stock')
    suggestions=run(2,'cargo','run',*cargo,'-p','ca-oracle','--','--write-suggestions',cwd=d/'stock',log='stock-suggestions.log')
    scoped=run(2,'cargo','run',*cargo,'-p','ca-oracle','--','--scope',cwd=d/'stock')
    assert scoped==(root/'oracle/scope.vec').read_text()
    projections=run(2,'cargo','run',*cargo,'-p','ca-oracle','--','--projection',cwd=d/'stock')
    assert projections==(root/'oracle/projection.vec').read_text()
    entry_docs=run(2,'cargo','run',*cargo,'-p','ca-oracle','--','--entry-docs',cwd=d/'stock',log='stock-entry.log')
    assert len(entry_docs.splitlines())==len(vectors.splitlines())
    assert all(a==b or a.startswith('11:') and b.startswith('11:')
               for a,b in zip(vectors.splitlines(),entry_docs.splitlines()))
    generated=run(2,'cargo','run',*cargo,'-p','ca-oracle','--','--write-chords',cwd=d/'stock',log='stock-chords.log')
    stock_spans=run(2,'cargo','run',*cargo,'-p','ca-oracle','--','--spans',cwd=d/'stock',log='stock-spans.log')
    stock_scale=run(2,'cargo','run',*cargo,'-p','ca-oracle','--','--scale',cwd=d/'stock',log='stock-scale.log')
    stock_urls=run(2,'cargo','run',*cargo,'-p','ca-oracle','--','--write-urls',cwd=d/'stock',log='stock-urls.log')
    if vectors!=committed:
        (d/'rust-vectors').write_text(vectors)
        raise SystemExit('Rust output changed. Compare rust-vectors in the work directory with oracle/vectors')
(d/'vectors').write_text(vectors+cycles+witnesses)
two['cycle_vectors_sha256']=hashlib.sha256(cycles.encode()).hexdigest()
two['vectors_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
cases=[line.split(':') for line in (vectors+cycles+witnesses).splitlines()]
# Enforce diagnostic coverage even when the checkout has no Rust tree.
ids=set(re.findall(r'b"(analyze-[a-z0-9-]+)"',src))
observed={s.decode() for _,_,y in cases for s in re.findall(rb'(analyze-[a-z0-9-]+)\0',bytes.fromhex(y))}
assert ids and ids<=observed, sorted(ids-observed)
two['diagnostic_ids']=sorted(ids)
for t in ['native64','wasm32']:
    msg=run(1,laser,'verify','ca.lsrk','--lean','--target='+t,log='verify-'+t)
    n,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',msg).groups())
    one[t]=dict(approved=n,residual=total-n)
    if n<3313 or total-n>1238:
        save()
        raise SystemExit(f'{t} Lean regression: {n} approved and {total-n} residual')
build=[laser,'build','ca.lsrk','--release','--lean']
run(1,*build,'--target=native64','--emit-abi','abi','--static-lib','libca.a',log='build.log')
if sys.argv[1:]==["bench"]:
    subprocess.run(["python3","oracle/bench.py"],check=True)
    sys.exit()
wasm=['--target=wasm32','--wasm-export','laser_ca_run','-o','ca.wasm']
run(1,*build,*wasm,log='wasm.log')
run(2,'node',root/'oracle/wasm.js')
run(2,'node',root/'oracle/bounds.js')
two['loan_probes']=sum(op!='10' for op,x,y in cases)*3
two['wasm']=len(cases)
from sweep_inputs import confirm
two["projection_sweep"]=confirm("projection",version)
two["actions_sweep"]=confirm("actions",version)
two["scope_sweep"]=confirm("scope",version)
import scopes
scopes.wasm(run,root,d,laser)
scopes.check(run,root,d,laser)
two['scope']=dict(native=json.loads((d/'scope-tests.log').read_text())['passed'],
                  wasm=len((root/'oracle/scope.vec').read_text().splitlines()))
import projection_native
projection_native.wasm(run,root,d,laser)
projection_native.check(run,root,d,laser)
n_projection,n_keys=map(int,run(2,'node',root/'oracle/projection.js',root/'oracle/projection.vec').split())
two['projection']=dict(native=json.loads((d/'projection-tests.log').read_text())['passed'],wasm=n_projection,span_keys=n_keys)
def literal(v):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(v))+'"'
from provider import consumer
two['shared_analysis']=consumer(root, d, laser, cases, literal, run)
extra_tests=private()+(root/'oracle/action_edges.lsrk').read_text()
with (d/'tests.lsrk').open('w') as f:
    f.write(src)
    f.write(extra_tests)
    two['operations']={op: sum(o==op for o,_,_ in cases) for op in sorted(set(o for o,_,_ in cases), key=int)}
    for i,(op,x,y) in enumerate(cases):
        f.write(f"""
pub fn test_ca_{i}() -> bool:
	facets no_gc, fuel
	var w: FixedArray[u32, {max(1,len(x))+(16384 if op=='22' else 0)}]=fixed_new()
	var d: FixedArray[u8, {max(4096 if op in ('7','8','15','16') else 1,len(y)//2)}]=fixed_new()
	let n=ca_run(op: {op}, x: {literal(x)}, edit w: w.as_mut_slice(), edit d: d.as_mut_slice())
	let expected={literal(y)}
	if n!=expected.len: return false
	for j in 0..<expected.len:
		if d[j]!=expected[j]: return false
	return true
""")
tt=d/'tests.lsrk'
tt.write_text(tt.read_text().expandtabs(2))
two['private_tests']=extra_tests.count('pub fn test_')

two['vendor_tests']=src.count('pub fn test_')
private_count=two['private_tests']+two['vendor_tests']
native(run,laser,d,'tests.lsrk','test.log',len(cases)+private_count)
two['three_arm']=len(cases)
mutations=[('routes!=0','routes==0'),('if i==task: return true','if i==task: return false'),('return w[root]!=0','return false'),('b"performanceNow"','b"clock"')]
mutations.extend([("b\"analyze-send-twice\"","b\"dropped\""),("b\"analyze-send-assigned\"","b\"no-warning\"")])
mutations.append(('if n>=bound:', 'if false:'))
mutations.extend([("b\"analyze-property-read\"","b\"missed-property\""), ("b\"analyze-unknown-capability\"","b\"missed-capability\""), ("b\"analyze-resource-clock\"","b\"missed-clock\""), ("b\"analyze-surface-arguments\"","b\"missed-surface\"")])
mutations.extend([("if n>=1: return 1","if n>=1: return 0"),("b\"analyze-shortcut-meta-only\"","b\"mutant\""),("b\"analyze-shortcut-world-key\"","b\"bad-key\""),("if op==14: return ca_byte(edit d:, p: 0, v: 1)","if op==14: return ca_byte(edit d:, p: 0, v: 0)")])
mutations.extend([('w[15]+=1','w[15]+=2'),('if matches==1:', 'if matches==7:'), ('outside allowlist via','outside via'), ('return ca_names(x:, w:, set: 11','return ca_names(x:, w:, set: 10'),('w[12]=w[12]|2','w[12]=w[12]|4')])
mutations.extend([('observed writes exceed','observed writes miss'),('if w[22]!=0:', 'if false:'),('if v==2:', 'if v==20:'),('may be reset after the latch','might reset'),('if t==CA_NEG: return ca_negate','if false: return ca_negate')])
mutations.extend([("the key's name, `key` (string)","empty payload"),('b"] "', 'b"> "'),('if not ca_extend(x:, edit w:, h: w[slot], cond: ca_child(x:, i: parent)):', 'if false:')])
from seeds import mutate
rereads=Path('rereads.lsrk').read_text().expandtabs(2)
mutations.extend((rereads,mutate(rereads,i)) for i in range(4))
from reviewer import faults
mutations.extend(faults)
from mutations import variants
(d/'mutant.lsrk').write_text(variants(src, mutations))
run(2,laser,'build','mutant.lsrk','--release','--lean',*wasm[:-1],'mutant.wasm',log='mutant.log')
run(2,'node',root/'oracle/wasm.js',0)
for index in range(1,len(mutations)+1):
    run(2,'node',root/'oracle/wasm.js',index,refuse=True)
    assert 'MISMATCH' in two['commands'][-1]['refused']
# The list/set fault can change scratch use without changing public bytes.
assert src.count('w[a]<33')==1
(d/'m09.lsrk').write_text(src.replace('w[a]<33','w[a]<34')+extra_tests)
native(run,laser,d,'m09.lsrk','m09.log',private_count,'test_list_not_literal_set')
two['commands'][-1]['refused']='FAIL test_list_not_literal_set'
two['mutations']=len(mutations)+1
save()
print(len(cases),'three-arm comparisons')
if only_k: sys.exit()
msg=run(3,'python3',root/'oracle/adapter/run.py',log='integration.log')
summary=re.findall(r'test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored',msg)
assert int(summary[0][0])==two["stock"]>0 and len(summary)>2
three.update(crate=int(summary[0][0]),dependent='contract-lower',command='cargo test --locked --offline --no-fail-fast -p contract-analyze -p contract-lower',dependent_passed=sum(int(t[0]) for t in summary[1:]),ignored=sum(int(t[2]) for t in summary))
integrated=run(3,'cargo','run',*cargo,'-p','ca-oracle',cwd=d/'integration',log='integrated-vectors.log')
assert integrated==vectors
assert cycles==run(3,'cargo','run',*cargo,'-p','ca-oracle','--','--cycles',cwd=d/'integration')
assert witnesses==run(3,'cargo','run',*cargo,'-p','ca-oracle','--','--witnesses',cwd=d/'integration')
three['cycle_cases']=len(cycles.splitlines())
three['witness_cases']=len(witnesses.splitlines())
three['adapter_comparisons']=len(cases)
assert entry_docs==run(3,'cargo','run',*cargo,'-p','ca-oracle','--','--entry-docs',cwd=d/'integration',log='integrated-entry.log')
three['component_property_cases']=two['operations']['11']
save()
print(three)
answer=run(3,'cargo','run',*cargo,'-p','ca-oracle','--','--compare-suggestions',cwd=d/'integration',log='suggestions.log')
assert answer==suggestions
n,keep,widen,drop=map(int,answer.split())
assert n==keep+widen+drop and n>=1000000 and min(keep,widen,drop)>0
three['generated_suggestions']=dict(total=n,keep=keep,widen=widen,drop=drop)
chords=run(3,'cargo','run',*cargo,'-p','ca-oracle','--','--compare-chords',cwd=d/'integration',log='chords.log')
assert chords==generated and int(chords.split()[0])>=1000000
three['generated_chords']=int(chords.split()[0])
spans=run(3,'cargo','run',*cargo,'-p','ca-oracle','--','--spans',cwd=d/'integration',log='spans.log')
assert spans==stock_spans and len(spans.splitlines())==2
three['span_stress']=spans.splitlines()
scale=run(3,'cargo','run',*cargo,'-p','ca-oracle','--','--scale',cwd=d/'integration',log='scale.log')
assert scale==stock_scale
three['frame_and_locality_sizes']=[int(s.split()[0]) for s in scale.splitlines()]
assert three['frame_and_locality_sizes']==[10000,20000,40000]
urls=run(3,'cargo','run',*cargo,'-p','ca-oracle','--','--compare-urls',cwd=d/'integration',log='urls.log')
assert urls==stock_urls
count,nul,allowed=map(int,re.fullmatch(r'(\d+) generated URLs, (\d+) with NUL, (\d+) permitted',urls.strip()).groups())
assert count>=1000000 and 0<nul<count and 0<allowed<count
three.update(generated_urls=count,urls_with_nul=nul,urls_permitted=allowed)
save()
from entries import observe,skip_check
three['function_entries']=observe(d,vectors,stock_scale)
save()
print(three['function_entries'])
assert not three['function_entries']['unreached']
three['bypass_refused'],three['adapter_controls']=skip_check(d,entry_docs)
save()
