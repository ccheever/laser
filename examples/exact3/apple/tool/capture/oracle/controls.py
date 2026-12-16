from vectors import replay
import csv, io, os, re, subprocess
from pathlib import Path

def survivors(work,code,original,results):
    """The fixed sweep is unchanged. Require each survivor to fail a new case."""
    data=Path('oracle/more.tsv').read_text()
    for row in Path('oracle/vectors.tsv').read_text().splitlines(True):
        if row.startswith("6\t1060\t"): data+=row
    tests=Path('oracle/regressions.lsrk').read_text()+'\n'+Path('oracle/provider_edges.lsrk').read_text()+'\n'+replay(data)
    count=len(re.findall(r'^pub fn test_at_',tests,re.M))
    rows=[]
    for unit,stats in results['sweeps'].items():
        for row in csv.DictReader(io.StringIO(stats['report']),delimiter='\t'):
            rows.append(row)
    def trial(source):
        (work/'boundary.lsrk').write_text(source+'\n'+tests)
        subprocess.run([os.environ['LASER'],'build','boundary.lsrk','--release','--lean',
                        '--target=wasm32','-o','boundary.wasm'],cwd=work,check=True,stdout=subprocess.DEVNULL)
        p=subprocess.run(['node',str(original.parent/'oracle/wasm.js'),'boundary.wasm',str(count)],
                          cwd=work,capture_output=True,text=True)
        if p.returncode and 'Error: laser_test_at_' not in p.stderr: raise RuntimeError(p.stderr)
        return p.returncode==0
    assert trial(code)
    missed=[]
    equivalent=[]
    for row in rows:
        if row['result']=='refused':continue
        if row['result']!='SURVIVED': raise ValueError(row)
        unit=Path(row['file'])
        lines=unit.read_text().splitlines(keepends=True)
        i=int(row['line'])-1
        line=lines[i]
        assert row['was'] in line
        # kmutate records a line and token but no column. Check all
        # matching sites on that line independently, preserving its index.
        for match in re.finditer(re.escape(row['was']),line):
            fault=line[:match.start()]+row['became']+line[match.end():]
            region=re.sub('^from .*$', '',unit.read_text(),flags=re.M)
            assert region in code
            changed=list(lines)
            changed[i]=fault
            change=re.sub('^from .*$', '', ''.join(changed),flags=re.M)
            mutated=code.replace(region,change,1)
            assert mutated!=code
            if trial(mutated):
                if str(unit)=='providers.lsrk' and i==17 and row['was']=='pc==CE_BAD' and row['became']=='false':
                    equivalent.append('providers.lsrk:18 CE_BAD, see mutation-survivors.tsv')
                    continue
                if str(unit)=='fields.lsrk' and i==60 and 'f.canvas==0' in fault:
                    equivalent.append('fields.lsrk:61 canvas, see mutation-survivors.tsv')
                    continue
                if str(unit)=='render.lsrk' and i==16 and row['was']=='and' and row['became']=='or':
                    equivalent.append('render.lsrk:17 outer guard, see mutation-survivors.tsv')
                    continue
                raise ValueError('survived extra replay '+str(row))
            missed.append(f"{unit}:{i+1}:{match.start()} {row['was']} -> {row['became']}")
    assert rows
    return dict(graph=results['sha256'],sweep='oracle/mutations.json',seeded=len(rows),refused=len(rows)-len(equivalent),equivalent=equivalent,additional_refusals=missed,
                extra_tests=count,recheck='laser build boundary.lsrk --release --lean --target=wasm32, node wasm.js')
