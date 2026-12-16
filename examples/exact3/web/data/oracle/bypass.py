"""Seed one early-return fault in each Rust entry used by the adapter."""
import json,os,re,subprocess
from pathlib import Path

def check(work):
    sources=list(Path('oracle/adapter').glob('*.rs'))+[Path('oracle/integrate.py'),Path('oracle/more.py')]
    used=set(re.findall(r'\bk::(web_\w+)', '\n'.join(s.read_text() for s in sources)))
    probes=re.findall(r'probe!\((web_\w+)',Path('oracle/bypass.rs').read_text())
    assert set(probes)==used and len(set(probes))==len(probes),(used-set(probes),set(probes)-used)
    code=(work/'webdata.rs').read_text()
    for i,name in enumerate(probes,1):
        pattern=r'(?m)^pub fn '+name+r'\(.*\) -> Result<.*> \{'
        code,n=re.subn(pattern,lambda m:m[0]+f'\n    if super::SKIP.load(super::Ordering::SeqCst)=={i} {{return Ok(Default::default())}}',code)
        assert n==1,name
        first=code.index('pub fn '+name+'(')
        last=code.index('\n}',first)
        fn=code[first:last]
        assert fn.count('Ok(out_ret)')==1,name
        fn=fn.replace('Ok(out_ret)',f'if super::SKIP.load(super::Ordering::SeqCst)=={i+1000} {{return Ok(Default::default())}}\n    Ok(out_ret)')
        code=code[:first]+fn+code[last:]
    bindings=work/'probe_bindings.rs'
    bindings.write_text(code)
    exe=work/'bypass'
    subprocess.run(['rustc','--edition=2021','oracle/bypass.rs','-o',exe,'-L',work,'-lstatic=webdata'],
                   env=dict(os.environ,PROBED_BINDINGS=str(bindings)),check=True)
    actual=subprocess.check_output([exe],text=True).splitlines()
    assert actual==probes
    result=dict(command='python3 -B oracle/bypass.py',refused=actual,replaced=actual)
    (work/'bypass.json').write_text(json.dumps(result)+'\n')
    return len(actual)

if __name__=='__main__':
    print(check(Path(os.environ['CARGO_TARGET_DIR'])/'webdata'))
