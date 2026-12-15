"""Run the native and AppKit library tests on Linux with the same overlay."""
import json
import os
from pathlib import Path
import re
import subprocess
import check, stock_rows, stock_tests, hashlib
from adapter import run,scene,probes


def main():
    flags='--cfg exact_native --cfg exact_host_appkit'
    os.environ['RUSTFLAGS']=(os.getenv('RUSTFLAGS','')+' '+flags).strip()
    check.evidence.update(rustflags=os.environ['RUSTFLAGS'],exact3=os.environ['EXACT3_PIN'],
                          rustc=check.run('rustc','--version').strip(),
                          binary_sha256=hashlib.sha256(Path(check.laser).read_bytes()).hexdigest(),
                          compiler=os.getenv('K_PIN') or os.environ['LASER_PIN'])
    check.build(check.join.engine())
    data=check.run('cargo','build','--offline','--locked','-p','exact-core-engine',
                   '--message-format=json',cwd=check.rust)
    scene.declarations(map(json.loads,data.splitlines()),check.scratch)
    root=run.overlay(check.rust,check.scratch,check.abi)
    stock_rows.install(root)
    cmd=['cargo','test','--offline','--locked','-p','exact-core-engine','--lib','--','--show-output']
    log=check.scratch/'native-engine.log'
    check.commands.append(' '.join(cmd))
    with log.open('w') as f:
        result=subprocess.run(cmd,cwd=root,stdout=f,stderr=subprocess.STDOUT)
    text=log.read_text()
    evidence=dict(exit=result.returncode)
    counts=re.search(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
    if counts:
        evidence.update(zip(('passed','failed','ignored'),map(int,counts.groups())))
    if not result.returncode:
        evidence['adapters']=probes.coverage(root,check.src)
        evidence['runtime']=probes.check(text,root,native=True)
        evidence['probe_passed']=text.count('fields_adapter_probe ... ok')
        evidence['stock_probe_passed']=text.count('fields_stock_rows ... ok')
        evidence['navigation_probe_passed']=text.count('fields_navigation_probe ... ok')
        assert evidence['navigation_probe_passed']==evidence['probe_passed']==evidence['stock_probe_passed']==1
        evidence['passed']-=evidence['navigation_probe_passed']+evidence['probe_passed']+evidence['stock_probe_passed']
        kinds={k for group in stock_tests.kinds.values() for k in group}
        expected=[row for row in Path('oracle/vectors.tsv').read_text().splitlines() if row.split('\t')[0] in kinds]
        actual=stock_rows.extract(text)
        assert actual==expected and actual, 'native stock outputs differ'
        evidence['stock_native_rows']=len(actual)
        evidence['stock_probe_required']=sorted(probes.STOCK_PROBE)
    if result.returncode:
        at=text.find('error[')
        evidence['failure']=(text[at:at+2400] if at>=0 else text[-2400:]).replace(str(check.scratch),'$TMPDIR')
    check.evidence['library']=evidence
    if hashlib.sha256(Path(check.laser).read_bytes()).hexdigest()!=check.evidence['binary_sha256']:
        raise RuntimeError('compiler changed during native check')
    check.evidence['passed']=result.returncode==0 and counts is not None
    print(evidence,flush=True)
    if not check.evidence['passed']: raise SystemExit(1)


if __name__=='__main__':
    try:
        main()
    finally:
        Path('native.json').write_text(json.dumps(check.evidence,indent=2)+'\n')
