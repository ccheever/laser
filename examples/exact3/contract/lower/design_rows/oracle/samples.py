"""Reproduce the offline kmutate sample separately from mandatory fault replays."""
import csv, json
from tool_identity import identity
import subprocess


def sample(root, work, rerun):
    sources = (root/'sources.txt').read_text().splitlines()
    result = {}
    for file in sources:
        if '/' in file:
            continue
        name = file.removesuffix('.lsrk')
        if rerun:
            # kmutate may return nonzero when it finds the documented equivalent fault.
            (work/f'{name}.tsv').unlink(missing_ok=True)
            status = subprocess.run(['bash','oracle/sweep.sh',name],cwd=root).returncode
            assert status in (0,1)
        directory = work if rerun else root/'oracle'
        with (directory/f'{name}.tsv').open() as f:
            rows = list(csv.DictReader(f, delimiter='\t',quoting=csv.QUOTE_NONE))
        assert len(rows)==8
        source = (root/file).read_text().splitlines()
        for row in rows:
            assert row['file']==file
            assert source[int(row['line'])-1].strip()==row['source'],row
            if row['result']=='SURVIVED':
                change=(file,row['line'],row['was'],row['became'])
                assert change in {
                    ('providers.lsrk','84','value==CL_NONE','false'),
                    ('authored.lsrk','18','file.root!=root','false'),
                    ('authored.lsrk','35','<','<='),
                    ('authored.lsrk','38','or','and'),
                    ('diagnostics.lsrk','167','n==CL_NONE','false'),
                    ('inherit.lsrk','56','dials.len==0 and mode==0','false'),
                },change
                with (root/'mutation-survivors.tsv').open() as details:
                    proofs=list(csv.DictReader(details,delimiter='\t'))
                assert any(p['file']==file and p['line']==row['line'] and p['reason']
                           and p['change']==row['was']+' to '+row['became'] for p in proofs)
            else:
                assert row['result']=='refused',row
        result[name]=sum(r['result']=='refused' for r in rows)
    pins=({name:identity()['pins']['laser'] for name in result} if rerun
          else json.loads((root/'oracle/sweep-pins.json').read_text()))
    assert set(pins)==set(result) and all(len(v)==40 for v in pins.values())
    return dict(pins=pins,seed=71,per_file=8,refused=result,mode='fresh' if rerun else 'recorded',
                reproduce='./check.sh sweep',exceptions='mutation-survivors.tsv')
