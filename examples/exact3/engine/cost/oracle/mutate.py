"""A failure counts only if the selected assertion actually executes."""
from pathlib import Path
import json, re, os, subprocess, sys
from sweeps import files, sha

mutations=[
 ('nested_phase_limits','ops[limit]<=90','ops[limit]<90'),
 ('witness','count>texts.len-at','count>=texts.len-at'),
 ('witness','if row==0: return ec_rows_check','if row!=0: return ec_rows_check'),
 ('press_report','offset: at, length: n','offset: 0, length: n'),
 ('press_report','ROW_PHASE ','ROW_PHAZE '),
 ('press_report','ns: lows[2*j+1]','ns: lows[2*j]'),
 ('press_report','4*(i/7)+j','4*(i/7)'),

 ('drain','if r.by_node!=0','if r.by_node==0'),
 ('drain','if r.table==0','if r.table!=0'),
 ('drain','s.count+=1','s.count+=0'),
 ('drain','s.completed+=1','s.completed+=2'),
 ('drain','if op==112: value=k','if op==112: value=0'),
 ('values','parent.value+=1','parent.value+=2'),
 ('values','as_u64(st[6])<<32','as_u64(st[6])<<31'),
 ('values','v.offset=p','v.offset=0'),
 ('values_report','if size==EC_SHORT: return EC_SHORT','if size!=EC_SHORT: return EC_SHORT'),
 ('trial','size*3+p','size*2+p'),
 ('trial','b"row-"','b"Row-"'),
 ('trial','b"positions.10"','b"positions.11"'),
 ('median','while end>mid:', 'while end>mid+1:'),
 ('median','xs[child+1]>xs[child]','xs[child+1]<xs[child]'),
 ('counter','b-a, ns:', 'b-a+1, ns:'),
 ('counter','dst[2]=after-before','dst[2]=after'),
 ('bracket','or step==2','or step==3'),
 ('record','not supported','supported'),
 ('record','not success','success'),
 ('record','instructions==0','instructions==1'),
 ('record','if b<a or','if b<a and'),
 ('pool','if n<=16','if n<=32'),
 ('pool','block>=EC_WITNESSED','block>EC_WITNESSED'),
 ('pool','pools[46]=0','pools[46]=high'),
 ('pool','alignment>EC_PAGE','alignment>=EC_PAGE'),
 ('pool','block>EC_SLAB/4','block>=EC_SLAB/4'),
 ('pool','at=(pools[44]+mask)','at=(pools[44]+0)'),
 ('pool','if value!=0:', 'if value==0:'),
 ('pool','pools[c]=value\n\t\treturn 5','pools[c]=0\n\t\treturn 5'),
 ('pool','pools[c]=value\n\t\treturn 0','pools[c]=head\n\t\treturn 0'),
 ('pool','state[1]+=1','state[1]+=2'),
 ('pool','requested<size','requested>size'),
 ('pool','alignment<=EC_PAGE and','alignment>EC_PAGE and'),
 ('pool','wired and present','wired or present'),
 ('law','ratio<=0.0','ratio<0.0'),
 ('law','old<=bound','old<bound'),
 ('law','ratio<=bound*','ratio<bound*'),
 ('law','ratio>old*','ratio>=old*'),
 ('law','if ratio>bound:', 'if ratio>=bound:'),
 ('law','0.05\n','0.04\n'),
 ('law','not ec_finite(old)','false'),
 ('law','not ec_finite(ratio)','false'),
 ('ceiling','count>limit','count>=limit'),
 ('calibration','low==0 or','low==1 or'),
 ('calibration','>0.02','>=0.02'),
 ('calibration','empty>25000','empty>=25000'),
 ('calibration','empty*%20>low','empty*%20>=low'),
 ('same','not frames or','not frames and'),
 ('font','factor: f32=0.8','factor: f32=0.7'),
 ('font','f64(trunc+1)','f64(trunc+2)'),
 ('font','u32_to_f64(bytes)','u32_to_f64(count)'),
 ('styled','offer==2: w=', 'offer==1: w='),
 ('summary','dst[column*3+2]=minimum','dst[column*3+2]=0'),
 ('summary','value.ns+%pairs','value.ns-%pairs'),
 ('report_shape','read_names','read_namEs'),
 ('body','mode==1 and i==0','mode==1 and i==1'),
 ('body','mode==2 or','mode==3 or'),
 ('capacity','b"State:"','b"state:"'),
 ('capacity','blocked-publication','blocked-Publication'),
 ('drive','Spm.vMjg.vRx.','Spm.vMig.vRx.'),
 ('drive','spmigbz','spmigzb'),
 ('drive','if turn==4: pos=','if turn==3: pos='),
 ('drive','oglzfphigz','oglzfpmigz'),
 ('drive','if blocked: return 2','if blocked: return 1'),
 ('drive','totals[0]+=bytes','totals[0]+=0'),
 ('drive','totals[2]+=1','totals[2]+=2'),
 ('drive','b"Note 1x 0"','b"Note 1z 0"'),
 ('plan','0x53d84c4c883593c1','0x53d84c4c883593c2'),
 ('plan','id)<<24','id)<<23'),
 ('layout','tag==2 or tag>3','tag==2 or tag>=3'),
 ('layout','if tag==2','if tag==1'),
 ('layout','if slots.len/2<rows.len','if slots.len/2<=rows.len'),
 ('refusal','completed<64','completed<=64'),
 ('refusal','if probe: return 3','if probe: return 2'),
 ('refusal','count!=1 or','count!=2 or'),
 ('refusal','stage==2: return code==EA_IDLE','stage==2: return code==EA_ACCEPTED'),
 ('refusal','totals[1]+=as_u64(writes)','totals[1]+=as_u64(reads)'),
 ('refusal','if changed!=expected','if changed==expected'),
 ('positioned','return n/2+1','return n/2'),
 ('positioned','costs[2*i]<minima','costs[2*i]>minima'),
 ('positioned','presses[index+3]','presses[index+2]'),
 ('requests','if step==1: return 0','if step==1: return 2'),
 ('requests','b"apk0cf"','b"apc0kf"'),
 ('requests','b"apcf"','b"apfc"'),
 ('requests','if address==0: return 0','if address==0: return 3'),
 ('requests','if step==2: return 4','if step==2: return 0'),
 ('requests','if prefix==0xffffffffffffffff','if prefix==0'),
 ('boundaries','if dst.len<3: return 4','if dst.len<2: return 4'),
 ('boundaries','pools.len<47','pools.len<46'),
 ('boundaries','reply.len<2','reply.len<1'),
 ('boundaries','if op!=0: return 6','if op!=4: return 6'),
 ('boundaries','if c>=44: return false','if c>44: return false'),
 ('boundaries','if totals.len<2','if totals.len<1'),
 ('boundaries','or offer>2','or offer>3'),
 ('boundaries','or kind>5','or kind>6'),
 ('boundaries','if code==0: return 0','if code==0: return 1'),
 ('report','x: first.bytes','x: first.changed'),
 ('report','wall_ns_min','wall_ns_mix'),
 ('report','x: pubs[i]','x: pubs[0]'),
 ('layout','rows[i]&0xffffffff','rows[i]'),
 ('layout','if status==2: count','if status==1: count'),
 ('calibration','/ec_float(low)>0.02','/ec_float(high)>0.02'),
 ('calibration','(x>>1)|(x&1)','(x>>1)'),
 ('font','q<8388608.0','q<4194304.0'),
 ('law','or old<=bound',''),
 ('ceiling','count>limit','count>limit+%1'),
 ('pool','clz64(n-1)','clz64(n)'),
 ('pool','value+EC_SLAB','value+EC_SLAB-16'),
 ('report','s.len>dst.len-pos','s.len>=dst.len-pos'),
 ('bracket_request','value-%state[1]','value-state[1]'),
 ('median','p<end/2','p<(end-1)/2'),
 ('text_boundaries','if n<0: return EC_SHORT\n\treturn pos+as_u32(n)\n\n// UTF-8', 'if false: return EC_SHORT\n\treturn pos+as_u32(n)\n\n// UTF-8'),
 ('styled_runs','if prefer_width: measured=w','if false: measured=w'),
 ('styled_runs','runs.read_u32_le(0)','runs.read_u32_le(4)'),
 ('address','if block>EC_PAGE: mask','if block>EC_PAGE*2: mask'),
 ('waiting','if c>=44: return false','if c>=43: return false'),
 ('summary_scratch','if scratch.len<n: return false','if scratch.len<n: return true'),
 ('select_parts','state[1]=total/2','state[1]=(total-1)/2'),
 ('select_parts','if state[1]<n:','if state[1]<=n:'),
 ('text_parts','if (n&65535)!=0','if (n&65535)==0'),
 ('text_parts','totals[0]+=count','totals[0]+=as_u64(text.len)'),
 ('text_parts','totals[1]+=as_u64(text.len)','totals[1]+=count'),
]
s=Path(os.environ['EC_DIR'])
parts=re.split(r'(?m)(?=^(?:pub )?(?:fn|const|record|sum) )',(s/'replay.lsrk').read_text().replace('@export_abi\n',''))
defs={}
for part in parts:
    match=re.match(r'(?:pub )?(fn|const|record|sum) (\w+)',part)
    if match:
        assert match[2] not in defs
        defs[match[2]]=part
