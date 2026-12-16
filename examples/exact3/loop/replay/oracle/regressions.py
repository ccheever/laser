"""Repeat every escaped mutation with the additional assertions enabled."""
import csv, tempfile, json, re
from pathlib import Path
import stage, modules, sweep, faults

def key(row):
    return (row['file'],row['line'],row['was'],row['became'])

def replay(c,rows):
    with tempfile.TemporaryDirectory() as d:
        p=Path(d)
        script=p/'all.js'
        script.write_text('\n'.join(Path('oracle/'+s+'.js').read_text() for s in ['wasm','probes','regressions']))
        def probe(binary,reject=False):
            out=c.run(['node',script,binary,*modules.support[4:6]],reject=reject)
            if reject:
                assert 'AssertionError' in out or 'RuntimeError' in out,out[-1000:]
            else:
                return list(map(int,out.splitlines()))
        counts=probe(c.stage/'replay.wasm')
        assert counts==[len(Path(s).read_text().splitlines()) for s in modules.support[4:6]]
        stage.assemble(p,modules.paths)
        missed=[]
        for row in rows:
            if row['result']!='SURVIVED':continue
            name,num,before,after=key(row)
            source=Path(name).read_text().splitlines()
            i=int(num)-1
            assert source[i].strip().startswith(row['source']),row
            line=source[i]
            matches=list(re.finditer(re.escape(before),line))
            assert matches
            # kmutate records the line, not the byte position. Check every
            # matching occurrence so ambiguous repeated operators cannot hide.
            for m in matches:
                source[i]=line[:m.start()]+after+line[m.end():]
                changed=p/name
                changed.write_text('\n'.join(source)+'\n')
                stage.assemble(p,[changed if a==name else a for a in modules.paths])
                faults.build(c.run,c.laser,p)
                probe(p/'replay.wasm',True)
            missed.append(key(row))
            print('refused on replay',key(row),flush=True)
    return counts,missed

def check(c):
    timed=sweep.sweep('simulate.lsrk')
    remaining=[key(r) for r in timed if r['result']=='SURVIVED']
    reasons=[key(r) for r in csv.DictReader(open('mutation-survivors.tsv'),delimiter='\t') if r['reason']]
    other=modules.run()
    equivalent=[key(r) for r in other if r['result']=='SURVIVED' and key(r) in reasons]
    assert remaining+equivalent==reasons
    total=len(timed)+len(other)
    other=[r for r in other if key(r) not in equivalent]
    import cache
    counts,extra=cache.recheck(c,other,lambda:replay(c,other))
    assert [tuple(r) for r in extra]==[key(r) for r in other if r['result']=='SURVIVED']
    assert counts==modules.probe(c.stage/'replay.wasm')
    return dict(command='python3 -B oracle/regressions.py',wasm=counts,
                sampled=total,refused_initially=total-len(extra)-len(reasons),
                refused_after_probe=extra,equivalent=reasons)

if __name__=='__main__':
    import check as c
    result=check(c)
    (c.work/'sweeps.json').write_text(json.dumps(result))
    print(result)
