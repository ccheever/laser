"""Seed faults against a private copy, replaying only affected vector families."""
import os, subprocess, csv
from pathlib import Path

families = {
    'values':'target', 'arms':'arms', 'overflow':'overflow', 'metrics':'metric grouped',
    'prop_syntax':'prop','contain':'position abs','style_syntax':'style grid',
    'containment':'height','edits':'edit role','box_transform':'box','flex':'flex',
    'literals':'glass number','format':'height role','admission':'admit material',
    'describe':'describe','fields':'field scheme pair','style_checks':'guard',
}
def mutations(src,work):
    env=dict(os.environ,CL_VALUES_DRIVER=str(src/'oracle'))
    all_rows=[]
    expected={tuple(line.split('\t')[:4]) for line in (src/'mutation-survivors.tsv').read_text().splitlines()[1:]}
    counts={}
    assert {s+'.lsrk' for s in families}==set((src/'sources.txt').read_text().splitlines())
    cmds=[]
    for key,tests in families.items():
        output=work/(key+'.tsv')
        output.unlink(missing_ok=True)
        run='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py '+tests
        cmd=['kmutate',key+'.lsrk','--root','.', '--max','3','--jobs','1','--seed','41','--out',str(output),'--run',run]
        cmds.append(' '.join(cmd).replace(str(work),'$WORK'))
        print(cmds[-1],flush=True)
        p=subprocess.run(cmd,cwd=src,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/('kmutate_'+key+'.log')).write_text(p.stdout)
        print(p.stdout[-650:],flush=True)
        if not output.exists(): raise RuntimeError(p.stdout)
        with output.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==3,key
        for row in rows:
            identity=tuple(row[k] for k in ('file','line','was','became'))
            if row['result']=='SURVIVED':
                assert identity in expected,identity
            else: assert row['result']=='refused',row
        counts[key]=sum(r['result']=='refused' for r in rows)
        all_rows.extend(output.read_text().splitlines()[1:])
    (work/'faults.tsv').write_text('\n'.join(all_rows)+'\n')
    return dict(commands=cmds,seeded=len(all_rows),refused=sum(counts.values()),
                equivalent=len(all_rows)-sum(counts.values()),refused_by_module=counts)
if __name__=='__main__':
    mutations(Path(__file__).resolve().parents[1],Path(os.environ['CARGO_TARGET_DIR'])/'lower_values')
