"""Retest historical survivors where a line contains repeated operators.

The sampler gives line numbers but no columns. Try every matching column.
Picture pipelines use full native buffers and are checked by textures.rs.
"""
import csv
import gzip
import hashlib
import json
from pathlib import Path
import re


def followup(src, helpers, d, emit, subset, mutation_suite, laser_test):
    vectors=gzip.decompress(Path("oracle/vectors.gz").read_bytes()).decode()
    cases=emit(vectors.splitlines())
    checks=[]
    info=[]
    for row in csv.DictReader(open('oracle/mutations.tsv'),delimiter='\t'):
        if row['result']!='SURVIVED' or row['followup'].startswith('equivalent') or row['file']=='picture_bake.lsrk': continue
        file=Path(row['file'])
        line=int(row['line'])-1
        lines=file.read_text().splitlines()
        old=lines[line]
        i=line
        while src.count('\n'.join(lines[i:line+1]))!=1 and i>0:i-=1
        before='\n'.join(lines[i:line+1])
        assert src.count(before)==1,before
        group=row['followup'].split()[0]
        assert group in row['groups'].split()
        probes='\n'.join(code for key,code in cases.items() if key.startswith('test_ab_'+group+'_'))
        assert probes,group
        for m in re.finditer(re.escape(row['was']),old):
            repl=old[:m.start()]+row['became']+old[m.end():]
            after='\n'.join(lines[i:line]+[repl])
            info.append(dict(file=file.name,line=line+1,column=m.start()+1,group=group,was=row['was'],became=row['became']))
            checks.append((before,after,probes))
    p=d/'followup.lsrk'
    p.write_text(mutation_suite(src,helpers,checks))
    (d/'probes.json').write_text(json.dumps(info,indent=2))
    assert len(info)==30
    failed=laser_test(p,negative=True)

    # These six locations have separate boundary tests in capacity_checks.
    # The other two require their original checks in isolation after a trap.
    expected={
        ('catalogue.lsrk',97,32),('catalogue.lsrk',97,55),('catalogue.lsrk',97,76),
        ('texture_text.lsrk',54,9),('transaction.lsrk',35,30),('transaction.lsrk',35,43),
        ('asset_bake_wasm.lsrk',36,6),('sources.lsrk',13,6),
    }
    recheck={(r["file"],r["line"],r["column"]) for i,r in enumerate(info) if f"test_ab_fault_{i}" in failed}
    assert len(failed)==len(recheck) and recheck<=expected, recheck-expected
    isolated={}
    for group,file,guard in [
        ('outputs','asset_bake_wasm.lsrk','end<at or end>data.len'),
        ('sources','sources.lsrk','end<start or end>names.len')
    ]:
        local=Path(file).read_text()
        assert local.count(guard)==1 and src.count(local)==1
        tests=emit([line for line in vectors.splitlines() if line.startswith(group+' ')])
        bad=d/("bad_"+group+".lsrk")
        changed=src.replace(local,local.replace(guard,'false'))
        bad.write_text(subset(changed+helpers+'\n'+'\n'.join(tests.values())))
        errors=laser_test(bad,negative=True)
        assert errors,group
        isolated[group]=dict(tests=len(tests),failed=len(errors),sha256=hashlib.sha256(bad.read_bytes()).hexdigest())
    return dict(columns=len(info),batch_mismatches=len(info)-len(failed),isolated=isolated,
                suite_sha256=hashlib.sha256(p.read_bytes()).hexdigest(),
                note="Separate from the historical kmutate results. See capacity for six column-specific checks.")
