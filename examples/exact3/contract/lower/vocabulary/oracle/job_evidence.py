"""Check the sampled faults against the exact focused program and toolchain."""
import csv
import hashlib
import json
import os
from pathlib import Path

def job_evidence(table, group):
    os.environ['VOCAB_ORIGINAL']=str(group)
    from job_mutant import signature
    from tool_identity import identity
    from shared import PLAN_ROWS
    root=group.parent
    files=[root/'vendor'/(k+'.lsrk') for k in PLAN_ROWS]
    files.extend(root/'vendor/plan/shared'/f for f in ['builder.lsrk','records.lsrk'])
    files.extend(root/'shared'/f for f in ['admission.lsrk','bindings.lsrk'])
    files.extend(root/'oracle'/f for f in ['join.py','shared.py','cli.py'])
    files.extend(root/'vendor/base'/f for f in ['number.lsrk','fields.lsrk','text.lsrk','checksum.lsrk','radix.lsrk','cursor.lsrk'])
    files.extend(root/'foundation'/f for f in ['identity.lsrk','operand.lsrk','bytes.lsrk','error.lsrk','warning_rank.lsrk','style_table.lsrk','style_names.lsrk'])
    from join import syntax_parts
    files.extend(root/'vendor/contract/syntax'/(part+'.lsrk') for part in syntax_parts)
    files.append(root/'types.lsrk')
    files.append(group/'dataset.lsrk')
    digests={str(f.relative_to(root)):hashlib.sha256(f.read_bytes()).hexdigest() for f in files}
    with table.open() as stream:
        rows=list(csv.DictReader(stream,delimiter='\t'))
    explanations=Path('mutation-survivors.tsv').read_text()
    assert rows and len(rows)<=40
    source=Path('dataset_job.lsrk').read_text().splitlines()
    for r in rows:
        assert r['file']=='dataset_job.lsrk'
        assert source[int(r['line'])-1].strip()==r['source']
        if r['result']=='refused': continue
        reason=f"{r['file']}\t{r['line']}\t{r['was']} to {r['became']}\t"
        assert r['result']=='SURVIVED' and reason in explanations,r
    return dict(inputs=signature(),tools=identity(),dependencies=digests,
                results=hashlib.sha256(table.read_bytes()).hexdigest(),
                command='./check.sh sweep dataset_job.lsrk',sampled=len(rows),
                refused=sum(r['result']=='refused' for r in rows))

def verify_job():
    record=Path('oracle/job_sweep.json')
    actual=job_evidence(record.with_suffix('.tsv'),Path.cwd())
    if json.loads(record.read_text())!=actual:
        raise ValueError('dataset job sweep inputs changed, refresh oracle/job_sweep.json and .tsv')
    return actual
