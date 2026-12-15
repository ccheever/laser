"""Seed faults against a private copy, replaying only affected vector families."""
import os, subprocess, sys
from pathlib import Path

families = {
    'values':'target', 'arms':'arms', 'overflow':'overflow', 'metrics':'metric grouped',
    'prop_syntax':'prop','contain':'position abs','style_syntax':'style',
}
def mutations(src,work):
    env=dict(os.environ,CL_VALUES_DRIVER=str(src/'oracle'))
    all_rows=[]
    for key,tests in families.items():
        output=work/(key+'.tsv')
        output.unlink(missing_ok=True)
        run='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py '+tests
        cmd=['kmutate',key+'.lsrk','--root','.', '--max','3','--jobs','1','--seed','41','--out',str(output),'--run',run]
        print(' '.join(cmd),flush=True)
        p=subprocess.run(cmd,cwd=src,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/('kmutate_'+key+'.log')).write_text(p.stdout)
        print(p.stdout[-650:],flush=True)
        if not output.exists(): raise RuntimeError(p.stdout)
        all_rows.extend(key+'\t'+line for line in output.read_text().splitlines())
    (work/'faults.tsv').write_text('\n'.join(all_rows)+'\n')
    return all_rows
if __name__=='__main__':
    mutations(Path(__file__).resolve().parents[1],Path(os.environ['CARGO_TARGET_DIR'])/'lower_values')
