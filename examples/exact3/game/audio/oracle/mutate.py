"""Run independent single-edit mutants in one compilation.

For each mutation clone only the edited definition and callers on the
path to one existing vector. The rest of the program is unmodified and
shared. A compile error or an unexpected trap does not kill a mutant.
"""
import json, os, re, subprocess
from pathlib import Path

cases = [
    ('retention','ring_0','ga_ring_push','if n<cap: n+=1','if n<cap: n+=0'),
    ('wrap','ring_0','ga_ring_read','(back+i+1)','(back+i+0)'),
    ('clear','ring_0','ga_ring_clear','ring[2]=0','ring[2]=1'),
    ('stereo','ring_0','ga_ring_push','src[i*2+1]','src[i*2]'),
    ('clock','math','ga_div32','((hi%d)<<32)','((hi%1)<<32)'),
    ('ceiling','math','ga_ceil64','if rem==0:', 'if rem!=0:'),
    ('ratio','math','ga_fixed','65536.0','65535.0'),
    ('name','math','ga_named','return gd_fnv1a(name)','return 0'),
    ('order','ledger','ga_ledger_push','if ga_before(','if not ga_before('),
    ('undo','retry','ga_retry','state[8]!=32','state[8]==32'),
    ('sequence','retry','ga_retry','state[4]=first','state[4]=first+1'),
    ('message','receipt','ga_sentence','the command at sequence','the command of sequence'),
    ('nested','receipt','ga_receipt','and code==457','and code==458'),
    ('clip','facts','ga_check','f[7]>0','f[7]>3'),
    ('seam','facts','ga_facts','dst[10]=ga_bits(seam)','dst[10]=0'),
    ('diagnostics','facts','ga_finding','dc offset','dc OFFSET'),
    ('resonance','impact_0','ga_mode','310.0','311.0'),
    ('normalize','impact_4','ga_synthesize','0.85','0.84'),
    ('crossing','impact_1','ga_crossings','0.5','0.4'),
    ('version','plain','ga_wire_rows','version!=1','version!=2'),
    ('history','plain','ga_push','w[2]!=8','w[2]!=7'),
    ('oscillator','plain','ga_frame','gm_sin(ga_tau*t)','gm_sin(t)'),
    ('filter','heard','ga_frames_into','m[2]==0 and (a.low','m[2]!=0 and (a.low'),
    ('bus','plain','ga_sum','bus[p]=bus[p]+x','bus[p]=bus[p]-x'),
    ('digest','plain','ga_digest','final_rounds: 3','final_rounds: 2'),
]

def run():
    s=Path(os.environ['S'])
    source=(s/'suite.lsrk').read_text()
    pattern=r'^(?:pub )?fn (\w+)\(.*?(?=^\S|\Z)'
    defs={m[1]:m[0] for m in re.finditer(pattern,source,re.M|re.S)}
    deps={name:set(re.findall(r'\b(\w+)\(',body)) & defs.keys() - {name}
          for name,body in defs.items()}
    clones=[]
    for name,case,fn,before,after in cases:
        root='test_ga_'+case
        assert fn in defs and before in defs[fn] and before!=after,(name,fn)
        # Intersection of reachable callees with callers of the changed function.
        reachable={root}
        while True:
            more=set.union(*(deps[x] for x in reachable))-reachable
            if not more:break
            reachable.update(more)
        assert fn in reachable, name
        changed={fn}
        while True:
            more={f for f in reachable-changed if deps[f]&changed}
            if not more:break
            changed.update(more)
        for f in sorted(changed):
            body=defs[f]
            if f==fn:body=body.replace(before,after,1)
            def rename(match):
                x=match[0]
                if x==root:return 'test_ga_mut_'+name
                if x in changed:return 'ga_mut_'+name+'_'+x
                return x
            clones.append(re.sub(r'\b\w+(?=\()',rename,body))
    path=s/'mutants.lsrk'
    path.write_text((s/'audio.lsrk').read_text()+'\n'.join(clones))
    r=subprocess.run([os.environ['LASER'],'test',path],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (s/'mutants.log').write_text(r.stdout)
    killed=set(re.findall(r'FAIL test_ga_mut_(\w+): pilot=Ok\(0\) arm1=`test_ga_mut_\w+ 0 0` arm2=`test_ga_mut_\w+ 0 0`',r.stdout))
    missing={row[0] for row in cases}-killed
    print('Three-arm mutation refusals',len(killed),'of',len(cases),flush=True)
    if missing:
        print(r.stdout[:400])
        raise RuntimeError(sorted(missing))
    return sorted(killed)
if __name__=='__main__':run()
