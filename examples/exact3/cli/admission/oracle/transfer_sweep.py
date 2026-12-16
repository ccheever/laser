"""One isolated function namespace per seeded fault. Share only read-only dependencies."""
import hashlib, json, os, re, subprocess
from pathlib import Path

# kmutate reports the operator and line, not the column. Replay every
# possible surviving column on each multi-condition line.
def guards(line):
    args=line.split(' or ')
    return [(a+' or '+b,a+' and '+b) for a,b in zip(args,args[1:])]

faults={
    'check': [
        ('count>(dst.len-3)/3','count>=(dst.len-3)/3'),
        ('change.first>change.end or not xcli_loan_text(b:,at: change.text)','false'),
        *guards('phase>2 or state.ok>1 or findings<state.findings or lines<state.lines or holes<state.holes or errors<state.errors'),
        *guards('errors>1 or state.errors>~0-errors or state.findings==~0 or state.lines==~0'),
    ],
    'buffer': [
        ('b.len<4','b.len<=4'),
        ('b.read_u32_le(0)!=set.count','b.read_u32_le(0)==set.count'),
        ('set.first>rows.len','set.first>=rows.len'),
        ('set.count>rows.len-set.first','set.count>=rows.len-set.first'),
        ('pos: u32=4','pos: u32=0'),
        ('path+4','path+3'),
        ('source+4','source+3'),
        ('set.first+i','i'),
        ('pos==b.len','pos<=b.len'),
        ('not xcli_loan_text(b:,at: source)','xcli_loan_text(b:,at: source)'),
    ],
    'fmt': [
        ('info.len<9','info.len<=9'),
        ('info[0]!=1','info[0]==1'),
        ('row.formatted!=0','row.formatted==0'),
        ('info[0]=2','info[0]=3'),
        ('5..<9','5..<8'),
        ('row.diagnostic!=1','row.diagnostic==1'),
        ('n: 16','n: 15'),
        ('info[5]=1','info[5]=0'),
        ('row.span+4','row.span+8'),
        ('row.span+8','row.span+4'),
    ],
    'module': [
        ('row.release!=1','row.release!=0'),
        ('b.read_u32_le(at)<6','b.read_u32_le(at)<8'),
        ('row.output==0','row.output!=0'),
        ('b"web"','b"ios"'),
        ('loc.end>size','loc.end>=size'),
        ('row.operation==1','row.operation!=1'),
        ('row.operation==2','row.operation!=2'),
        ('location[0]=end','location[0]=0'),
        ('line+=1','line+=2'),
        ('end-start','end'),
    ],
}

def run(root,w,name):
    impl=(w/(name+'_transfer.lsrk')).read_text()
    tests=(w/(name+'_transfer_edges.lsrk')).read_text()
    support=(w/'support.lsrk').read_text()
    header='\n'.join(l for l in impl.splitlines() if l.startswith('from '))
    body=impl[len(header):].replace('@export_abi\n','')
    symbols=re.findall(r'fn (\w+)\(',body+tests)
    cases=[s for s in symbols if s.startswith('test_')]
    assert cases
    sources=[header,support]
    args=[os.environ['LASER'],'build','batch.lsrk','--release','--target=wasm32','--json']
    results=[]
    for j,(before,after) in enumerate([('','')]+faults[name]):
        if j: assert body.count(before)==1,before
        unit=body.replace(before,after)+tests
        unit+='\n@export_abi\npub fn xcli_fault_'+str(j)+'() -> bool:\n\tfacets fuel\n\treturn '+' and '.join(s+'()' for s in cases)+'\n'
        for symbol in symbols:
            unit=re.sub(r'\b'+symbol+r'\b','xcli_arm_'+str(j)+'_'+symbol,unit)
        sources.append(unit)
        args.extend(['--wasm-export','laser_xcli_fault_'+str(j)])
    (w/'batch.lsrk').write_text('\n'.join(sources))
    cli=Path(__file__).with_suffix('.mjs')
    inputs={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in
            [*sorted(w.glob('*.lsrk')),Path(__file__),cli,root/'oracle/transfers.py']}
    report=dict(compiler=os.environ['K_PIN'],inputs=inputs,results=results)
    dest=root/(name+'-transfer-sweep.json')
    if dest.exists():
        old=json.loads(dest.read_text())
        if old['inputs']==inputs and old['compiler']==report['compiler'] and old['results']==[list(f) for f in faults[name]]:
            print('Verified',name,len(old['results']),'refusals')
            return 0
    subprocess.run(args,cwd=w,check=True)
    for j,fault in enumerate([None]+faults[name]):
        result=subprocess.run(['node',cli,str(j)],cwd=w)
        if j and result.returncode==3:
            report.setdefault('traps',[]).append(j)
        elif result.returncode!=(1 if j else 0):
            raise AssertionError((fault,result.returncode))
        if j: results.append(fault)
    dest.write_text(json.dumps(report,indent=2)+'\n')
    return 0
