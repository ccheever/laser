import os,re,shutil,subprocess
from pathlib import Path
from .install import install

def integration(work,rust,run):
    t=work/'reference'
    # Restore the original Rust modules before installing the ABI overlay.
    for f in ('build_record.rs','provenance.rs','diagnostic.rs'):
        shutil.copy(rust/'web/src'/f,t/'web/src'/f)
    for f in ('web_records_harvest.rs','web_records_receipt.rs'):
        (t/'web/src'/f).unlink(missing_ok=True)
    install(t,work/'abi')
    summary={}
    for package in ['exact-static-web','exact-sdui-server']:
        log=work/(package+'.log')
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,'--','--test-threads=2']
        with log.open('w') as f:
            p=run(cmd,t,stdout_file=f,stderr=subprocess.STDOUT,ok=False)
        text=log.read_text()
        totals=re.findall(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',text,re.M)
        counts=[sum(map(int,g)) for g in zip(*totals)]
        failures=re.findall(r'^test (.*?) \.\.\. FAILED$',text,re.M)
        summary[package]=dict(exit=p.returncode,counts=counts,failures=failures,targets=len(totals))
        print(package,summary[package],flush=True)
        if p.returncode:
            print('\n'.join(line for line in text.splitlines() if line.startswith('error') or 'panicked at' in line)[:2000])
    return summary
