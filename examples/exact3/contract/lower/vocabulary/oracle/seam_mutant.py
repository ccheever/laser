"""Prepare one focused import closure, then substitute only the changed file."""
import csv, hashlib, json, os, re, subprocess, sys
from pathlib import Path

def stripped(path):
    return ''.join(line for line in path.read_text().splitlines(True) if not line.startswith('from '))

def focus():
    from groups import assemble
    from cli import reachable
    whole,paths=assemble()
    tests=Path('oracle/service_tests.lsrk').read_text()
    names=re.findall(r'^pub fn (test_cl_vocabulary_service_\w+)\(',tests,re.M)
    assert names
    src=reachable(whole+'\n'+tests,names)
    part=stripped(Path('seams.lsrk')).strip()
    part=part[part.index('@export_abi'):]
    assert src.count(part)==1
    return src.replace(part,'// INSERT CONSUMER'),names

def evidence(table,template,names):
    from tool_identity import identity
    files=['seams.lsrk','oracle/service_tests.lsrk','oracle/seam_mutant.py','oracle/wasm.js','oracle/sweep.py']
    hashes={p:hashlib.sha256(Path(p).read_bytes()).hexdigest() for p in files}
    hashes['closure']=hashlib.sha256(template.encode()).hexdigest()
    with table.open() as stream:
        rows=list(csv.DictReader(stream,delimiter='\t'))
    assert 0<len(rows)<=40
    reasons=Path('mutation-survivors.tsv').read_text()
    source=Path('seams.lsrk').read_text().splitlines()
    for r in rows:
        assert r['file']=='seams.lsrk' and source[int(r['line'])-1].strip()==r['source']
        if r['result']=='refused': continue
        reason=f"{r['file']}\t{r['line']}\t{r['was']} to {r['became']}\t"
        assert r['result']=='SURVIVED' and reason in reasons,r
    return dict(inputs=hashes,tools=identity(),tests=names,command='./check.sh sweep seams.lsrk',
                results=hashlib.sha256(table.read_bytes()).hexdigest(),sampled=len(rows),
                refused=sum(r['result']=='refused' for r in rows))

def verify():
    table=Path('oracle/seam_sweep.tsv')
    actual=evidence(table,*focus())
    assert actual==json.loads(table.with_suffix('.json').read_text()),'seam sweep inputs changed'
    return actual

if __name__=='__main__':
    work=Path(os.environ['VOCAB_MUTATIONS'])
    src,names=json.loads((work/'seams-input.json').read_text())
    src=src.replace('// INSERT CONSUMER',stripped(Path('seams.lsrk')))
    work=work/hashlib.sha256(src.encode()).hexdigest()
    work.mkdir(parents=True,exist_ok=True)
    path=work/'suite.lsrk'
    laser=os.environ['LASER']
    if sys.argv[1]=='native':
        path.write_text(src)
        with (work/'native.log').open('w') as log:
            subprocess.run([laser,'test',path,'--native-timeout-ms','3600000'],stdout=log,stderr=subprocess.STDOUT,check=True)
    else:
        path.write_text(src.replace('pub fn test_', '@export_abi\npub fn test_'))
        flags=[arg for name in names for arg in ('--wasm-export','laser_'+name)]
        with (work/'build.log').open('w') as log:
            subprocess.run([laser,'build',path.name,'--dev','--target=wasm32','--lean',*flags,
                           '--wasm-ld-arg','-zstack-size=1048576'],cwd=work,stdout=log,stderr=subprocess.STDOUT,check=True)
        subprocess.run(['node',Path('oracle/wasm.js').resolve(),str(len(names))],cwd=work,check=True)
