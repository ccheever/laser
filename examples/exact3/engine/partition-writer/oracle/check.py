import hashlib,json, os, platform, re, struct, subprocess, sys
from stock import P, base, observe, vectors
base.mkdir(parents=True,exist_ok=True)
laser=os.environ['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'full'
if mode not in {'quick','build','bench','captured','full'}:sys.exit('expected full, build, quick, captured, bench or audit')
compiler_hash=hashlib.sha256(P(laser).read_bytes()).hexdigest()
commands=['python3 ../../base/refresh.py vendor/base']
vendor={}
for path in sorted(P('vendor').rglob('*.lsrk')):
    relative=path.relative_to('vendor')
    data=path.read_bytes()
    if relative.parts[0]!='base':
        assert data==(P('../..')/relative).read_bytes(),f'stale copy: {path}'
    vendor[str(relative)]=hashlib.sha256(data).hexdigest()
print('verified vendored files',len(vendor))
def run(*cmd,fail=False):
    commands.append(' '.join(str(x).replace(str(base),'$BUILD').replace(laser,'$LASER') for x in cmd))
    p=subprocess.run(cmd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if (p.returncode!=0)!=fail:
        print(p.stdout)
        raise RuntimeError(commands[-1])
    print(commands[-1],p.stdout.splitlines()[0] if p.stdout else '')
    return p.stdout

def tests(group,rows):
    width=len(rows[0])
    result=''
    for pos in range(0,len(rows),80):
        chunk=rows[pos:pos+80]
        buf=b''.join(struct.pack(f'<{width}Q',*row) for row in chunk)
        data=''.join('\\x%02x'%x for x in buf)
        result+=f'''
@export_abi
pub fn test_pw_{group}_{pos}() -> bool:
	facets fuel
	let data=b"{data}"
	var row: FixedArray[u64,{width}]=fixed_new()
	for i in 0..<{len(chunk)}:
		for j in 0..<{width}:
			row[j]=data.read_u64_le((i*{width}+j)*8)
		if not pw_{group}_case(row.as_slice()): return false
	return true
'''
    return result

from join import source as joined
version=run(laser,'--version').strip()
assert 'git='+os.environ['K_PIN'] in version,version
source=joined()
lib=base/'writer.lsrk'
lib.write_text(source)
abi=base/'abi'
build=run(laser,'build',lib,'--lean','--release','--emit-abi',abi,'--static-lib',base/'libpw.a')
approved,total=map(int,re.search(r'(\d+)/(\d+) CheckIr',build).groups())
if mode=='build':sys.exit()
if mode=='bench':
    from bench import bench
    bench()
    sys.exit()
rung1=dict(approved=approved,residual=total-approved,commands=commands.copy())
commands.clear()
seeds=[('id>1 and x[6]', 'id>2 and x[6]'),('1-x[13]','x[13]')]
seeds.extend([('if served: s[4]=1','if served: s[4]=0'),('tag==2 and limit>','tag==2 and limit>='),('debt[0]==16','debt[0]==15'),('first and q[0]==1','first and q[0]==2')])
seeds.extend([
    ('seq==s[5] and id==s[6]','seq!=s[5] and id==s[6]'),
    ('s[at]<PW_PASSES','s[at]<=PW_PASSES'),
    ('rank[1]>=position','rank[1]>position'),
    ('before+1==head','before+2==head'),
    ('if rc==2: return rc','if rc==1: return rc'),
    ('q[16]=q[16]+%1','q[16]=q[16]+%2'),
    ('if result==1: return 7','if result==1: return 0'),
    ('if b[0]==0: return 0','if b[0]!=0: return 0'),
    ('meta[9]=1','meta[9]=2'),
    ('completion==2 or completion==3','completion==2 and completion==3')
])
seeds.extend([('if used>=56:', 'if used>56:'),('if q[16]==4294967295:','if q[16]==4294967294:'),
              ('completion==5: return 6','completion==5: return 5')])
seeds.extend([('seq==18446744073709551615: return 24','seq==18446744073709551614: return 24'),
              ('prior+%as_u64(wire.len)','prior+as_u64(wire.len)'),
              ('pw_idle(why==0 and more)','pw_idle(more)')])
seeds.extend([('if failure==2 or failure==10: s[8]=0','if failure==2 and failure==10: s[8]=0'),
              ('if tag==0 and not names: return 29','if tag==0 or not names: return 29')])
for before,_ in seeds:assert source.count(before)==1,before
if mode=='full':
    from concurrent.futures import ThreadPoolExecutor
    import calls,extended,generated,overflow
    (base/'evidence.json').unlink(missing_ok=True)
    os.environ['PW_HITS']=str(calls.instrument(base))
    pool=ThreadPoolExecutor(max_workers=1)
    sweep=pool.submit(extended.sweep)
    commands.append(observe())
    comparison=generated.compare(commands)
    carries=overflow.compare(commands)
observed={}
counts={}
replay=P('oracle/replay.lsrk').read_text()
for group in ['load','admit','door','queue','post','step','failure','cancel','message','misuse']:
    path=P(f'oracle/{group}.jsonl')
    committed=set(path.read_text().splitlines())
    if mode in ('full','captured'):
        live=set(vectors(group).splitlines())
        observed[group]=len(live)
        assert live,group
        if group in ('admit','failure','message','misuse'):assert live==committed,group
        committed.update(live)
    rows=sorted(map(json.loads,committed))
    counts[group]=len(rows)
    replay+=tests(group,rows)
test=base/'replay.lsrk'
(base/'vectors.lsrk').write_text(replay)
test.write_text(source+'\n'+replay)
from laser_test import replay as run_tests
parity=run_tests(test,commands)
if mode=='quick':sys.exit()
wasm=base/'pw.wasm'
wasm_log=run(laser,'build',test,'--lean','--release','--target=wasm32','-o',wasm)
wa,wt=map(int,re.search(r'LEAN (\d+)/(\d+)',wasm_log).groups())
ntests=int(run('node','oracle/wasm.js',wasm))
for before,after in seeds:
    assert source.count(before)==1
    mutant=base/'fault.lsrk'
    mutant.write_text(source.replace(before,after)+'\n'+replay)
    run_tests(mutant,commands,'test_pw_exhausted' if before.endswith('return 24') else '')
if mode=='full':
    assert hashlib.sha256(P(laser).read_bytes()).hexdigest()==compiler_hash, 'compiler changed during replay'
    from integrate import integrate,counts as cargo_counts
    assert ntests==parity
    rung2=dict(commands=commands.copy(),rust=cargo_counts((base/'stock.log').read_text()),
               capture='fresh',generated=comparison,overflow=carries,observed=observed,vectors=counts,tests=parity,wasm=ntests,refused=len(seeds),changes=seeds)
    commands.clear()
    rung3=integrate(commands,sweep)
    pool.shutdown()
    rung3['commands']=commands.copy()
    writer=rung3['exact-partition-writer']
    assert writer['suites'] and all(writer['suites'])
    probes=sum(p.read_text().count('#[test]') for p in P('oracle').glob('*.rs')
               if p.stem in ('capture','trace','queue','door','record'))
    assert rung2['rust']['passed']==writer['suites'][0]+rung3['extended']+probes
    assert rung2['rust']['ignored']==0
    rung2['rust']['probes']=probes
    rung2['wasm_approved'],rung2['wasm_residual']=wa,wt-wa
    evidence=dict(host=platform.platform(),rust=os.environ['EXACT3_PIN'],compiler=os.environ['K_PIN'],
        compiler_sha256=compiler_hash,vendor_sha256=vendor,library_sha256=hashlib.sha256((base/'libpw.a').read_bytes()).hexdigest(),
        rustc=run('rustc','--version').strip(),rung1=rung1,rung2=rung2,rung3=rung3)
    print('runtime entries, refused skips and overrides',len(rung3['calls']['observed']),
          rung3['calls']['early_returns_refused'],rung3['calls']['overrides_refused'])
    print('evidence',base/'evidence.json')
    (base/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
