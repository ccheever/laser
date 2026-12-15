"""Sample the same conditions on a clean copy of each implementation file."""
from pathlib import Path
from join import src, library, parts
import csv, hashlib, os, sys, subprocess

def mutations(work,selected=()):
    digest = hashlib.sha256(Path(os.environ['LASER']).read_bytes()).hexdigest()
    work = work/digest
    work.mkdir(exist_ok=True,parents=True)
    os.environ.update(TERM_MUTATION_WORK=str(work),TMPDIR=str(work))
    (work/'prefix').write_text(library()[:-len(library(True))])
    cmd='python3 -B oracle/fault.py'
    if os.environ.get('LANE_ROOT'):
        cmd='source "$LANE_ROOT/lane-env.sh" && '+cmd
    allowed = [line.split('\t')[:4] for line in (src/'mutation-survivors.tsv').read_text().splitlines()[1:]]
    rows = []
    for file in selected or parts:
        path=work/(file+'.tsv')
        path.unlink(missing_ok=True)
        result=subprocess.run(['kmutate',file,'--root','.', '--run',cmd,'--max','1','--seed','1254','--out',path],
                              cwd=src,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        print(result.stdout[-700:],flush=True)
        with path.open() as f:
            row, = csv.DictReader(f,delimiter='\t')
        fault = [row[key] for key in ('file','line','was','became')]
        if row['result']!='refused' and not (row['result']=='SURVIVED' and fault in allowed):
            raise RuntimeError(row)
        if row['result']=='refused':
            folder=work/(work/'last').read_text()
            if file=='inputs.lsrk':
                assert 'expected exclusive upper bound' in (folder/'build.log').read_text()
            elif file=='render.lsrk':
                assert 'FAIL test_cl_term_guard_operand_kind' in (folder/'private.log').read_text()
            else:
                assert 'AssertionError' in (folder/'result.log').read_text()
        rows.append(fault+[row['result']])
    return rows

if __name__=='__main__':
    mutations(Path(sys.argv[1]).resolve(),sys.argv[2:])
