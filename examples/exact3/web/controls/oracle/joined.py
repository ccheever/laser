"""Use the lead assembler and the frozen order. Output stays in scratch."""
import sys, os, json, csv, subprocess
from pathlib import Path

def test(work,all_groups=False,available=False,without_css=False):
    base=Path.cwd()
    sys.path.insert(0,str(base.parent/'oracle'))
    os.chdir(base.parent)
    try:
        from join import build,peers
        with open('GROUPS.tsv') as stream:
            groups=[row['group'] for row in csv.DictReader(stream,delimiter='\t') if Path(row['group']).is_dir()]
        assert 'controls' in groups
        held=[]
        if available:
            with open('oracle/held.tsv') as stream:
                held=[row['group'] for row in csv.DictReader(stream,delimiter='\t')]
            if without_css:held.append('css')
            groups=[g for g in groups if g not in held]
            assert 'controls' in groups and 'events' in groups
        elif not all_groups:
            groups=['embed','events','controls']
            # Active uses hooks' cold constants and predicates directly.
            # They have no sibling import for the peer resolver to follow.
            if 'active' in peers(groups,{}) and 'hooks' not in groups:
                groups.append('hooks')
        data=dict(groups=groups)
        if available:data['held']=held
        build(groups,work,data)
        data['controls']=json.loads(subprocess.check_output(['node','oracle/wasm.mjs',work/'joined/webjoined.wasm','--events'],cwd=base))
        return data
    finally:
        os.chdir(base)
        sys.path.pop(0)

if __name__=='__main__':
    work=Path(os.environ['TMPDIR'])
    assert sys.argv[1:] in [[],['all'],['available'],['available','--without-css']]
    data=test(work,'all' in sys.argv,'available' in sys.argv,'--without-css' in sys.argv)
    (work/'joined.json').write_text(json.dumps(data,indent=2)+'\n')
    print(data['controls'])
