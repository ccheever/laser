"""Record which ABI paths the unchanged Rust test binaries really use."""
from pathlib import Path
from collections import defaultdict,Counter
import os,re

def bindings(work):
    source=(work/'abi/g2.rs').read_text()
    notes=Path(__file__).with_suffix('.rs').read_text()
    names=[]
    def inject(m):
        n=m[1]
        words='words' if n=='g2_encode_payload' else '&[]'
        names.append(n)
        return m[0]+f'\n    super::g2_visit({len(names)-1},"{n}",{words});'
    code=re.sub(r'^pub fn (g2_\w+)\(.*?LaserError> \{',inject,source,flags=re.M)
    assert 0<len(names)<=256 and 'g2_encode_payload' in names
    (work/'visits').mkdir()
    os.environ['G2_VISITS']=str(work/'visits')
    (work/'observed.rs').write_text(code+'\n'+notes)

def collect(work,log,timing):
    visited=defaultdict(set)
    first={}
    for p in (work/'visits').iterdir():
        for line in p.read_text().splitlines():
            exe,test,name,*args=line.split('\t')
            visited[exe,test].add(name)
            if args:
                assert len(args)==12
                first[exe,test]=' '.join(args)
    rows=['package\tfile\ttest\tbindings']
    counts=Counter()
    inputs=[]
    for line in (log+'\nG2_TIMINGS\n'+timing).splitlines():
        if line=='G2_TIMINGS': group='2d'
        if 'Running unittests' in line:
            group='2d' if 'exact_game_2d' in line else 'tiles'
        if 'Running ' in line and '.rs (' in line:
            path=line.split(' (')[0].split()[-1]
            exe=Path(line.split(' (')[-1][:-1]).name
        if re.match(r'^test .* \.\.\. ok$',line):
            test=line.split()[1]
            names=visited.get((exe,test),set())
            counts[group+'_cases']+=1
            counts[group+'_visits']+=bool(names)
            rows.append('\t'.join([group,path,test,','.join(sorted(names)) or '-']))
            if (exe,test) in first:
                inputs.append((group,path,test,first[exe,test]))
    assert counts['2d_visits'] and counts['tiles_visits'] and inputs,counts
    (work/'visits.tsv').write_text('\n'.join(sorted(rows[1:]))+'\n')
    (work/'payloads').write_text(''.join(row[-1]+'\n' for row in sorted(inputs)))
    counts['payload_cases']=len(inputs)
    return counts
