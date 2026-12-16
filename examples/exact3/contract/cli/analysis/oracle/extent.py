"""Run the normal vector tests and the native maximum-length loan on each change."""
import csv
import shutil
from group_runner import work, oracle, run, evidence, failures


def audit_placement():
    directory=work/'extent'
    directory.mkdir(exist_ok=True)
    for f in (work/'placement.lsrk',work/'placement_test.lsrk',oracle/'extent.c'):
        shutil.copyfile(f,directory/f.name)
    command=('if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
             '"$LASER" test placement_test.lsrk && '
             '"$LASER" build placement.lsrk --release --lean --emit-abi abi --static-lib libplacement.a && '
             'cc -O3 -ffp-contract=off -Iabi extent.c libplacement.a -o extent && ./extent')
    table=work/'placement-audit.tsv'
    output=run(2,'audit_placement',['kmutate','placement.lsrk','--root','.',
               '--jobs','2','--max','40','--seed','1','--timeout','180','--out',table,
               '--run',command],cwd=directory,exits=(0,1))
    assert 'unchanged copy passed' in output
    with table.open() as stream:
        rows=list(csv.DictReader(stream,delimiter='\t'))
    refused=sum(item['result']=='refused' for item in rows)
    evidence['rungs']['2'][-1].update(seeded=len(rows),refused=refused,extent_cases=2,
        survivors=[item for item in rows if item['result']!='refused'])
    if refused!=40 or len(rows)!=40:
        failures.append('audit_placement')