def select(group):
    wanted={k for k in defs if k.startswith('test_ec_'+group)}
    assert wanted
    pending=list(wanted)
    while pending:
        k=pending.pop()
        for x in re.findall(r'\b\w+\b',defs[k]):
            if x in defs and x not in wanted:
                wanted.add(x)
                pending.append(x)
    return '\n'.join(src for k,src in defs.items() if k in wanted)
# Only executed negative tests count. Check the small Wasm replay first.
# Compiler errors, failed links and timeouts cannot become test witnesses.
cache=Path('oracle/targeted.json')
old_results=json.loads(cache.read_text()) if cache.exists() else {}
common=dict(compiler_pin=os.environ['K_PIN'],
    vendor_sha256=files(Path('vendor').rglob('*.*')),
    inputs_sha256=files([Path('oracle')/p for p in ('mutate.py','replay.py','sweeps.py','wasm.js','vectors.jsonl','host.jsonl')]+[Path('modules')]))
results={}
for i,(group,old,new) in enumerate(mutations):
    if len(sys.argv)>1 and str(i) not in sys.argv[1:]:continue
    src=select(group)
    assert old in src,(i,old)
    code=src.replace(old,new,1)
    key=sha((src+'\0'+code).encode())
    hit=None
    if old_results.get('inputs')==common:
        hit=old_results['results'].get(key)
    if hit is None:
        p=s/'mutant.lsrk'
        p.write_text(code)
        wasm=s/'mutant.wasm'
        subprocess.run([os.environ['LASER'],'build',p,'--target=wasm32','--release','--lean','-o',wasm],
                       check=True,stdout=subprocess.DEVNULL)
        r=subprocess.run(['node','oracle/wasm.js',wasm],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=30)
        if r.returncode:
            name=re.search(r'^Error: laser_(test_ec_\w+)$',r.stdout,re.M)
            assert name and 'fn '+name[1]+'(' in code,(i,r.stdout[:500])
            hit=['wasm',name[1]]
        else:
            r=subprocess.run([os.environ['LASER'],'test',p],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            name=re.search(r'FAIL (test_ec_\w+):',r.stdout)
            assert r.returncode==1 and name and '3-arm parity test' in r.stdout,(i,old,r.stdout[:500])
            hit=['three-arm',name[1]]
        (s/f'mutant{i}.log').write_text(r.stdout)
    assert 'fn '+hit[1]+'(' in code
    results[key]=hit
    print('refused',i,hit[1],hit[0],repr(old))
if len(sys.argv)==1:
    (s/'targeted.json').write_text(json.dumps(dict(inputs=common,results=results),indent=2,sort_keys=True)+'\n')
