import json, os, platform, re, struct, subprocess, sys
from stock import P, base, observe, vectors
base.mkdir(parents=True,exist_ok=True)
laser=os.environ['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'full'
commands=[]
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

source='\n'.join(P(f).read_text() for f in P('order').read_text().split())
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
if mode=='full':commands.append(observe())
if mode=='captured':commands.append('cargo test --locked --offline -p exact-partition-writer --lib -- --test-threads=2')
counts={}
replay=P('oracle/replay.lsrk').read_text()
for group in ['load','admit','door','queue']:
    path=P(f'oracle/{group}.jsonl')
    if mode in ('full','captured'):assert path.read_text()==vectors(group),group
    rows=list(map(json.loads,path.read_text().splitlines()))
    counts[group]=len(rows)
    replay+=tests(group,rows)
test=base/'replay.lsrk'
test.write_text(source+'\n'+replay)
result=run(laser,'test',test)
if mode=='quick':sys.exit()
wasm=base/'pw.wasm'
run(laser,'build',test,'--lean','--release','--target=wasm32','-o',wasm)
ntests=int(run('node','oracle/wasm.js',wasm))
seeds=[('id>1 and x[6]', 'id>2 and x[6]'),('1-x[13]','x[13]')]
seeds.extend([('s[4]=1','s[4]=0'),('tag==2 and limit>','tag==2 and limit>='),('debt[0]==16','debt[0]==15'),('first and q[0]==1','first and q[0]==2')])
for before,after in seeds:
    assert source.count(before)==1
    mutant=base/'fault.lsrk'
    mutant.write_text(source.replace(before,after)+'\n'+replay)
    rejected=run(laser,'test',mutant,fail=True)
    assert 'test_pw_' in rejected,rejected
if mode in ('full','captured'):
    evidence=dict(host=platform.platform(),rust=os.environ['EXACT3_PIN'],compiler=os.environ['K_PIN'],
        rustc=run('rustc','--version').strip(),commands=commands,
        rung1=dict(approved=approved,residual=total-approved),
        rung2=dict(vectors=counts,tests=int(re.search(r'(\d+)/\d+ passed',result).group(1)),wasm=ntests,refused=len(seeds)))
    P('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
