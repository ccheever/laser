from pathlib import Path
import re,os,sys,hashlib,platform,subprocess,json,shlex,shutil
root=Path.cwd()
lane=Path(os.environ['LANE_ROOT'])
d=lane/'scratch'
laser=os.environ['LASER']
report=dict(compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],host=platform.platform(),
            rungs={k:dict(commands=[]) for k in [1,2,3]})
def save():
    (root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
def run(rung,*args,cwd=d,log=None,refuse=False):
    args=list(map(str,args))
    print(shlex.join(args),flush=True)
    result=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    s=result.stdout.decode(errors='replace')
    error=result.stderr.decode(errors='replace')
    entry=dict(cmd=shlex.join(args),cwd=str(cwd),status=result.returncode)
    report['rungs'][rung]['commands'].append(entry)
    if log:
        (d/log).write_text(s+error)
    if (result.returncode!=0)!=refuse:
        entry['failure']=(s+error)[-2000:]
        print((s+error)[:1500],entry['failure'])
        save()
        raise SystemExit(1)
    if refuse:entry['refused']=(s+error)[-400:]
    return s
files='vendor/base/text vendor/base/number vendor/syntax/shared vendor/syntax/lex/text vendor/syntax/lex/lib vendor/syntax/lex/grammar_table tags tree walk basic events arity url vnext guards properties clock gates candidate rereads sends chords windows shortcuts sets actions footprint frame values eval facts format suggestions view lib check entry'.split()
src='\n'.join((root/(n+'.lsrk')).read_text().expandtabs(2) for n in files)
(d/'ca.lsrk').write_text(src)
report['source']=hashlib.sha256(src.encode()).hexdigest()
one,two,three=report['rungs'].values()
run(2,'python3',root/'oracle/setup.py','stock')
cargo=['--offline','--locked']
stock=run(2,'cargo','test',*cargo,'-p','contract-analyze',cwd=d/'stock',log='stock.log')
two['stock']=sum(map(int,re.findall(r'test result: ok. (\d+) passed',stock)))
vectors=run(2,'cargo','run',*cargo,'-p','ca-oracle',cwd=d/'stock',log='oracle.log')
(d/'vectors').write_text(vectors)
two['vectors_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
cases=[line.split(':') for line in vectors.splitlines()]
for t in ['native64','wasm32']:
    msg=run(1,laser,'verify','ca.lsrk','--lean','--target='+t,log='verify-'+t)
    n,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',msg).groups())
    one[t]=dict(approved=n,residual=total-n)
build=[laser,'build','ca.lsrk','--release','--lean']
run(1,*build,'--target=native64','--emit-abi','abi','--static-lib','libca.a',log='build.log')
if sys.argv[1:]==["bench"]:
    subprocess.run(["python3","oracle/bench.py"],check=True)
    sys.exit()
wasm=['--target=wasm32','--wasm-export','laser_ca_run','-o','ca.wasm']
run(1,*build,*wasm,log='wasm.log')
run(2,'node',root/'oracle/wasm.js')
two['wasm']=len(cases)
def literal(v):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(v))+'"'
with (d/'tests.lsrk').open('w') as f:
    f.write(src)
    for i,(op,x,y) in enumerate(cases):
        f.write(f"""
pub fn test_ca_{i}() -> bool:
	facets no_gc, fuel
	var w: FixedArray[u32, {max(1,len(x))}]=fixed_new()
	var d: FixedArray[u8, {max(4096 if op=='8' else 1,len(y)//2)}]=fixed_new()
	let n=ca_run(op: {op}, x: {literal(x)}, edit w: w.as_mut_slice(), edit d: d.as_mut_slice())
	let expected={literal(y)}
	if n!=expected.len: return false
	for j in 0..<expected.len:
		if d[j]!=expected[j]: return false
	return true
""")
tt=d/'tests.lsrk'
tt.write_text(tt.read_text().expandtabs(2))
msg=run(2,laser,'test','tests.lsrk','--target=native64',log='test.log')
two['vendor_tests']=1
assert f'{len(cases)+1}/{len(cases)+1} passed' in msg
two['three_arm']=len(cases)
mutations=[('routes!=0','routes==0'),('if i==task: return true','if i==task: return false'),('return w[root]!=0','return false'),('b"performanceNow"','b"clock"')]
mutations.extend([("b\"analyze-send-twice\"","b\"dropped\""),("b\"analyze-send-assigned\"","b\"no-warning\"")])
mutations.append(('if n>=bound:', 'if false:'))
mutations.extend([("b\"analyze-property-read\"","b\"missed-property\""), ("b\"analyze-unknown-capability\"","b\"missed-capability\""), ("b\"analyze-resource-clock\"","b\"missed-clock\""), ("b\"analyze-surface-arguments\"","b\"missed-surface\"")])
mutations.extend([("if n>=1: return 1","if n>=1: return 0"),("b\"analyze-shortcut-meta-only\"","b\"mutant\""),("b\"analyze-shortcut-world-key\"","b\"bad-key\""),("if op==14: return ca_byte(edit d:, p: 0, v: 1)","if op==14: return ca_byte(edit d:, p: 0, v: 0)")])
mutations.extend([('w[15]+=1','w[15]+=2'),('if matches==1:', 'if matches==7:'), ('outside allowlist via','outside via'), ('return ca_names(x:, w:, set: 11','return ca_names(x:, w:, set: 10'),('w[12]=w[12]|2','w[12]=w[12]|4')])
mutations.extend([('observed writes exceed','observed writes miss'),('if w[22]!=0:', 'if false:'),('if v==2:', 'if v==20:'),('may be reset after the latch','might reset'),('if t==CA_NEG: return ca_negate','if false: return ca_negate')])
from seeds import mutate
rereads=Path('rereads.lsrk').read_text().expandtabs(2)
mutations.extend((rereads,mutate(rereads,i)) for i in range(4))
for index,(a,b) in enumerate(mutations):
    assert a in src
    (d/'mutant.lsrk').write_text(src.replace(a,b,1))
    run(2,laser,'build','mutant.lsrk','--release','--lean',*wasm,log='mutant.log')
    run(2,'node',root/'oracle/wasm.js',refuse=True)
two['mutations']=len(mutations)
run(1,*build,*wasm)
save()
print(len(cases),'three-arm comparisons')
msg=run(3,'python3',root/'oracle/adapter/run.py',log='integration.log')
summary=re.findall(r'test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored',msg)
assert int(summary[0][0])==2 and len(summary)>2
three.update(crate=int(summary[0][0]),dependent='contract-lower',command='cargo test --locked --offline --no-fail-fast -p contract-analyze -p contract-lower',dependent_passed=sum(int(t[0]) for t in summary[1:]),ignored=sum(int(t[2]) for t in summary))
save()
print(three)
